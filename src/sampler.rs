use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::os::windows::ffi::{OsStrExt, OsStringExt};

use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::{probe::Hint, FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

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
    /// One stereo-linked gain factor that brings the loudest decoded peak to 0 dBFS.
    /// Exact silence keeps unity gain. The source file is never modified.
    pub(crate) normalization_gain: f32,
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
            .probe(
                &hint,
                source,
                FormatOptions::default(),
                MetadataOptions::default(),
            )
            .map_err(|error| format!("Unsupported or invalid audio file: {error}"))?;

        let track = format
            .default_track(TrackType::Audio)
            .ok_or_else(|| "No supported audio track was found.".to_string())?;
        let track_id = track.id;
        let frame_count = track.num_frames;
        let audio_codec_params = track.codec_params.as_ref()
            .and_then(|params| params.audio())
            .ok_or_else(|| "Missing audio codec parameters.".to_string())?
            .clone();

        // Use reliable frame-count metadata for an early rejection. The
        // decoded-frame counter below remains authoritative and catches
        // absent, incomplete, or understated metadata.
        if let (Some(frames), Some(rate)) = (frame_count, audio_codec_params.sample_rate) {
            if rate > 0 && frames as f64 / rate as f64 > MAX_SAMPLE_DURATION_SECONDS {
                return Err(format!(
                    "Sample is longer than {:.0} seconds and cannot be loaded.",
                    MAX_SAMPLE_DURATION_SECONDS
                ));
            }
        }

        let mut decoder = symphonia::default::get_codecs()
            .make_audio_decoder(
                &audio_codec_params,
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
                Ok(Some(packet)) => packet,
                Ok(None) => break,
                Err(SymphoniaError::ResetRequired) => {
                    return Err("Chained or changing audio streams are not supported.".to_string());
                }
                Err(error) => return Err(format!("Audio reading error: {error}")),
            };

            if packet.track_id != track_id {
                continue;
            }

            let decoded = decoder
                .decode(&packet)
                .map_err(|error| format!("Audio decoding error: {error}"))?;

            let spec = decoded.spec();
            let rate = spec.rate();
            let channels = spec.channels().count();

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
        let normalization_gain = peak_normalization_gain(&left, &right)?;

        Ok(Self {
            left,
            right,
            sample_rate: rate as f32,
            duration_seconds,
            normalization_gain,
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


/// Calculate one peak-normalization gain for the complete sample asset.
/// Both stereo channels share the same gain, preserving their balance.
/// The decoded buffers and original file remain untouched.
fn peak_normalization_gain(left: &[f32], right: &[f32]) -> Result<f32, String> {
    let mut peak = 0.0_f64;

    for &value in left.iter().chain(right.iter()) {
        if !value.is_finite() {
            return Err("The sample contains invalid non-finite audio data.".to_string());
        }
        peak = peak.max((value as f64).abs());
    }

    // Digital silence has no meaningful peak to normalize, so leave it alone.
    if peak == 0.0 {
        return Ok(1.0);
    }

    // Use f64 for the reciprocal so even extremely quiet floating-point files
    // cannot overflow during the gain calculation. Keep the stored gain finite.
    Ok((1.0_f64 / peak).min(f32::MAX as f64) as f32)
}

#[cfg(test)]
mod normalization_tests {
    use super::peak_normalization_gain;

    #[test]
    fn normalizes_peak_to_full_scale() {
        let gain = peak_normalization_gain(&[0.25, -0.5, 0.125], &[]).unwrap();
        assert!((gain - 2.0).abs() < 0.000_001);
    }

    #[test]
    fn stereo_channels_share_one_gain() {
        let gain = peak_normalization_gain(&[0.25, -0.5], &[0.125, -0.25]).unwrap();
        assert!((gain - 2.0).abs() < 0.000_001);
        assert!((0.25 * gain - 0.5).abs() < 0.000_001);
        assert!((-0.5 * gain + 1.0).abs() < 0.000_001);
        assert!((0.125 * gain - 0.25).abs() < 0.000_001);
    }

    #[test]
    fn attenuates_samples_that_already_exceed_full_scale() {
        let gain = peak_normalization_gain(&[1.5, -0.75], &[]).unwrap();
        assert!((gain - (1.0 / 1.5)).abs() < 0.000_001);
    }

    #[test]
    fn digital_silence_keeps_unity_gain() {
        assert_eq!(peak_normalization_gain(&[0.0, -0.0], &[0.0]).unwrap(), 1.0);
    }

    #[test]
    fn rejects_non_finite_audio() {
        assert!(peak_normalization_gain(&[0.25, f32::NAN], &[]).is_err());
        assert!(peak_normalization_gain(&[f32::INFINITY], &[]).is_err());
    }
}
