
use crate::filter::SvfState;
use crate::OSCILLATOR_COUNT;

#[derive(Clone, Copy)]
enum FilterEnvelopeStage {
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

#[derive(Clone, Copy)]
pub(crate) struct FilterEnvelope {
    level: f32,
    stage: FilterEnvelopeStage,
    release_step: f32,
}

impl Default for FilterEnvelope {
    fn default() -> Self {
        Self { level: 0.0, stage: FilterEnvelopeStage::Idle, release_step: 0.0 }
    }
}

impl FilterEnvelope {
    pub(crate) fn is_idle(&self) -> bool { matches!(self.stage, FilterEnvelopeStage::Idle) }

    pub(crate) fn note_on(&mut self) {
        self.level = 0.0;
        self.stage = FilterEnvelopeStage::Attack;
        self.release_step = 0.0;
    }

    pub(crate) fn note_off(&mut self, sample_rate: f32, release_ms: f32) {
        if !matches!(self.stage, FilterEnvelopeStage::Idle | FilterEnvelopeStage::Release) {
            const MIN_RELEASE_MS: f32 = 2.0;
            let safe_release_ms = release_ms.max(MIN_RELEASE_MS);
            let samples = (safe_release_ms * 0.001 * sample_rate.max(1.0)).max(1.0);
            self.release_step = self.level / samples;
            self.stage = FilterEnvelopeStage::Release;
        }
    }

    pub(crate) fn process(&mut self, sample_rate: f32, attack_ms: f32, decay_ms: f32, sustain: f32) -> f32 {
        let sustain = sustain.clamp(0.0, 1.0);
        match self.stage {
            FilterEnvelopeStage::Idle => self.level = 0.0,
            FilterEnvelopeStage::Attack => {
                if attack_ms <= 0.0 {
                    self.level = 1.0;
                    self.stage = if decay_ms <= 0.0 { FilterEnvelopeStage::Sustain } else { FilterEnvelopeStage::Decay };
                } else {
                    self.level = (self.level + 1.0 / (attack_ms * 0.001 * sample_rate.max(1.0))).min(1.0);
                    if self.level >= 1.0 {
                        self.stage = if decay_ms <= 0.0 { FilterEnvelopeStage::Sustain } else { FilterEnvelopeStage::Decay };
                    }
                }
            }
            FilterEnvelopeStage::Decay => {
                if decay_ms <= 0.0 {
                    self.level = sustain;
                    self.stage = FilterEnvelopeStage::Sustain;
                } else {
                    let step = (1.0 - sustain) / (decay_ms * 0.001 * sample_rate.max(1.0));
                    self.level = (self.level - step).max(sustain);
                    if self.level <= sustain { self.stage = FilterEnvelopeStage::Sustain; }
                }
            }
            FilterEnvelopeStage::Sustain => self.level = sustain,
            FilterEnvelopeStage::Release => {
                self.level = (self.level - self.release_step).max(0.0);
                if self.level <= 0.000001 { self.stage = FilterEnvelopeStage::Idle; }
            }
        }
        self.level.clamp(0.0, 1.0)
    }
}

#[derive(Clone, Copy)]
enum AmplitudeEnvelopeStage { Idle, Attack, Decay, Sustain, Release }

#[derive(Clone, Copy)]
pub(crate) struct AmplitudeEnvelope {
    level: f32,
    stage: AmplitudeEnvelopeStage,
    release_step: f32,
}
impl Default for AmplitudeEnvelope {
    fn default() -> Self {
        Self { level: 0.0, stage: AmplitudeEnvelopeStage::Idle, release_step: 0.0 }
    }
}
impl AmplitudeEnvelope {
    const MIN_TIME_MS: f32 = 2.0;

    pub(crate) fn is_idle(&self) -> bool { matches!(self.stage, AmplitudeEnvelopeStage::Idle) }

    pub(crate) fn note_on(&mut self) {
        self.level = 0.0;
        self.stage = AmplitudeEnvelopeStage::Attack;
        self.release_step = 0.0;
    }
    pub(crate) fn note_off(&mut self, sample_rate: f32, release_ms: f32) {
        if !matches!(self.stage, AmplitudeEnvelopeStage::Idle | AmplitudeEnvelopeStage::Release) {
            let safe_release_ms = release_ms.max(Self::MIN_TIME_MS);
            let samples = (safe_release_ms * 0.001 * sample_rate.max(1.0)).max(1.0);
            self.release_step = self.level / samples;
            self.stage = AmplitudeEnvelopeStage::Release;
        }
    }
    pub(crate) fn process(&mut self, sample_rate: f32, attack_ms: f32, decay_ms: f32, sustain: f32) -> f32 {
        let sr = sample_rate.max(1.0);
        let attack_ms = attack_ms.max(Self::MIN_TIME_MS);
        let sustain = sustain.clamp(0.0, 1.0);
        match self.stage {
            AmplitudeEnvelopeStage::Idle => self.level = 0.0,
            AmplitudeEnvelopeStage::Attack => {
                self.level = (self.level + 1.0 / (attack_ms * 0.001 * sr)).min(1.0);
                if self.level >= 1.0 {
                    self.stage = if decay_ms <= 0.0 { AmplitudeEnvelopeStage::Sustain } else { AmplitudeEnvelopeStage::Decay };
                }
            }
            AmplitudeEnvelopeStage::Decay => {
                if decay_ms <= 0.0 {
                    self.level = sustain;
                    self.stage = AmplitudeEnvelopeStage::Sustain;
                } else {
                    let step = (1.0 - sustain) / (decay_ms * 0.001 * sr);
                    self.level = (self.level - step).max(sustain);
                    if self.level <= sustain { self.stage = AmplitudeEnvelopeStage::Sustain; }
                }
            }
            AmplitudeEnvelopeStage::Sustain => self.level = sustain,
            AmplitudeEnvelopeStage::Release => {
                self.level = (self.level - self.release_step).max(0.0);
                if self.level <= 0.000001 { self.level = 0.0; self.stage = AmplitudeEnvelopeStage::Idle; }
            }
        }
        self.level.clamp(0.0, 1.0)
    }
}

pub(crate) struct Voice {
    pub(crate) active: bool,
    pub(crate) releasing: bool,
    pub(crate) note: u8,
    // Sampler-specific interpreted MIDI key, captured when the note starts.
    pub(crate) sampler_note: u8,
    pub(crate) pitch: f32,
    pitch_target: f32,
    pitch_step: f32,
    pitch_samples_remaining: u32,
    pub(crate) velocity: f32,
    pub(crate) velocity_filter_amount: f32,
    pub(crate) velocity_filter_position: f32,
    pub(crate) velocity_amp_attack_scale: f32,
    pub(crate) velocity_filter_attack_scale: f32,
    pub(crate) velocity_filter_decay_scale: f32,

    // Independent oscillator phases.
    pub(crate) phases: [f32; OSCILLATOR_COUNT],

    // Four independent filter memories for this MIDI voice.
    pub(crate) filter_states: [SvfState; OSCILLATOR_COUNT],
    pub(crate) filter_envelopes: [FilterEnvelope; OSCILLATOR_COUNT],

    // The sampler has its own stereo filter memory and independent envelope.
    pub(crate) sampler_filter_states: [SvfState; 2],
    pub(crate) sampler_filter_envelope: FilterEnvelope,

    // Per-note amplitude envelopes: OSC 1-4, sampler, then global voice output.
    pub(crate) amplitude_envelopes: [AmplitudeEnvelope; 5],
    pub(crate) global_amplitude_envelope: AmplitudeEnvelope,

    // Independent modulation phase for each oscillator and voice.
    pub(crate) modulation_phases: [f32; OSCILLATOR_COUNT],

    // Independent WAV playback position for this voice.
    pub(crate) sample_position: f64,
    pub(crate) sample_reverse: bool,

    pub(crate) age: u64,
    pub(crate) stealing: bool,
    steal_fade_remaining: u32,
    steal_fade_total: u32,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            active: false,
            releasing: false,
            note: 0,
            sampler_note: 0,
            pitch: 0.0,
            pitch_target: 0.0,
            pitch_step: 0.0,
            pitch_samples_remaining: 0,
            velocity: 0.0,
            velocity_filter_amount: 0.0,
            velocity_filter_position: 0.0,
            velocity_amp_attack_scale: 1.0,
            velocity_filter_attack_scale: 1.0,
            velocity_filter_decay_scale: 1.0,
            phases: [0.0; OSCILLATOR_COUNT],
            filter_states: [SvfState::default(); OSCILLATOR_COUNT],
            filter_envelopes: [FilterEnvelope::default(); OSCILLATOR_COUNT],
            sampler_filter_states: [SvfState::default(); 2],
            sampler_filter_envelope: FilterEnvelope::default(),
            amplitude_envelopes: [AmplitudeEnvelope::default(); 5],
            global_amplitude_envelope: AmplitudeEnvelope::default(),
            modulation_phases: [0.0; OSCILLATOR_COUNT],
            sample_position: 0.0,
            sample_reverse: false,
            age: 0,
            stealing: false,
            steal_fade_remaining: 0,
            steal_fade_total: 0,
        }
    }
}

impl Voice {
    pub(crate) fn start(
        &mut self,
        note: u8,
        sampler_note: u8,
        velocity: f32,
        age: u64,
        sample_length: usize,
        start_offset: f32,
        reverse: bool,
        velocity_filter_amount: f32,
        velocity_amp_attack_amount: f32,
        velocity_filter_attack_amount: f32,
        velocity_filter_decay_amount: f32,
    ) {
        self.active = true;
        self.releasing = false;
        self.stealing = false;
        self.steal_fade_remaining = 0;
        self.steal_fade_total = 0;
        self.note = note;
        self.sampler_note = sampler_note;
        self.pitch = note as f32;
        self.pitch_target = self.pitch;
        self.pitch_step = 0.0;
        self.pitch_samples_remaining = 0;
        self.velocity = velocity.clamp(0.0, 1.0);
        let velocity_position = ((self.velocity * 127.0 - 64.0) / 63.0).clamp(-1.0, 1.0);
        self.velocity_filter_position = velocity_position;
        self.velocity_filter_amount = velocity_filter_amount.clamp(-1.0, 1.0);
        // Full velocity modulation spans 4x faster to 4x slower.
        // Parameter-specific safety limits are applied when the envelope runs.
        let time_scale = |amount: f32| {
            4.0_f32.powf(-velocity_position * amount.clamp(-1.0, 1.0)).clamp(0.25, 4.0)
        };
        self.velocity_amp_attack_scale = time_scale(velocity_amp_attack_amount);
        self.velocity_filter_attack_scale = time_scale(velocity_filter_attack_amount);
        self.velocity_filter_decay_scale = time_scale(velocity_filter_decay_amount);

        self.phases = [0.0; OSCILLATOR_COUNT];
        self.filter_states = [SvfState::default(); OSCILLATOR_COUNT];
        self.filter_envelopes = [FilterEnvelope::default(); OSCILLATOR_COUNT];
        for envelope in &mut self.filter_envelopes { envelope.note_on(); }
        self.sampler_filter_states = [SvfState::default(); 2];
        self.sampler_filter_envelope = FilterEnvelope::default();
        self.sampler_filter_envelope.note_on();
        self.amplitude_envelopes = [AmplitudeEnvelope::default(); 5];
        for envelope in &mut self.amplitude_envelopes { envelope.note_on(); }
        self.global_amplitude_envelope = AmplitudeEnvelope::default();
        self.global_amplitude_envelope.note_on();
        self.modulation_phases = [0.0; OSCILLATOR_COUNT];

        let offset = start_offset.clamp(0.0, 1.0) as f64;
        let last_frame = sample_length.saturating_sub(1) as f64;
        self.sample_reverse = reverse;
        self.sample_position = if reverse {
            last_frame * (1.0 - offset)
        } else {
            last_frame * offset
        };

        self.age = age;
    }

    /// Set a new pitch target, gliding from the current pitch over the requested time.
    pub(crate) fn set_portamento(&mut self, start_pitch: f32, target_note: u8, time_ms: f32, sample_rate: f32) {
        self.pitch = start_pitch;
        self.pitch_target = target_note as f32;
        let samples = (time_ms.max(0.0) * 0.001 * sample_rate.max(1.0)).round() as u32;
        self.pitch_samples_remaining = samples;
        if samples == 0 {
            self.pitch = self.pitch_target;
            self.pitch_step = 0.0;
        } else {
            self.pitch_step = (self.pitch_target - self.pitch) / samples as f32;
        }
    }

    /// Advance the glide once per output sample and return the current MIDI pitch.
    pub(crate) fn advance_pitch(&mut self) -> f32 {
        if self.pitch_samples_remaining > 0 {
            self.pitch += self.pitch_step;
            self.pitch_samples_remaining -= 1;
            if self.pitch_samples_remaining == 0 {
                self.pitch = self.pitch_target;
                self.pitch_step = 0.0;
            }
        }
        self.pitch
    }

    /// Start a dedicated 4 ms anti-click fade when a MIDI note is replaced.
    pub(crate) fn begin_steal(&mut self, sample_rate: f32) {
        if self.active && !self.stealing {
            self.stealing = true;
            self.steal_fade_total = (sample_rate.max(1.0) * 0.004).round().max(1.0) as u32;
            self.steal_fade_remaining = self.steal_fade_total;
        }
    }

    pub(crate) fn steal_fade_gain(&mut self) -> f32 {
        if !self.stealing { return 1.0; }
        if self.steal_fade_remaining == 0 {
            self.active = false;
            return 0.0;
        }
        let gain = if self.steal_fade_total <= 1 {
            0.0
        } else {
            (self.steal_fade_remaining - 1) as f32 / (self.steal_fade_total - 1) as f32
        };
        self.steal_fade_remaining -= 1;
        if self.steal_fade_remaining == 0 { self.active = false; }
        gain
    }

    pub(crate) fn release(
        &mut self,
        sample_rate: f32,
        filter_release_ms: [f32; OSCILLATOR_COUNT],
        sampler_filter_release_ms: f32,
        amplitude_release_ms: [f32; 5],
        global_amplitude_release_ms: f32,
    ) {
        if self.active && !self.releasing {
            self.releasing = true;
            for (index, envelope) in self.filter_envelopes.iter_mut().enumerate() {
                envelope.note_off(sample_rate, filter_release_ms[index]);
            }
            self.sampler_filter_envelope.note_off(sample_rate, sampler_filter_release_ms);
            for (index, envelope) in self.amplitude_envelopes.iter_mut().enumerate() {
                envelope.note_off(sample_rate, amplitude_release_ms[index]);
            }
            self.global_amplitude_envelope.note_off(sample_rate, global_amplitude_release_ms);
        }
    }
}


#[cfg(test)]
mod filter_envelope_tests {
    use super::FilterEnvelope;

    #[test]
    fn default_box_envelope_is_full_while_held_and_drops_on_note_off() {
        let mut envelope = FilterEnvelope::default();
        envelope.note_on();

        assert!((envelope.process(48_000.0, 0.0, 0.0, 1.0) - 1.0).abs() < 0.0001);
        assert!((envelope.process(48_000.0, 0.0, 0.0, 1.0) - 1.0).abs() < 0.0001);

        envelope.note_off(48_000.0, 0.0);
        assert_eq!(envelope.process(48_000.0, 0.0, 0.0, 1.0), 0.0);
    }

    #[test]
    fn attack_decay_sustain_and_release_follow_their_stages() {
        let mut envelope = FilterEnvelope::default();
        envelope.note_on();

        assert!((envelope.process(1_000.0, 1.0, 1.0, 0.5) - 1.0).abs() < 0.0001);
        assert!((envelope.process(1_000.0, 1.0, 1.0, 0.5) - 0.5).abs() < 0.0001);
        assert!((envelope.process(1_000.0, 1.0, 1.0, 0.5) - 0.5).abs() < 0.0001);

        envelope.note_off(1_000.0, 100.0);
        let released = envelope.process(1_000.0, 1.0, 1.0, 0.5);
        assert!(released < 0.5 && released > 0.49);
    }
}
