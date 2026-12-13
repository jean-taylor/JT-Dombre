
use std::path::Path;

/// Decoded WAV audio stored as floating-point samples.
///
/// Mono files use only `left`; stereo files use both channels.
pub(crate) struct SampleData {
    pub(crate) left: Vec<f32>,
    pub(crate) right: Vec<f32>,
    pub(crate) sample_rate: f32,
}

impl SampleData {
    /// Load and decode a WAV file.
    ///
    /// This function should run outside the audio-processing thread.
    pub(crate) fn load_wav(path: &Path) -> Result<Self, String> {
        let mut reader = hound::WavReader::open(path)
            .map_err(|error| format!("Could not open WAV file: {error}"))?;

        let spec = reader.spec();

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

                let scale = 2.0_f32.powi(spec.bits_per_sample as i32 - 1);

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

        // Mono files intentionally leave `right` empty.
        // The playback engine will duplicate the left channel.
        if channels == 2 && left.len() != right.len() {
            return Err("Invalid stereo WAV channel data.".to_string());
        }

        Ok(Self {
            left,
            right,
            sample_rate: spec.sample_rate as f32,
        })
    }

    /// Number of audio frames in the sample.
    pub(crate) fn len(&self) -> usize {
        self.left.len()
    }

    /// Whether the sample contains audio frames.
    pub(crate) fn is_empty(&self) -> bool {
        self.left.is_empty()
    }

    /// Whether this sample contains two channels.
    pub(crate) fn is_stereo(&self) -> bool {
        !self.right.is_empty()
    }
}

