
use nih_plug::prelude::*;
use std::sync::Arc;
use arc_swap::ArcSwapOption;

mod audio;
mod eq;
mod fx;
mod filter;
mod oscillator;
mod modulator;
mod parameters;
mod sampler;
mod ui;
mod ui_theme;
mod ui_layout;
mod skin_templates;
mod user_manual;
mod voice;

use eq::FourBandEq;
use fx::Effects;
use filter::SvfCoefficients;
use parameters::HybridSynthParams;
use sampler::{transpose_midi_note, SampleInstrument, SamplerMonitor, SamplerTask};
use voice::Voice;

const MAX_VOICES: usize = 64;
// Temporary slots let outgoing notes finish their 4 ms fade while replacements start.

pub(crate) const OSCILLATOR_COUNT: usize = 4;
pub(crate) const DEFAULT_ATTACK_MS: f32 = 5.0;
pub(crate) const DEFAULT_RELEASE_MS: f32 = 120.0;

pub struct HybridSynth {
    params: Arc<HybridSynthParams>,
    voices: [Voice; MAX_VOICES * 2],
    effects: Effects,
    source_eqs: [FourBandEq; 5],
    pre_fx_eq: FourBandEq,
    master_out_eq: FourBandEq,

    // Lock-free shared sample storage.
    sample: Arc<ArcSwapOption<SampleInstrument>>,
    sampler_monitor: Arc<SamplerMonitor>,

    sample_rate: f32,
    next_age: u64,
    last_pitch: Option<f32>,
}

impl Default for HybridSynth {
    fn default() -> Self {
        Self {
            params: Arc::new(HybridSynthParams::default()),
            voices: std::array::from_fn(|_| Voice::default()),
            effects: Effects::default(),
            source_eqs: std::array::from_fn(|_| FourBandEq::new(44_100.0)),
            pre_fx_eq: FourBandEq::new(44_100.0),
            master_out_eq: FourBandEq::new(44_100.0),
            sample: Arc::new(ArcSwapOption::empty()),
            sampler_monitor: Arc::new(SamplerMonitor::default()),
            sample_rate: 44_100.0,
            next_age: 0,
            last_pitch: None,
        }
    }
}

impl HybridSynth {
    fn start_voice(
        &mut self,
        note: u8,
        sampler_note: u8,
        velocity: f32,
        sample_length: usize,
    ) {
        // Legato inherits the current amplitude-envelope stages only from the
        // newest held note of a different pitch. Filter envelopes still retrigger.
        let legato_state = if self.params.legato.value() {
            self.voices.iter()
                .filter(|voice| voice.active && !voice.releasing && !voice.stealing)
                .max_by_key(|voice| voice.age)
                .filter(|voice| voice.note != note)
                .map(|voice| (voice.amplitude_envelopes, voice.global_amplitude_envelope, voice.velocity_amp_attack_scale))
        } else {
            None
        };

        let slide_time_ms = self.params.portamento_time.value().max(0.0);
        let monophonic_portamento = self.params.portamento_enabled.value() && slide_time_ms > 0.0;
        // In mono mode, start gliding from the currently sounding pitch. If the
        // previous note has fully ended, retain its last target for the next note.
        let glide_start = if monophonic_portamento {
            self.voices.iter()
                .filter(|voice| voice.active && !voice.stealing)
                .max_by_key(|voice| voice.age)
                .map(|voice| voice.pitch)
                .or(self.last_pitch)
        } else {
            None
        };

        self.next_age = self.next_age.wrapping_add(1);
        let max_notes = if monophonic_portamento {
            1
        } else {
            self.params.max_polyphony.value().value()
        };
        let sounding_notes = self.voices.iter()
            .filter(|voice| voice.active && !voice.stealing)
            .count();

        // Portamento temporarily overrides the MIDI polyphony selector to one.
        // The outgoing note gets the same dedicated 4 ms fade used by the normal
        // polyphony limiter, while the replacement glides from its last pitch.
        if monophonic_portamento {
            // If portamento is enabled while polyphonic notes are already held,
            // retire every old note so the next state is genuinely monophonic.
            for voice in self.voices.iter_mut()
                .filter(|voice| voice.active && !voice.stealing)
            {
                voice.begin_steal(self.sample_rate);
            }
        } else if sounding_notes >= max_notes {
            if let Some(oldest) = self.voices.iter_mut()
                .filter(|voice| voice.active && !voice.stealing)
                .min_by_key(|voice| voice.age)
            {
                oldest.begin_steal(self.sample_rate);
            }
        }

        // MIDI polyphony remains capped at 64; extra slots are only fade tails.
        let slot = self.voices.iter().position(|voice| !voice.active)
            .unwrap_or_else(|| self.voices.iter().enumerate()
                .filter(|(_, voice)| voice.stealing)
                .min_by_key(|(_, voice)| voice.age)
                .map(|(index, _)| index)
                .unwrap_or(0));

        self.voices[slot].start(
            note,
            sampler_note,
            velocity,
            self.next_age,
            sample_length,
            self.params.sampler_start_offset.value() * 0.01,
            self.params.sampler_reverse.value(),
            self.params.velocity_filter.value() * 0.01,
            self.params.velocity_amp_attack.value() * 0.01,
            self.params.velocity_filter_attack.value() * 0.01,
            self.params.velocity_filter_decay.value() * 0.01,
        );
        if let Some((amplitude_envelopes, global_amplitude_envelope, amplitude_attack_scale)) = legato_state {
            self.voices[slot].amplitude_envelopes = amplitude_envelopes;
            self.voices[slot].global_amplitude_envelope = global_amplitude_envelope;
            self.voices[slot].velocity_amp_attack_scale = amplitude_attack_scale;
        }
        if monophonic_portamento {
            self.voices[slot].set_portamento(
                glide_start.unwrap_or(note as f32), note, slide_time_ms, self.sample_rate,
            );
        }
        self.last_pitch = Some(note as f32);
    }

    fn release_note(
        &mut self,
        note: u8,
        filter_release_ms: [f32; OSCILLATOR_COUNT],
        sampler_filter_release_ms: f32,
        amplitude_release_ms: [f32; 5],
        global_amplitude_release_ms: f32,
    ) {
        if let Some(voice) = self.voices.iter_mut()
            .filter(|voice| voice.active && !voice.stealing && voice.note == note && !voice.releasing)
            .min_by_key(|voice| voice.age)
        {
            voice.release(self.sample_rate, filter_release_ms, sampler_filter_release_ms,
                amplitude_release_ms, global_amplitude_release_ms);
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
    type BackgroundTask = SamplerTask;

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    // Create the background worker for WAV decoding.
    fn task_executor(&mut self) -> TaskExecutor<Self> {
        let sample_storage = self.sample.clone();

        Box::new(move |task| {
            let path = task.into_path();

            match SampleInstrument::load_from_file(&path) {
                Ok(decoded_sample) => {
                    // Publish the completed sample.
                    // The audio engine and GUI can now access it.
                    sample_storage.store(Some(Arc::new(decoded_sample)));
                }

                Err(error) => {
                    eprintln!("Dombre sample loading error: {error}");
                }
            }
        })
    }

    fn editor(
        &mut self,
        async_executor: AsyncExecutor<Self>,
    ) -> Option<Box<dyn Editor>> {
        skin_templates::install_template_kit();
        user_manual::install_user_manual();
        ui::create_editor(
            self.params.clone(),
            async_executor,
            self.sample.clone(),
            self.sampler_monitor.clone(),
        )
    }

    fn initialize(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        self.sample_rate = buffer_config.sample_rate.max(1.0);

        self.effects.prepare(self.sample_rate);
        for eq in &mut self.source_eqs {
            eq.prepare(self.sample_rate);
        }
        self.pre_fx_eq.prepare(self.sample_rate);
        self.master_out_eq.prepare(self.sample_rate);

        true
    }

    fn reset(&mut self) {
        self.last_pitch = None;
        for voice in &mut self.voices {
            *voice = Voice::default();
        }

        self.effects.reset();
        for eq in &mut self.source_eqs {
            eq.reset();
        }
        self.pre_fx_eq.reset();
        self.master_out_eq.reset();
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let mut next_event = context.next_event();

        let tempo = context
            .transport()
            .tempo
            .unwrap_or(120.0) as f32;

        // Keep one sample reference for this processing block.
        let sample_guard = self.sample.load();
        let instrument = sample_guard.as_deref();
        self.sampler_monitor.begin_block();

        for (sample_index, channel_samples) in buffer.iter_samples().enumerate() {
            while let Some(event) = next_event {
                if event.timing() > sample_index as u32 {
                    break;
                }

                match event {
                    NoteEvent::NoteOn { note, velocity, .. } => {
                        // Sampler transpose/octave alter the interpreted MIDI key
                        // before multisample zone selection. The original MIDI key
                        // remains on the voice for Note Off and oscillator behaviour.
                        let sampler_note = transpose_midi_note(
                            note,
                            self.params.sampler_transpose.value(),
                            self.params.sampler_octave.value(),
                        );
                        let sample_length = instrument
                            .map(|instrument| instrument.sample_for_note(sampler_note).0.len())
                            .unwrap_or(0);
                        self.start_voice(note, sampler_note, velocity, sample_length);
                    }

                    NoteEvent::NoteOff { note, .. } => {
                        let amplitude_release_ms = [
                            self.params.osc1_amp_env_release.value(),
                            self.params.osc2_amp_env_release.value(),
                            self.params.osc3_amp_env_release.value(),
                            self.params.osc4_amp_env_release.value(),
                            self.params.sampler_amp_env_release.value(),
                        ];
                        self.release_note(
                            note,
                            [
                                self.params.osc1_filter_env_release.value(),
                                self.params.osc2_filter_env_release.value(),
                                self.params.osc3_filter_env_release.value(),
                                self.params.osc4_filter_env_release.value(),
                            ],
                            self.params.sampler_filter_env_release.value(),
                            amplitude_release_ms,
                            self.params.global_amp_env_release.value(),
                        );
                    }

                    _ => {}
                }

                next_event = context.next_event();
            }


            // Apply polyphony changes immediately, including while notes are
            // already sounding. Excess note instances are retired oldest-first
            // with the dedicated anti-click fade rather than being hard-cut.
            let active_limit = if self.params.portamento_enabled.value()
                && self.params.portamento_time.value() > 0.0
            {
                1
            } else {
                self.params.max_polyphony.value().value()
            };
            loop {
                let active_count = self.voices.iter()
                    .filter(|voice| voice.active && !voice.stealing)
                    .count();
                if active_count <= active_limit {
                    break;
                }
                if let Some(oldest) = self.voices.iter_mut()
                    .filter(|voice| voice.active && !voice.stealing)
                    .min_by_key(|voice| voice.age)
                {
                    oldest.begin_steal(self.sample_rate);
                } else {
                    break;
                }
            }

            let waveforms = [
                self.params.osc1_waveform.value(),
                self.params.osc2_waveform.value(),
                self.params.osc3_waveform.value(),
                self.params.osc4_waveform.value(),
            ];

            let oscillator_enabled = [
                self.params.osc1_enabled.value(),
                self.params.osc2_enabled.value(),
                self.params.osc3_enabled.value(),
                self.params.osc4_enabled.value(),
            ];

            let pulse_widths = [
                self.params.osc1_pulse_width.smoothed.next(),
                self.params.osc2_pulse_width.smoothed.next(),
                self.params.osc3_pulse_width.smoothed.next(),
                self.params.osc4_pulse_width.smoothed.next(),
            ];

            // Base filter coefficients are shared for this output sample.
            // Cutoff-target envelopes derive voice-specific coefficients in the DSP loop.
            let filter_enabled = [
                self.params.osc1_filter_enabled.value(),
                self.params.osc2_filter_enabled.value(),
                self.params.osc3_filter_enabled.value(),
                self.params.osc4_filter_enabled.value(),
            ];
            let filter_modes = [
                self.params.osc1_filter_mode.value(),
                self.params.osc2_filter_mode.value(),
                self.params.osc3_filter_mode.value(),
                self.params.osc4_filter_mode.value(),
            ];
            let filter_cutoffs = [
                self.params.osc1_filter_cutoff.smoothed.next(),
                self.params.osc2_filter_cutoff.smoothed.next(),
                self.params.osc3_filter_cutoff.smoothed.next(),
                self.params.osc4_filter_cutoff.smoothed.next(),
            ];
            let filter_resonances = [
                self.params.osc1_filter_resonance.smoothed.next(),
                self.params.osc2_filter_resonance.smoothed.next(),
                self.params.osc3_filter_resonance.smoothed.next(),
                self.params.osc4_filter_resonance.smoothed.next(),
            ];
            let filter_coefficients = [
                SvfCoefficients::new(self.sample_rate, filter_cutoffs[0], filter_resonances[0]),
                SvfCoefficients::new(self.sample_rate, filter_cutoffs[1], filter_resonances[1]),
                SvfCoefficients::new(self.sample_rate, filter_cutoffs[2], filter_resonances[2]),
                SvfCoefficients::new(self.sample_rate, filter_cutoffs[3], filter_resonances[3]),
            ];
            let filter_mixes = [
                self.params.osc1_filter_mix.smoothed.next() * 0.01,
                self.params.osc2_filter_mix.smoothed.next() * 0.01,
                self.params.osc3_filter_mix.smoothed.next() * 0.01,
                self.params.osc4_filter_mix.smoothed.next() * 0.01,
            ];
            let filter_env_enabled = [
                self.params.osc1_filter_env_enabled.value(),
                self.params.osc2_filter_env_enabled.value(),
                self.params.osc3_filter_env_enabled.value(),
                self.params.osc4_filter_env_enabled.value(),
            ];
            let filter_env_target_cutoff = [
                self.params.osc1_filter_env_target_cutoff.value(),
                self.params.osc2_filter_env_target_cutoff.value(),
                self.params.osc3_filter_env_target_cutoff.value(),
                self.params.osc4_filter_env_target_cutoff.value(),
            ];
            let filter_env_attacks = [
                self.params.osc1_filter_env_attack.smoothed.next(),
                self.params.osc2_filter_env_attack.smoothed.next(),
                self.params.osc3_filter_env_attack.smoothed.next(),
                self.params.osc4_filter_env_attack.smoothed.next(),
            ];
            let filter_env_decays = [
                self.params.osc1_filter_env_decay.smoothed.next(),
                self.params.osc2_filter_env_decay.smoothed.next(),
                self.params.osc3_filter_env_decay.smoothed.next(),
                self.params.osc4_filter_env_decay.smoothed.next(),
            ];
            let filter_env_sustains = [
                self.params.osc1_filter_env_sustain.smoothed.next() * 0.01,
                self.params.osc2_filter_env_sustain.smoothed.next() * 0.01,
                self.params.osc3_filter_env_sustain.smoothed.next() * 0.01,
                self.params.osc4_filter_env_sustain.smoothed.next() * 0.01,
            ];

            let amplitude_env_enabled = [
                self.params.osc1_amp_env_enabled.value(),
                self.params.osc2_amp_env_enabled.value(),
                self.params.osc3_amp_env_enabled.value(),
                self.params.osc4_amp_env_enabled.value(),
                self.params.sampler_amp_env_enabled.value(),
            ];
            let amplitude_env_attacks = [
                self.params.osc1_amp_env_attack.smoothed.next(),
                self.params.osc2_amp_env_attack.smoothed.next(),
                self.params.osc3_amp_env_attack.smoothed.next(),
                self.params.osc4_amp_env_attack.smoothed.next(),
                self.params.sampler_amp_env_attack.smoothed.next(),
            ];
            let amplitude_env_decays = [
                self.params.osc1_amp_env_decay.smoothed.next(),
                self.params.osc2_amp_env_decay.smoothed.next(),
                self.params.osc3_amp_env_decay.smoothed.next(),
                self.params.osc4_amp_env_decay.smoothed.next(),
                self.params.sampler_amp_env_decay.smoothed.next(),
            ];
            let amplitude_env_sustains = [
                self.params.osc1_amp_env_sustain.smoothed.next() * 0.01,
                self.params.osc2_amp_env_sustain.smoothed.next() * 0.01,
                self.params.osc3_amp_env_sustain.smoothed.next() * 0.01,
                self.params.osc4_amp_env_sustain.smoothed.next() * 0.01,
                self.params.sampler_amp_env_sustain.smoothed.next() * 0.01,
            ];
            let global_amplitude_env_attack = self.params.global_amp_env_attack.smoothed.next();
            let global_amplitude_env_decay = self.params.global_amp_env_decay.smoothed.next();
            let global_amplitude_env_sustain = self.params.global_amp_env_sustain.smoothed.next() * 0.01;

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

            let octaves = [
                self.params.osc1_octave.value(),
                self.params.osc2_octave.value(),
                self.params.osc3_octave.value(),
                self.params.osc4_octave.value(),
            ];

            let phases = [
                self.params.osc1_phase.value(),
                self.params.osc2_phase.value(),
                self.params.osc3_phase.value(),
                self.params.osc4_phase.value(),
            ];

            let mod_sources = [
                self.params.osc1_mod_source.smoothed.next(),
                                self.params.osc2_mod_source.smoothed.next(),
                                self.params.osc3_mod_source.smoothed.next(),
                                self.params.osc4_mod_source.smoothed.next(),
            ];
            let mod_rates = [
                self.params.osc1_mod_rate.smoothed.next(),
                self.params.osc2_mod_rate.smoothed.next(),
                self.params.osc3_mod_rate.smoothed.next(),
                self.params.osc4_mod_rate.smoothed.next(),
            ];
            let mod_amounts = [
                self.params.osc1_mod_amount.smoothed.next(),
                self.params.osc2_mod_amount.smoothed.next(),
                self.params.osc3_mod_amount.smoothed.next(),
                self.params.osc4_mod_amount.smoothed.next(),
            ];
            let mod_destinations = [
                self.params.osc1_mod_destination.value(),
                self.params.osc2_mod_destination.value(),
                self.params.osc3_mod_destination.value(),
                self.params.osc4_mod_destination.value(),
            ];

            // Advance sampler level smoothing once per output sample,
            // not once per active voice.
            let sampler_level = self.params.sampler_level.smoothed.next();
            let sampler_loop_enabled = self.params.sampler_loop_enabled.value();
            let sampler_loop_start = self.params.sampler_loop_start.value();
            let sampler_loop_end = self.params.sampler_loop_end.value();
            let sampler_loop_ping_pong = self.params.sampler_loop_ping_pong.value();
            let sampler_phase_invert = self.params.sampler_phase_invert.value();
            let sampler_filter_enabled = self.params.sampler_filter_enabled.value();
            let sampler_filter_mode = self.params.sampler_filter_mode.value();
            let sampler_filter_cutoff = self.params.sampler_filter_cutoff.smoothed.next();
            let sampler_filter_resonance = self.params.sampler_filter_resonance.smoothed.next();
            let sampler_filter_coefficients = SvfCoefficients::new(
                self.sample_rate, sampler_filter_cutoff, sampler_filter_resonance,
            );
            let sampler_filter_mix = self.params.sampler_filter_mix.smoothed.next() * 0.01;
            let sampler_filter_env_enabled = self.params.sampler_filter_env_enabled.value();
            let sampler_filter_env_target_cutoff = self.params.sampler_filter_env_target_cutoff.value();
            let sampler_filter_env_attack = self.params.sampler_filter_env_attack.smoothed.next();
            let sampler_filter_env_decay = self.params.sampler_filter_env_decay.smoothed.next();
            let sampler_filter_env_sustain = self.params.sampler_filter_env_sustain.smoothed.next() * 0.01;
            let mut source_left = [0.0; 5];
            let mut source_right = [0.0; 5];

            for voice in &mut self.voices {
                if voice.active {
                    let voice_sample = instrument.map(|instrument| instrument.sample_for_note(voice.sampler_note));
                    if let Some((sample_data, _)) = voice_sample {
                        if sample_data.len() > 0 && voice.sample_position >= 0.0
                            && voice.sample_position < sample_data.len() as f64
                        {
                            let normalized = (voice.sample_position / sample_data.len().saturating_sub(1).max(1) as f64) as f32;
                            self.sampler_monitor.publish_voice(voice.sampler_note, normalized);
                        }
                    }
                    let sources = audio::next_voice_sample(
                        voice,
                        self.sample_rate,
                        waveforms,
                        oscillator_enabled,
                        pulse_widths,
                        filter_enabled,
                        filter_modes,
                        filter_coefficients,
                        filter_cutoffs,
                        filter_resonances,
                        filter_mixes,
                        filter_env_enabled,
                        filter_env_target_cutoff,
                        filter_env_attacks,
                        filter_env_decays,
                        filter_env_sustains,
                        amplitude_env_enabled,
                        amplitude_env_attacks,
                        amplitude_env_decays,
                        amplitude_env_sustains,
                        global_amplitude_env_attack,
                        global_amplitude_env_decay,
                        global_amplitude_env_sustain,
                        levels,
                        pans,
                        detunes,
                        octaves,
                        phases,
                        mod_sources,
                        mod_rates,
                        mod_amounts,
                        mod_destinations,
                        voice_sample,
                        sampler_level,
                        sampler_loop_enabled,
                        sampler_loop_start,
                        sampler_loop_end,
                        sampler_loop_ping_pong,
                        sampler_phase_invert,
                        sampler_filter_enabled,
                        sampler_filter_mode,
                        sampler_filter_coefficients,
                        sampler_filter_cutoff,
                        sampler_filter_resonance,
                        sampler_filter_mix,
                        sampler_filter_env_enabled,
                        sampler_filter_env_target_cutoff,
                        sampler_filter_env_attack,
                        sampler_filter_env_decay,
                        sampler_filter_env_sustain,
                    );

                    for index in 0..OSCILLATOR_COUNT {
                        source_left[index] += sources.oscillators[index].0;
                        source_right[index] += sources.oscillators[index].1;
                    }
                    source_left[4] += sources.sampler.0;
                    source_right[4] += sources.sampler.1;
                }
            }

            // Apply one independent EQ to each source bus after all voices
            // have been summed, then combine the five processed sources.
            let source_eq_gains = [
                [
                    self.params.osc1_eq_low.value(),
                    self.params.osc1_eq_low_mid.value(),
                    self.params.osc1_eq_high_mid.value(),
                    self.params.osc1_eq_high.value(),
                ],
                [
                    self.params.osc2_eq_low.value(),
                    self.params.osc2_eq_low_mid.value(),
                    self.params.osc2_eq_high_mid.value(),
                    self.params.osc2_eq_high.value(),
                ],
                [
                    self.params.osc3_eq_low.value(),
                    self.params.osc3_eq_low_mid.value(),
                    self.params.osc3_eq_high_mid.value(),
                    self.params.osc3_eq_high.value(),
                ],
                [
                    self.params.osc4_eq_low.value(),
                    self.params.osc4_eq_low_mid.value(),
                    self.params.osc4_eq_high_mid.value(),
                    self.params.osc4_eq_high.value(),
                ],
                [
                    self.params.sampler_eq_low.value(),
                    self.params.sampler_eq_low_mid.value(),
                    self.params.sampler_eq_high_mid.value(),
                    self.params.sampler_eq_high.value(),
                ],
            ];
            let source_eq_enabled = [
                self.params.osc1_eq_enabled.value(),
                self.params.osc2_eq_enabled.value(),
                self.params.osc3_eq_enabled.value(),
                self.params.osc4_eq_enabled.value(),
                self.params.sampler_eq_enabled.value(),
            ];

            let mut mixed_left = 0.0;
            let mut mixed_right = 0.0;
            for index in 0..5 {
                // Keep filter memory running while bypassed, but pass the
                // untouched source through. Re-enabling won't resume stale state.
                let (filtered_left, filtered_right) = self.source_eqs[index].process(
                    source_left[index],
                    source_right[index],
                    source_eq_gains[index],
                );
                if source_eq_enabled[index] {
                    mixed_left += filtered_left;
                    mixed_right += filtered_right;
                } else {
                    mixed_left += source_left[index];
                    mixed_right += source_right[index];
                }
            }

            // Global Pre-FX EQ shapes the combined instrument before it enters
            // the shared effects chain. Signal Level remains the pre-FX drive.
            let pre_fx_eq_gains = [
                self.params.pre_fx_eq_low.value(),
                self.params.pre_fx_eq_low_mid.value(),
                self.params.pre_fx_eq_high_mid.value(),
                self.params.pre_fx_eq_high.value(),
            ];
            let (eq_pre_fx_left, eq_pre_fx_right) =
                self.pre_fx_eq.process(mixed_left, mixed_right, pre_fx_eq_gains);
            let (mixed_left, mixed_right) = if self.params.pre_fx_eq_enabled.value() {
                (eq_pre_fx_left, eq_pre_fx_right)
            } else {
                (mixed_left, mixed_right)
            };

            // Signal Level is the global pre-FX gain stage.
            let signal_gain =
                util::db_to_gain_fast(self.params.gain.smoothed.next());

            let pre_fx_left = mixed_left * signal_gain;
            let pre_fx_right = mixed_right * signal_gain;

            let (fx_left, fx_right) = self.effects.process(
                pre_fx_left,
                pre_fx_right,
                &self.params,
                tempo,
            );

            // Master Out EQ is last in the chain, after all shared effects.
            let master_eq_gains = [
                self.params.master_out_eq_low.value(),
                self.params.master_out_eq_low_mid.value(),
                self.params.master_out_eq_high_mid.value(),
                self.params.master_out_eq_high.value(),
            ];
            let (eq_master_left, eq_master_right) =
                self.master_out_eq.process(fx_left, fx_right, master_eq_gains);
            let (output_left, output_right) = if self.params.master_out_eq_enabled.value() {
                (eq_master_left, eq_master_right)
            } else {
                (fx_left, fx_right)
            };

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
