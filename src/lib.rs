
use nih_plug::prelude::*;
use std::sync::Arc;

mod audio;
mod fx;
mod oscillator;
mod parameters;
mod ui;
mod voice;

use fx::Effects;
use oscillator::Waveform;
use parameters::HybridSynthParams;
use voice::Voice;

const MAX_VOICES: usize = 16;

pub(crate) const OSCILLATOR_COUNT: usize = 4;
pub(crate) const DEFAULT_ATTACK_MS: f32 = 5.0;
pub(crate) const DEFAULT_RELEASE_MS: f32 = 120.0;

pub struct HybridSynth {
    params: Arc<HybridSynthParams>,
    voices: [Voice; MAX_VOICES],
    effects: Effects,
    sample_rate: f32,
    next_age: u64,
}

impl Default for HybridSynth {
    fn default() -> Self {
        Self {
            params: Arc::new(HybridSynthParams::default()),
            voices: std::array::from_fn(|_| Voice::default()),
            effects: Effects::default(),
            sample_rate: 44_100.0,
            next_age: 0,
        }
    }
}

impl HybridSynth {
    fn start_voice(&mut self, note: u8, velocity: f32) {
        self.next_age = self.next_age.wrapping_add(1);

        let slot = self.voices.iter().position(|v| !v.active).unwrap_or_else(|| {
            self.voices
                .iter()
                .enumerate()
                .min_by_key(|(_, v)| v.age)
                .map(|(i, _)| i)
                .unwrap_or(0)
        });

        self.voices[slot].start(note, velocity, self.next_age);
    }

    fn release_note(&mut self, note: u8, release_ms: f32) {
        for voice in &mut self.voices {
            if voice.active && voice.note == note {
                voice.release(self.sample_rate, release_ms);
            }
        }
    }
}

impl Plugin for HybridSynth {
    const NAME: &'static str = "Dombre";
    const VENDOR: &'static str = "JT";
    const URL: &'static str = "https://github.com/jean-taylor/JT-Dombre";
    const EMAIL: &'static str = "not-provided@example.invalid";

    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];

    const MIDI_INPUT: MidiConfig = MidiConfig::Basic;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(
        &mut self,
        _async_executor: AsyncExecutor<Self>,
    ) -> Option<Box<dyn Editor>> {
        ui::create_editor(self.params.clone())
    }

    fn initialize(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        self.sample_rate = buffer_config.sample_rate.max(1.0);

        // Allocate and prepare the effect buffers before audio processing.
        self.effects.prepare(self.sample_rate);

        true
    }

    fn reset(&mut self) {
        for voice in &mut self.voices {
            *voice = Voice::default();
        }

        self.effects.reset();
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let mut next_event = context.next_event();

        // Read the host tempo. Use 120 BPM if the host does not provide it.
        let tempo = context
            .transport()
            .tempo
            .unwrap_or(120.0) as f32;

        for (sample_index, channel_samples) in buffer.iter_samples().enumerate() {
            while let Some(event) = next_event {
                if event.timing() > sample_index as u32 {
                    break;
                }

                match event {
                    NoteEvent::NoteOn { note, velocity, .. } => {
                        self.start_voice(note, velocity);
                    }

                    NoteEvent::NoteOff { note, .. } => {
                        self.release_note(
                            note,
                            self.params.release.value(),
                        );
                    }

                    _ => {}
                }

                next_event = context.next_event();
            }

            let attack_ms = self.params.attack.value();

            let waveforms = [
                self.params.osc1_waveform.value(),
                self.params.osc2_waveform.value(),
                self.params.osc3_waveform.value(),
                self.params.osc4_waveform.value(),
            ];

            let levels = [
                self.params.osc1_level.smoothed.next(),
                self.params.osc2_level.smoothed.next(),
                self.params.osc3_level.smoothed.next(),
                self.params.osc4_level.smoothed.next(),
            ];

            let pans = [
                self.params.osc1_pan.smoothed.next(),
                self.params.osc2_pan.smoothed.next(),
                self.params.osc3_pan.smoothed.next(),
                self.params.osc4_pan.smoothed.next(),
            ];

            let detunes = [
                self.params.osc1_detune.smoothed.next(),
                self.params.osc2_detune.smoothed.next(),
                self.params.osc3_detune.smoothed.next(),
                self.params.osc4_detune.smoothed.next(),
            ];

            let phases = [
                self.params.osc1_phase.value(),
                self.params.osc2_phase.value(),
                self.params.osc3_phase.value(),
                self.params.osc4_phase.value(),
            ];

            let mut mixed_left = 0.0;
            let mut mixed_right = 0.0;
            let mut active_count = 0usize;

            for voice in &mut self.voices {
                if voice.active {
                    active_count += 1;

                    let (left, right) = audio::next_voice_sample(
                        voice,
                        self.sample_rate,
                        attack_ms,
                        waveforms,
                        levels,
                        pans,
                        detunes,
                        phases,
                    );

                    mixed_left += left;
                    mixed_right += right;
                }
            }

            if active_count > 1 {
                let normalization = (active_count as f32).sqrt();

                mixed_left /= normalization;
                mixed_right /= normalization;
            }

            // Global effects chain.
            let (processed_left, processed_right) = self.effects.process(
                mixed_left,
                mixed_right,
                &self.params,
                tempo,
            );

            // Master Output remains last in the signal chain.
            let output_gain =
                util::db_to_gain_fast(self.params.gain.smoothed.next());

            let output_left = processed_left * output_gain;
            let output_right = processed_right * output_gain;

            for (channel_index, channel) in channel_samples.into_iter().enumerate() {
                *channel = match channel_index {
                    0 => output_left,
                    1 => output_right,
                    _ => 0.0,
                };
            }
        }

        ProcessStatus::KeepAlive
    }
}

impl ClapPlugin for HybridSynth {
    const CLAP_ID: &'static str = "org.hybridsynth.v001.instrument";

    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Dombre by JT - polyphonic synthesizer");

    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;

    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::Instrument,
        ClapFeature::Synthesizer,
        ClapFeature::Stereo,
    ];
}

nih_export_clap!(HybridSynth);
