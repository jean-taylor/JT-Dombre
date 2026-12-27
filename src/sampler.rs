use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::os::windows::ffi::{OsStrExt, OsStringExt};

use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::{probe::Hint, FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;


/// Lock-free sampler activity telemetry shared with the editor.
/// The audio thread publishes one snapshot per processing block.
pub(crate) struct SamplerMonitor {
    active_notes: [AtomicU64; 2],
    positions: [AtomicU32; 128],
}

impl Default for SamplerMonitor {
    fn default() -> Self {
        Self {
            active_notes: std::array::from_fn(|_| AtomicU64::new(0)),
            positions: std::array::from_fn(|_| AtomicU32::new(0)),
        }
    }
}

impl SamplerMonitor {
    pub(crate) fn begin_block(&self) {
        self.active_notes[0].store(0, Ordering::Relaxed);
        self.active_notes[1].store(0, Ordering::Relaxed);
    }

    pub(crate) fn publish_voice(&self, note: u8, normalized_position: f32) {
        let note = note.min(127) as usize;
        self.positions[note].store(normalized_position.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.active_notes[note / 64].fetch_or(1_u64 << (note % 64), Ordering::Relaxed);
    }

    pub(crate) fn is_note_active(&self, note: u8) -> bool {
        let note = note.min(127) as usize;
        self.active_notes[note / 64].load(Ordering::Relaxed) & (1_u64 << (note % 64)) != 0
    }

    pub(crate) fn position(&self, note: u8) -> f32 {
        let note = note.min(127) as usize;
        f32::from_bits(self.positions[note].load(Ordering::Relaxed)).clamp(0.0, 1.0)
    }
}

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

/// One decoded sample and the MIDI note at which it was recorded.
pub(crate) struct SampleZone {
    pub(crate) root_note: u8,
    pub(crate) sample: SampleData,
}

/// An immutable sampler instrument assembled from matching files in one folder.
/// The note map is precomputed so audio processing only performs an array lookup.
pub(crate) struct SampleInstrument {
    pub(crate) name: String,
    zones: Vec<SampleZone>,
    note_map: [usize; 128],
}

impl SampleInstrument {
    /// Load the selected file and all supported sibling files belonging to the
    /// same instrument name. The folder scan and decoding happen off the audio thread.
    pub(crate) fn load_from_file(selected_path: &Path) -> Result<Self, String> {
        if !is_supported_audio_file(selected_path) {
            return Err("Unsupported sample format.".to_string());
        }

        let selected_stem = selected_path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or_else(|| "The selected sample has an invalid filename.".to_string())?;
        let selected_name = parse_sample_filename(selected_stem);
        let instrument_key = selected_name.instrument_name.to_lowercase();
        let instrument_name = selected_name.instrument_name.clone();
        let parent = selected_path.parent()
            .ok_or_else(|| "The selected sample has no parent folder.".to_string())?;

        let entries = std::fs::read_dir(parent)
            .map_err(|error| format!("Could not scan the sample folder: {error}"))?;
        let mut candidates = Vec::new();

        for entry in entries {
            let entry = entry.map_err(|error| format!("Could not read a folder entry: {error}"))?;
            let path = entry.path();
            if !is_supported_audio_file(&path) {
                continue;
            }

            let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };
            let parsed = parse_sample_filename(stem);
            if parsed.instrument_name.to_lowercase() == instrument_key {
                candidates.push((parsed.root_note, path));
            }
        }

        // Include the selected path if the directory iterator did not return it
        // (for example, due to a filesystem alias or unusual path representation).
        if !candidates.iter().any(|(_, path)| path == selected_path) {
            candidates.push((selected_name.root_note, selected_path.to_path_buf()));
        }

        candidates.sort_by(|a, b| {
            a.0.cmp(&b.0).then_with(|| {
                a.1.file_name().unwrap_or_default().to_string_lossy().to_lowercase()
                    .cmp(&b.1.file_name().unwrap_or_default().to_string_lossy().to_lowercase())
            })
        });

        let mut seen_roots = std::collections::HashMap::<u8, String>::new();
        let mut zones = Vec::with_capacity(candidates.len());
        for (root_note, path) in candidates {
            let filename = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
            if let Some(previous) = seen_roots.insert(root_note, filename.clone()) {
                return Err(format!(
                    "Duplicate root note {} in '{}' and '{}'. Rename or remove one of these files.",
                    midi_note_name(root_note), previous, filename
                ));
            }

            let sample = SampleData::load_sample(&path)
                .map_err(|error| format!("Could not load '{}': {error}", filename))?;
            zones.push(SampleZone { root_note, sample });
        }

        Self::from_zones(instrument_name, zones)
    }

    fn from_zones(name: String, mut zones: Vec<SampleZone>) -> Result<Self, String> {
        if zones.is_empty() {
            return Err("The instrument contains no supported samples.".to_string());
        }
        zones.sort_by_key(|zone| zone.root_note);
        for pair in zones.windows(2) {
            if pair[0].root_note == pair[1].root_note {
                return Err(format!(
                    "Duplicate root note {} in this instrument.",
                    midi_note_name(pair[0].root_note)
                ));
            }
        }

        let roots: Vec<u8> = zones.iter().map(|zone| zone.root_note).collect();
        let note_map = build_note_map(&roots)?;
        Ok(Self { name, zones, note_map })
    }

    /// Return the selected sample and its root note for a MIDI key.
    pub(crate) fn sample_for_note(&self, note: u8) -> (&SampleData, u8) {
        let zone = &self.zones[self.note_map[note.min(127) as usize]];
        (&zone.sample, zone.root_note)
    }

    pub(crate) fn sample_count(&self) -> usize {
        self.zones.len()
    }

    /// Access a zone for the sampler's read-only visual overview.
    pub(crate) fn zone(&self, index: usize) -> Option<&SampleZone> {
        self.zones.get(index)
    }

    /// Return the inclusive MIDI key range assigned to a zone.
    pub(crate) fn zone_range(&self, index: usize) -> Option<(u8, u8)> {
        let zone = self.zones.get(index)?;
        let lower = if index == 0 {
            0
        } else {
            ((self.zones[index - 1].root_note as u16 + zone.root_note as u16) / 2 + 1) as u8
        };
        let upper = if index + 1 == self.zones.len() {
            127
        } else {
            ((zone.root_note as u16 + self.zones[index + 1].root_note as u16) / 2) as u8
        };
        Some((lower, upper))
    }
}

struct ParsedSampleName {
    instrument_name: String,
    root_note: u8,
}

/// Parse a final note suffix preceded by a hyphen, underscore, or space
/// (for example 6-Stg-Steel-Gtr-A1, Piano_C#3, or Grand Piano Bb3).
/// Separators inside the instrument name are preserved. Names without a valid
/// suffix remain one-shot samples rooted at C4/MIDI 60.
fn parse_sample_filename(stem: &str) -> ParsedSampleName {
    // Search from right to left. Trying earlier separators as well matters for
    // negative-octave names such as Piano-C-1: the final hyphen is part of C-1,
    // while the preceding hyphen separates the instrument name.
    for (index, character) in stem.char_indices().rev() {
        if character != '-' && character != '_' && character != ' ' {
            continue;
        }

        let instrument = &stem[..index];
        let suffix = &stem[index + character.len_utf8()..];
        if instrument.is_empty() {
            continue;
        }

        if let Some(root_note) = parse_note_name(suffix) {
            return ParsedSampleName {
                instrument_name: instrument.to_string(),
                root_note,
            };
        }
    }

    ParsedSampleName {
        instrument_name: stem.to_string(),
        root_note: 60,
    }
}

fn parse_note_name(value: &str) -> Option<u8> {
    let upper = value.to_ascii_uppercase();
    let bytes = upper.as_bytes();
    if bytes.is_empty() {
        return None;
    }

    let (semitone, octave_start) = match bytes[0] {
        b'C' => (0_i32, 1),
        b'D' => (2, 1),
        b'E' => (4, 1),
        b'F' => (5, 1),
        b'G' => (7, 1),
        b'A' => (9, 1),
        b'B' => (11, 1),
        _ => return None,
    };
    let (semitone, octave_start) = if bytes.len() > 1 {
        match bytes[1] {
            b'#' => (semitone + 1, 2),
            b'B' => (semitone - 1, 2),
            _ => (semitone, octave_start),
        }
    } else {
        (semitone, octave_start)
    };
    let octave: i32 = upper.get(octave_start..)?.parse().ok()?;
    let midi = (octave + 1) * 12 + semitone;
    (0..=127).contains(&midi).then_some(midi as u8)
}

fn is_supported_audio_file(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| matches!(
            extension.to_ascii_lowercase().as_str(),
            "wav" | "mp3" | "ogg" | "flac"
        ))
        .unwrap_or(false)
}

fn midi_note_name(note: u8) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    let octave = note as i32 / 12 - 1;
    format!("{}{}", NAMES[note as usize % 12], octave)
}

/// Apply the sampler's per-module transpose and octave controls to an incoming MIDI note.
/// The result is a MIDI key used for zone selection, not a playback-rate offset.
pub(crate) fn transpose_midi_note(note: u8, transpose_semitones: f32, octave: f32) -> u8 {
    let shift = (transpose_semitones + octave * 12.0).round() as i32;
    (note as i32 + shift).clamp(0, 127) as u8
}

fn build_note_map(roots: &[u8]) -> Result<[usize; 128], String> {
    if roots.is_empty() {
        return Err("The instrument contains no root notes.".to_string());
    }
    let mut sorted = roots.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    if sorted.len() != roots.len() {
        return Err("The instrument contains duplicate root notes.".to_string());
    }

    let mut map = [0usize; 128];
    for note in 0..128u8 {
        let selected = roots.iter().enumerate()
            .min_by_key(|(_, root)| (note.abs_diff(**root), **root))
            .map(|(index, _)| index)
            .ok_or_else(|| "The instrument contains no root notes.".to_string())?;
        map[note as usize] = selected;
    }
    Ok(map)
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
            hint.with_extension(&extension.to_ascii_lowercase());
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

#[cfg(test)]
mod multisample_mapping_tests {
    use super::{build_note_map, parse_note_name, parse_sample_filename, transpose_midi_note};

    #[test]
    fn parses_natural_sharp_flat_and_negative_octave_notes() {
        assert_eq!(parse_note_name("C4"), Some(60));
        assert_eq!(parse_note_name("c#4"), Some(61));
        assert_eq!(parse_note_name("Db4"), Some(61));
        assert_eq!(parse_note_name("Bb3"), Some(58));
        assert_eq!(parse_note_name("C-1"), Some(0));
        assert_eq!(parse_note_name("G9"), Some(127));
        assert_eq!(parse_note_name("H4"), None);
        assert_eq!(parse_note_name("C10"), None);
    }

    #[test]
    fn filename_without_note_uses_c4() {
        let parsed = parse_sample_filename("808");
        assert_eq!(parsed.instrument_name, "808");
        assert_eq!(parsed.root_note, 60);
    }

    #[test]
    fn note_suffix_is_removed_from_instrument_name() {
        let parsed = parse_sample_filename("GrandPiano_c#3");
        assert_eq!(parsed.instrument_name, "GrandPiano");
        assert_eq!(parsed.root_note, 49);
    }

    #[test]
    fn accepts_hyphen_underscore_and_space_suffix_separators() {
        for filename in [
            "6-Stg-Steel-Gtr-A1",
            "6-Stg-Steel-Gtr_A1",
            "6-Stg-Steel-Gtr A1",
        ] {
            let parsed = parse_sample_filename(filename);
            assert_eq!(parsed.instrument_name, "6-Stg-Steel-Gtr");
            assert_eq!(parsed.root_note, 33);
        }
    }

    #[test]
    fn preserves_hyphens_inside_instrument_name() {
        let parsed = parse_sample_filename("6-Stg-Steel-Gtr-A3");
        assert_eq!(parsed.instrument_name, "6-Stg-Steel-Gtr");
        assert_eq!(parsed.root_note, 57);
    }

    #[test]
    fn supports_negative_octave_with_hyphen_separator() {
        let parsed = parse_sample_filename("Piano-C-1");
        assert_eq!(parsed.instrument_name, "Piano");
        assert_eq!(parsed.root_note, 0);
    }

    #[test]
    fn invalid_suffix_keeps_entire_stem_as_one_shot_name() {
        let parsed = parse_sample_filename("6-Stg-Steel-Gtr-Alt");
        assert_eq!(parsed.instrument_name, "6-Stg-Steel-Gtr-Alt");
        assert_eq!(parsed.root_note, 60);
    }

    #[test]
    fn sampler_transposition_changes_the_midi_key_before_zone_selection() {
        assert_eq!(transpose_midi_note(60, 0.0, -1.0), 48);
        assert_eq!(transpose_midi_note(60, 2.0, 0.0), 62);
        assert_eq!(transpose_midi_note(60, -2.0, 1.0), 70);
    }

    #[test]
    fn sampler_transposition_clamps_to_the_midi_range() {
        assert_eq!(transpose_midi_note(2, 0.0, -4.0), 0);
        assert_eq!(transpose_midi_note(126, 12.0, 4.0), 127);
    }

    #[test]
    fn maps_each_key_to_nearest_root_and_extends_beyond_edges() {
        let map = build_note_map(&[48, 55, 60]).unwrap();
        assert_eq!(map[0], 0);
        assert_eq!(map[51], 0);
        assert_eq!(map[52], 1);
        assert_eq!(map[57], 1);
        assert_eq!(map[58], 2);
        assert_eq!(map[127], 2);
    }

    #[test]
    fn exact_distance_ties_choose_the_lower_root() {
        let map = build_note_map(&[48, 52]).unwrap();
        assert_eq!(map[50], 0);
    }

    #[test]
    fn rejects_duplicate_roots() {
        assert!(build_note_map(&[60, 60]).is_err());
    }
}
