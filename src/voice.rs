
use crate::filter::SvfState;
use crate::OSCILLATOR_COUNT;

pub(crate) struct Voice {
    pub(crate) active: bool,
    pub(crate) releasing: bool,
    pub(crate) note: u8,
    pub(crate) velocity: f32,

    // Independent oscillator phases.
    pub(crate) phases: [f32; OSCILLATOR_COUNT],

    // Four independent filter memories for this MIDI voice.
    pub(crate) filter_states: [SvfState; OSCILLATOR_COUNT],

    // Independent modulation phase for each oscillator and voice.
    pub(crate) modulation_phases: [f32; OSCILLATOR_COUNT],

    // Independent WAV playback position for this voice.
    pub(crate) sample_position: f64,
    pub(crate) sample_reverse: bool,

    pub(crate) envelope: f32,
    pub(crate) release_step: f32,
    pub(crate) age: u64,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            active: false,
            releasing: false,
            note: 0,
            velocity: 0.0,
            phases: [0.0; OSCILLATOR_COUNT],
            filter_states: [SvfState::default(); OSCILLATOR_COUNT],
            modulation_phases: [0.0; OSCILLATOR_COUNT],
            sample_position: 0.0,
            sample_reverse: false,
            envelope: 0.0,
            release_step: 0.0,
            age: 0,
        }
    }
}

impl Voice {
    pub(crate) fn start(
        &mut self,
        note: u8,
        velocity: f32,
        age: u64,
        sample_length: usize,
        start_offset: f32,
        reverse: bool,
    ) {
        self.active = true;
        self.releasing = false;
        self.note = note;
        self.velocity = velocity.clamp(0.0, 1.0);

        self.phases = [0.0; OSCILLATOR_COUNT];
        self.filter_states = [SvfState::default(); OSCILLATOR_COUNT];
        self.modulation_phases = [0.0; OSCILLATOR_COUNT];

        let offset = start_offset.clamp(0.0, 1.0) as f64;
        let last_frame = sample_length.saturating_sub(1) as f64;
        self.sample_reverse = reverse;
        self.sample_position = if reverse {
            last_frame * (1.0 - offset)
        } else {
            last_frame * offset
        };

        self.envelope = 0.0;
        self.release_step = 0.0;
        self.age = age;
    }

    pub(crate) fn release(
        &mut self,
        sample_rate: f32,
        release_ms: f32,
    ) {
        if self.active && !self.releasing {
            self.releasing = true;

            let release_samples =
                (release_ms.max(1.0) * 0.001 * sample_rate).max(1.0);

            self.release_step = self.envelope / release_samples;
        }
    }
}
