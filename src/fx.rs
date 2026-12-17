
use crate::eq::FourBandEq;
use crate::parameters::HybridSynthParams;

const MAX_DELAY_SECONDS: f32 = 4.5;

struct CombFilter {
    buffer: Vec<f32>,
    position: usize,
    damping_state: f32,
}

impl CombFilter {
    fn new(sample_rate: f32) -> Self {
        let size = (sample_rate * 0.15).ceil() as usize + 2;

        Self {
            buffer: vec![0.0; size],
            position: 0,
            damping_state: 0.0,
        }
    }

    fn reset(&mut self) {
        self.buffer.fill(0.0);
        self.position = 0;
        self.damping_state = 0.0;
    }

    fn process(
        &mut self,
        input: f32,
        delay_samples: usize,
        feedback: f32,
        damping: f32,
    ) -> f32 {
        if self.buffer.is_empty() {
            return 0.0;
        }

        let length = self.buffer.len();
        let delay = delay_samples.clamp(1, length - 1);
        let read_position = (self.position + length - delay) % length;

        let delayed = self.buffer[read_position];

        self.damping_state +=
            (delayed - self.damping_state) * (1.0 - damping);

        self.buffer[self.position] =
            input + self.damping_state * feedback;

        self.position = (self.position + 1) % length;

        delayed
    }
}

struct Reverb {
    left: [CombFilter; 4],
    right: [CombFilter; 4],
}

impl Reverb {
    fn new(sample_rate: f32) -> Self {
        Self {
            left: std::array::from_fn(|_| CombFilter::new(sample_rate)),
            right: std::array::from_fn(|_| CombFilter::new(sample_rate)),
        }
    }

    fn reset(&mut self) {
        for comb in &mut self.left {
            comb.reset();
        }

        for comb in &mut self.right {
            comb.reset();
        }
    }

    fn process(
        &mut self,
        left_input: f32,
        right_input: f32,
        sample_rate: f32,
        size: f32,
        decay: f32,
        damping: f32,
    ) -> (f32, f32) {
        let base_delays = [0.0297, 0.0371, 0.0411, 0.0437];
        let size_scale = 0.65 + size * 0.007;

        let damping = (damping * 0.0095).clamp(0.0, 0.95);
        let decay = decay.max(0.1);

        let mut left_output = 0.0;
        let mut right_output = 0.0;

        for index in 0..4 {
            let delay_seconds = base_delays[index] * size_scale;

            let delay_samples =
                (delay_seconds * sample_rate).round() as usize;

            let feedback =
                (-3.0 * delay_seconds / decay).exp().clamp(0.0, 0.96);

            left_output += self.left[index].process(
                left_input,
                delay_samples,
                feedback,
                damping,
            );

            right_output += self.right[index].process(
                right_input,
                delay_samples,
                feedback,
                damping,
            );
        }

        (left_output * 0.25, right_output * 0.25)
    }
}

struct StereoDelay {
    left: Vec<f32>,
    right: Vec<f32>,
    position: usize,
}

impl StereoDelay {
    fn new(sample_rate: f32) -> Self {
        let size = (sample_rate * MAX_DELAY_SECONDS).ceil() as usize + 2;

        Self {
            left: vec![0.0; size],
            right: vec![0.0; size],
            position: 0,
        }
    }

    fn reset(&mut self) {
        self.left.fill(0.0);
        self.right.fill(0.0);
        self.position = 0;
    }

    fn process(
        &mut self,
        input_left: f32,
        input_right: f32,
        sample_rate: f32,
        tempo: f32,
        division: usize,
        feedback: f32,
        stereo: f32,
    ) -> (f32, f32) {
        if self.left.is_empty() {
            return (0.0, 0.0);
        }

        const BEAT_DIVISIONS: [f32; 8] = [
            4.0,       // Whole note
            2.0,       // Half note
            1.0,       // Quarter note
            0.5,       // Eighth note
            0.25,      // Sixteenth note
            0.75,      // Dotted eighth
            1.5,       // Dotted quarter
            1.0 / 3.0, // Eighth-note triplet
        ];

        let beats = BEAT_DIVISIONS[division.min(7)];

        let delay_seconds =
            (beats * 60.0 / tempo.max(1.0)).clamp(0.001, MAX_DELAY_SECONDS);

        let delay_samples =
            (delay_seconds * sample_rate).round() as usize;

        let length = self.left.len();
        let delay = delay_samples.clamp(1, length - 1);

        let read_position =
            (self.position + length - delay) % length;

        let delayed_left = self.left[read_position];
        let delayed_right = self.right[read_position];

        let crossfeed = stereo.clamp(0.0, 1.0);

        let feedback_left =
            delayed_left * (1.0 - crossfeed)
            + delayed_right * crossfeed;

        let feedback_right =
            delayed_right * (1.0 - crossfeed)
            + delayed_left * crossfeed;

        self.left[self.position] =
            input_left + feedback_left * feedback;

        self.right[self.position] =
            input_right + feedback_right * feedback;

        self.position = (self.position + 1) % length;

        (delayed_left, delayed_right)
    }
}

pub(crate) struct Effects {
    sample_rate: f32,
    reverb: Reverb,
    delay: StereoDelay,
    delay_wet_eq: FourBandEq,
    reverb_wet_eq: FourBandEq,
    compressor_envelope: f32,
}

impl Default for Effects {
    fn default() -> Self {
        Self {
            sample_rate: 44_100.0,
            reverb: Reverb::new(44_100.0),
            delay: StereoDelay::new(44_100.0),
            delay_wet_eq: FourBandEq::new(44_100.0),
            reverb_wet_eq: FourBandEq::new(44_100.0),
            compressor_envelope: 0.0,
        }
    }
}

impl Effects {
    pub(crate) fn prepare(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate.max(1.0);

        self.reverb = Reverb::new(self.sample_rate);
        self.delay = StereoDelay::new(self.sample_rate);
        self.delay_wet_eq.prepare(self.sample_rate);
        self.reverb_wet_eq.prepare(self.sample_rate);

        self.reset();
    }

    pub(crate) fn reset(&mut self) {
        self.reverb.reset();
        self.delay.reset();
        self.delay_wet_eq.reset();
        self.reverb_wet_eq.reset();
        self.compressor_envelope = 0.0;
    }

    pub(crate) fn process(
        &mut self,
        input_left: f32,
        input_right: f32,
        params: &HybridSynthParams,
        tempo: f32,
    ) -> (f32, f32) {
        let sample_rate = self.sample_rate;

        let mut left = input_left;
        let mut right = input_right;

        // DRIVE
        let drive_amount = params.drive_amount.smoothed.next();
        let drive_mix = params.drive_mix.smoothed.next() * 0.01;

        if params.drive_enabled.value() {
            let drive_gain = 10.0_f32.powf(drive_amount / 20.0);
            let normalization = drive_gain.tanh().max(0.0001);

            let driven_left = (left * drive_gain).tanh() / normalization;
            let driven_right = (right * drive_gain).tanh() / normalization;

            left += (driven_left - left) * drive_mix;
            right += (driven_right - right) * drive_mix;
        }

        // COMPRESSOR
        let compressor_amount =
            params.compressor_amount.smoothed.next() * 0.01;

        let compressor_mix =
            params.compressor_mix.smoothed.next() * 0.01;

        if params.compressor_enabled.value() {
            let detector = left.abs().max(right.abs());

            let attack_coefficient = (-1.0 / (0.010 * sample_rate)).exp();
            let release_coefficient = (-1.0 / (0.120 * sample_rate)).exp();

            let coefficient = if detector > self.compressor_envelope {
                attack_coefficient
            } else {
                release_coefficient
            };

            self.compressor_envelope =
                coefficient * self.compressor_envelope
                + (1.0 - coefficient) * detector;

            let threshold_db = -6.0 - compressor_amount * 24.0;
            let ratio = 1.0 + compressor_amount * 7.0;
            let level_db = 20.0
                * self.compressor_envelope.max(0.000001).log10();
            let over_threshold = level_db - threshold_db;

            let reduction_db = if over_threshold > 0.0 {
                over_threshold * (1.0 - 1.0 / ratio)
            } else {
                0.0
            };

            let compressor_gain =
                10.0_f32.powf(-reduction_db / 20.0);

            left += (left * compressor_gain - left) * compressor_mix;
            right += (right * compressor_gain - right) * compressor_mix;
        } else {
            // Do not resume a stale detector envelope when re-enabled.
            self.compressor_envelope = 0.0;
        }

        // REVERB
        let reverb_size =
            params.reverb_size.smoothed.next();

        let reverb_decay =
            params.reverb_decay.smoothed.next();

        let reverb_damping =
            params.reverb_damping.smoothed.next();

        let reverb_mix =
            params.reverb_mix.smoothed.next() * 0.01;

        let (wet_left, wet_right) = self.reverb.process(
            left,
            right,
            sample_rate,
            reverb_size,
            reverb_decay,
            reverb_damping,
        );

        let reverb_eq_gains = [
            params.reverb_wet_eq_low.value(),
            params.reverb_wet_eq_low_mid.value(),
            params.reverb_wet_eq_high_mid.value(),
            params.reverb_wet_eq_high.value(),
        ];
        let (eq_reverb_left, eq_reverb_right) =
            self.reverb_wet_eq.process(wet_left, wet_right, reverb_eq_gains);
        let (wet_left, wet_right) = if params.reverb_wet_eq_enabled.value() {
            (eq_reverb_left, eq_reverb_right)
        } else {
            (wet_left, wet_right)
        };

        if params.reverb_enabled.value() {
            left += (wet_left - left) * reverb_mix;
            right += (wet_right - right) * reverb_mix;
        }

        // DELAY
        let delay_division =
            params.delay_time.value().round() as usize;

        let delay_feedback =
            params.delay_feedback.smoothed.next() * 0.01;

        let delay_stereo =
            params.delay_stereo.smoothed.next() * 0.01;

        let delay_mix =
            params.delay_mix.smoothed.next() * 0.01;

        let (delayed_left, delayed_right) = self.delay.process(
            left,
            right,
            sample_rate,
            tempo,
            delay_division,
            delay_feedback,
            delay_stereo,
        );

        let delay_eq_gains = [
            params.delay_wet_eq_low.value(),
            params.delay_wet_eq_low_mid.value(),
            params.delay_wet_eq_high_mid.value(),
            params.delay_wet_eq_high.value(),
        ];
        let (eq_delay_left, eq_delay_right) =
            self.delay_wet_eq.process(delayed_left, delayed_right, delay_eq_gains);
        let (delayed_left, delayed_right) = if params.delay_wet_eq_enabled.value() {
            (eq_delay_left, eq_delay_right)
        } else {
            (delayed_left, delayed_right)
        };

        if params.delay_enabled.value() {
            left += (delayed_left - left) * delay_mix;
            right += (delayed_right - right) * delay_mix;
        }

        (left, right)
    }
}

