use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::os::windows::ffi::{OsStrExt, OsStringExt};

use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

/// Maximum path length carried by a background task.
/// This is unrelated to the size or duration of the audio file.
const MAX_PATH_UNITS: usize = 1024;

/// Maximum duration accepted for one sample asset.
pub(crate) const MAX_SAMPLE_DURATION_SECONDS: f64 = 15.0;

/// A lightweight command sent to NIH-plug's background executor.
pub enum SamplerTask {
    LoadSample {
        path: [u16; MAX_PATH_UNITS],
        path_len: usize,
    },
}

impl SamplerTask {
    /// Build a background task from a selected audio file path.
    /// This runs on the GUI thread.
    pub(crate) fn load_sample(path: &Path) -> Result<Self, String> {
        let wide_path: Vec<u16> = path.as_os_str().encode_wide().collect();

        if wide_path.len() > MAX_PATH_UNITS {
            return Err("The selected file path is too long.".to_string());
        }

        let mut path_buffer = [0u16; MAX_PATH_UNITS];
        path_buffer[..wide_path.len()].copy_from_slice(&wide_path);

        Ok(Self::LoadSample {
            path: path_buffer,
            path_len: wide_path.len(),
        })
    }

    /// Recover the file path on the background thread.
    pub(crate) fn into_path(self) -> PathBuf {
        match self {
            Self::LoadSample { path, path_len } => {
                let os_string = OsString::from_wide(&path[..path_len]);
                PathBuf::from(os_string)
            }
        }
    }
}

/// Decoded audio stored as floating-point samples.
///
/// Mono files use only `left`; stereo files use both channels.
/// The original sample rate is retained. Dombré does not normalise assets
/// to the host rate or to 44.1 kHz.
pub(crate) struct SampleData {
    pub(crate) left: Vec<f32>,
    pub(crate) right: Vec<f32>,
    pub(crate) sample_rate: f32,
    pub(crate) duration_seconds: f32,
    pub(crate) name: String,
}

impl SampleData {
    /// Detect, inspect, and decode a supported audio file.
    ///
    /// This function must run outside the audio-processing thread.
    pub(crate) fn load_sample(path: &Path) -> Result<Self, String> {
        let file = std::fs::File::open(path)
            .map_err(|error| format!("Could not open sample: {error}"))?;
        let source = MediaSourceStream::new(Box::new(file), Default::default());

        let mut hint = Hint::new();
        if let Some(extension) = path.extension().and_then(|ext| ext.to_str()) {
            hint.with_extension(extension);
        }

        let mut format = symphonia::default::get_probe()
            .format(
                &hint,
                source,
                &FormatOptions::default(),
                &MetadataOptions::default(),
            )
            .map_err(|error| format!("Unsupported or invalid audio file: {error}"))?
            .format;

        let track = format
            .default_track(TrackType::Audio)
            .ok_or_else(|| "No supported audio track was found.".to_string())?;
        let track_id = track.id;
        let codec_params = track.codec_params.as_ref()
            .ok_or_else(|| "Missing audio codec parameters.".to_string())?
            .clone();

        // Use reliable frame-count metadata for an early rejection. The
        // decoded-frame counter below remains authoritative and catches
        // absent, incomplete, or understated metadata.
        if let (Some(frames), Some(rate)) = (codec_params.n_frames, codec_params.sample_rate) {
            if rate > 0 && frames as f64 / rate as f64 > MAX_SAMPLE_DURATION_SECONDS {
                return Err(format!(
                    "Sample is longer than {:.0} seconds and cannot be loaded.",
                    MAX_SAMPLE_DURATION_SECONDS
                ));
            }
        }

        let mut decoder = symphonia::default::get_codecs()
            .make_audio_decoder(
                codec_params.audio().ok_or_else(|| "The selected track is not an audio codec.".to_string())?,
                &AudioDecoderOptions::default(),
            )
            .map_err(|error| format!("Unsupported audio codec: {error}"))?;

        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Untitled sample".to_string());

        let mut left = Vec::new();
        let mut right = Vec::new();
        let mut interleaved = Vec::new();
        let mut sample_rate: Option<u32> = None;
        let mut channel_count: Option<usize> = None;

        loop {
            let packet = match format.next_packet() {
                Ok(packet) => packet,
                Err(SymphoniaError::IoError(error))
                    if error.kind() == std::io::ErrorKind::UnexpectedEof => break,
                Err(SymphoniaError::ResetRequired) => {
                    return Err("Chained or changing audio streams are not supported.".to_string());
                }
                Err(error) => return Err(format!("Audio reading error: {error}")),
            };

            if packet.track_id() != track_id {
                continue;
            }

            let decoded = decoder
                .decode(&packet)
                .map_err(|error| format!("Audio decoding error: {error}"))?;

            let spec = decoded.spec();
            let rate = spec.rate;
            let channels = spec.channels.count();

            if channels != 1 && channels != 2 {
                return Err(format!(
                    "Unsupported channel count: {channels}. Dombré currently supports mono and stereo samples."
                ));
            }

            if sample_rate.is_some_and(|existing| existing != rate)
                || channel_count.is_some_and(|existing| existing != channels)
            {
                return Err("The audio stream changes sample rate or channel count.".to_string());
            }
            sample_rate = Some(rate);
            channel_count = Some(channels);

            interleaved.clear();
            decoded.copy_to_vec_interleaved(&mut interleaved);

            let decoded_frames = interleaved.len() / channels;
            let current_frames = left.len();
            let total_frames = current_frames.saturating_add(decoded_frames);

            if rate == 0
                || total_frames as f64 / rate as f64 > MAX_SAMPLE_DURATION_SECONDS
            {
                return Err(format!(
                    "Sample is longer than {:.0} seconds and cannot be loaded.",
                    MAX_SAMPLE_DURATION_SECONDS
                ));
            }

            if channels == 1 {
                left.extend_from_slice(&interleaved);
            } else {
                for frame in interleaved.chunks_exact(2) {
                    left.push(frame[0]);
                    right.push(frame[1]);
                }
            }
        }

        let rate = sample_rate.ok_or_else(|| "The file contains no decodable audio.".to_string())?;
        if left.is_empty() {
            return Err("The file contains no audio samples.".to_string());
        }
        if !right.is_empty() && right.len() != left.len() {
            return Err("Invalid stereo channel data.".to_string());
        }

        let duration_seconds = left.len() as f32 / rate as f32;

        Ok(Self {
            left,
            right,
            sample_rate: rate as f32,
            duration_seconds,
            name,
        })
    }

    pub(crate) fn len(&self) -> usize {
        self.left.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.left.is_empty()
    }

    pub(crate) fn is_stereo(&self) -> bool {
        !self.right.is_empty()
    }
}
