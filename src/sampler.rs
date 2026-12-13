
use std::path::{Path, PathBuf};
use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt, OsStringExt};

/// Maximum path length carried by a background task.
/// This is unrelated to the size or duration of the WAV file.
const MAX_PATH_UNITS: usize = 1024;

/// A lightweight command sent to NIH-plug's background executor.
pub enum SamplerTask {
    LoadWav {
        path: [u16; MAX_PATH_UNITS],
        path_len: usize,
    },
}

impl SamplerTask {
    /// Build a background task from a selected Windows file path.
    /// This runs on the GUI thread.
    pub(crate) fn load_wav(path: &Path) -> Result<Self, String> {
        let wide_path: Vec<u16> = path.as_os_str().encode_wide().collect();

        if wide_path.len() > MAX_PATH_UNITS {
            return Err("The selected file path is too long.".to_string());
        }

        let mut path_buffer = [0u16; MAX_PATH_UNITS];
        path_buffer[..wide_path.len()].copy_from_slice(&wide_path);

        Ok(Self::LoadWav {
            path: path_buffer,
            path_len: wide_path.len(),
        })
    }

    /// Recover the file path on the background thread.
    pub(crate) fn into_path(self) -> PathBuf {
        match self {
            Self::LoadWav { path, path_len } => {
                let os_string = OsString::from_wide(&path[..path_len]);
                PathBuf::from(os_string)
            }
        }
    }
}

/// Decoded WAV audio stored as floating-point samples.
///
/// Mono files use only `left`; stereo files use both channels.
pub(crate) struct SampleData {
    pub(crate) left: Vec<f32>,
    pub(crate) right: Vec<f32>,
    pub(crate) sample_rate: f32,
    pub(crate) name: String,
}

impl SampleData {
    /// Load and decode a WAV file.
    ///
    /// This function must run outside the audio-processing thread.
    pub(crate) fn load_wav(path: &Path) -> Result<Self, String> {
        let mut reader = hound::WavReader::open(path)
            .map_err(|error| format!("Could not open WAV file: {error}"))?;

        let spec = reader.spec();
        let name = path
    .file_name()
    .map(|name| name.to_string_lossy().into_owned())
    .unwrap_or_else(|| "Untitled WAV".to_string());

        if spec.channels != 1 && spec.channels != 2 {
            return Err(format!(
                "Unsupported channel count: {}. Dombre currently supports mono and stereo WAV files.",
                spec.channels
            ));
        }

        if spec.sample_rate == 0 {
            return Err("Invalid WAV sample rate.".to_string());
        }

        let channels = spec.channels as usize;

        let mut left = Vec::new();
        let mut right = Vec::new();

        match spec.sample_format {
            hound::SampleFormat::Float => {
                if spec.bits_per_sample != 32 {
                    return Err(format!(
                        "Unsupported floating-point WAV bit depth: {}. Please use 32-bit float.",
                        spec.bits_per_sample
                    ));
                }

                for (index, sample) in reader.samples::<f32>().enumerate() {
                    let value = sample
                        .map_err(|error| format!("WAV decoding error: {error}"))?;

                    if index % channels == 0 {
                        left.push(value);
                    } else {
                        right.push(value);
                    }
                }
            }

            hound::SampleFormat::Int => {
                if spec.bits_per_sample == 0 || spec.bits_per_sample > 32 {
                    return Err(format!(
                        "Unsupported PCM WAV bit depth: {}.",
                        spec.bits_per_sample
                    ));
                }

                let scale =
                    2.0_f32.powi(spec.bits_per_sample as i32 - 1);

                for (index, sample) in reader.samples::<i32>().enumerate() {
                    let value = sample
                        .map_err(|error| format!("WAV decoding error: {error}"))?
                        as f32
                        / scale;

                    if index % channels == 0 {
                        left.push(value);
                    } else {
                        right.push(value);
                    }
                }
            }
        }

        if left.is_empty() {
            return Err("The WAV file contains no audio samples.".to_string());
        }

        if channels == 2 && left.len() != right.len() {
            return Err("Invalid stereo WAV channel data.".to_string());
        }

        Ok(Self {
            left,
            right,
            sample_rate: spec.sample_rate as f32,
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
