//! Reusable four-band stereo crossover EQ.
//!
//! Three Linkwitz-Riley fourth-order crossovers split the signal at 150 Hz,
//! 600 Hz, and 3 kHz. The lower bands are phase-compensated through the later
//! crossover all-pass paths so all four bands recombine flat at 0 dB.
//! Each band gain ranges from exact mute (-infinity) to +12 dB.

const CROSSOVER_HZ: [f32; 3] = [150.0, 600.0, 3_000.0];
const BUTTERWORTH_Q: f32 = 0.707_106_77;
const GAIN_SMOOTHING_SECONDS: f32 = 0.010;
const MUTE_DB: f32 = -90.0;

#[derive(Clone, Copy)]
struct Coefficients { b0: f32, b1: f32, b2: f32, a1: f32, a2: f32 }

impl Coefficients {
    fn low_pass(sample_rate: f32, frequency: f32) -> Self {
        let w = std::f32::consts::TAU * frequency / sample_rate;
        let (sin, cos) = w.sin_cos();
        let alpha = sin / (2.0 * BUTTERWORTH_Q);
        let a0 = 1.0 + alpha;
        Self {
            b0: ((1.0 - cos) * 0.5) / a0,
            b1: (1.0 - cos) / a0,
            b2: ((1.0 - cos) * 0.5) / a0,
            a1: (-2.0 * cos) / a0,
            a2: (1.0 - alpha) / a0,
        }
    }

    fn high_pass(sample_rate: f32, frequency: f32) -> Self {
        let w = std::f32::consts::TAU * frequency / sample_rate;
        let (sin, cos) = w.sin_cos();
        let alpha = sin / (2.0 * BUTTERWORTH_Q);
        let a0 = 1.0 + alpha;
        Self {
            b0: ((1.0 + cos) * 0.5) / a0,
            b1: (-(1.0 + cos)) / a0,
            b2: ((1.0 + cos) * 0.5) / a0,
            a1: (-2.0 * cos) / a0,
            a2: (1.0 - alpha) / a0,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct BiquadState { z1: f32, z2: f32 }

impl BiquadState {
    #[inline]
    fn process(&mut self, input: f32, c: Coefficients) -> f32 {
        let output = c.b0 * input + self.z1;
        self.z1 = c.b1 * input - c.a1 * output + self.z2;
        self.z2 = c.b2 * input - c.a2 * output;
        output
    }
}

/// One LR4 crossover channel: two cascaded Butterworth sections per branch.
struct SplitChannel {
    lp_coeff: Coefficients,
    hp_coeff: Coefficients,
    lp_a: BiquadState,
    lp_b: BiquadState,
    hp_a: BiquadState,
    hp_b: BiquadState,
}

impl SplitChannel {
    fn new(sample_rate: f32, frequency: f32) -> Self {
        Self {
            lp_coeff: Coefficients::low_pass(sample_rate, frequency),
            hp_coeff: Coefficients::high_pass(sample_rate, frequency),
            lp_a: BiquadState::default(),
            lp_b: BiquadState::default(),
            hp_a: BiquadState::default(),
            hp_b: BiquadState::default(),
        }
    }

    #[inline]
    fn process(&mut self, input: f32) -> (f32, f32) {
        let low = self.lp_b.process(self.lp_a.process(input, self.lp_coeff), self.lp_coeff);
        let high = self.hp_b.process(self.hp_a.process(input, self.hp_coeff), self.hp_coeff);
        (low, high)
    }

    #[inline]
    fn all_pass(&mut self, input: f32) -> f32 {
        let (low, high) = self.process(input);
        low + high
    }

    fn reset(&mut self) {
        self.lp_a = BiquadState::default();
        self.lp_b = BiquadState::default();
        self.hp_a = BiquadState::default();
        self.hp_b = BiquadState::default();
    }
}

struct StereoSplit { left: SplitChannel, right: SplitChannel }

impl StereoSplit {
    fn new(sample_rate: f32, frequency: f32) -> Self {
        Self {
            left: SplitChannel::new(sample_rate, frequency),
            right: SplitChannel::new(sample_rate, frequency),
        }
    }

    #[inline]
    fn process(&mut self, left: f32, right: f32) -> ((f32, f32), (f32, f32)) {
        (self.left.process(left), self.right.process(right))
    }

    #[inline]
    fn all_pass(&mut self, left: f32, right: f32) -> (f32, f32) {
        (self.left.all_pass(left), self.right.all_pass(right))
    }

    fn reset(&mut self) {
        self.left.reset();
        self.right.reset();
    }
}

#[derive(Clone, Copy)]
struct GainRamp { current: f32, target: f32, step: f32, remaining: u32, last_db: f32 }

impl Default for GainRamp {
    fn default() -> Self {
        Self { current: 1.0, target: 1.0, step: 0.0, remaining: 0, last_db: f32::NAN }
    }
}

impl GainRamp {
    fn set_target(&mut self, sample_rate: f32, gain_db: f32) {
        let gain_db = gain_db.clamp(MUTE_DB, 12.0);
        if (gain_db - self.last_db).abs() < 0.0001 { return; }
        self.last_db = gain_db;
        self.target = if gain_db <= MUTE_DB { 0.0 } else { 10.0_f32.powf(gain_db / 20.0) };
        self.remaining = (sample_rate * GAIN_SMOOTHING_SECONDS).round().max(1.0) as u32;
        self.step = (self.target - self.current) / self.remaining as f32;
    }

    #[inline]
    fn next(&mut self) -> f32 {
        if self.remaining > 0 {
            self.current += self.step;
            self.remaining -= 1;
            if self.remaining == 0 { self.current = self.target; }
        }
        self.current
    }
}

/// One independent stereo instance of Dombré's four-band crossover EQ.
pub(crate) struct FourBandEq {
    sample_rate: f32,
    split_low: StereoSplit,
    split_low_mid: StereoSplit,
    split_high_mid: StereoSplit,
    // All-pass compensation keeps the parallel bands phase-aligned when summed.
    low_through_mid: StereoSplit,
    low_through_high: StereoSplit,
    low_mid_through_high: StereoSplit,
    gains: [GainRamp; 4],
}

impl Default for FourBandEq {
    fn default() -> Self { Self::new(44_100.0) }
}

impl FourBandEq {
    pub(crate) fn new(sample_rate: f32) -> Self {
        let sample_rate = sample_rate.max(1.0);
        Self {
            sample_rate,
            split_low: StereoSplit::new(sample_rate, CROSSOVER_HZ[0]),
            split_low_mid: StereoSplit::new(sample_rate, CROSSOVER_HZ[1]),
            split_high_mid: StereoSplit::new(sample_rate, CROSSOVER_HZ[2]),
            low_through_mid: StereoSplit::new(sample_rate, CROSSOVER_HZ[1]),
            low_through_high: StereoSplit::new(sample_rate, CROSSOVER_HZ[2]),
            low_mid_through_high: StereoSplit::new(sample_rate, CROSSOVER_HZ[2]),
            gains: [GainRamp::default(); 4],
        }
    }

    pub(crate) fn prepare(&mut self, sample_rate: f32) {
        *self = Self::new(sample_rate);
    }

    pub(crate) fn reset(&mut self) {
        self.split_low.reset();
        self.split_low_mid.reset();
        self.split_high_mid.reset();
        self.low_through_mid.reset();
        self.low_through_high.reset();
        self.low_mid_through_high.reset();
    }

    /// Process one stereo sample. Gains are ordered low, low-mid, high-mid, high.
    #[inline]
    pub(crate) fn process(
        &mut self,
        input_left: f32,
        input_right: f32,
        gains_db: [f32; 4],
    ) -> (f32, f32) {
        for (ramp, gain) in self.gains.iter_mut().zip(gains_db) {
            ramp.set_target(self.sample_rate, gain);
        }

        let ((low_1_l, high_1_l), (low_1_r, high_1_r)) =
            self.split_low.process(input_left, input_right);

        let low_1_mid = self.low_through_mid.all_pass(low_1_l, low_1_r);
        let low_1_aligned = self.low_through_high.all_pass(low_1_mid.0, low_1_mid.1);

        let ((low_2_l, high_2_l), (low_2_r, high_2_r)) =
            self.split_low_mid.process(high_1_l, high_1_r);
        let low_2_aligned = self.low_mid_through_high.all_pass(low_2_l, low_2_r);

        let ((low_3_l, high_3_l), (low_3_r, high_3_r)) =
            self.split_high_mid.process(high_2_l, high_2_r);

        let low = self.gains[0].next();
        let low_mid = self.gains[1].next();
        let high_mid = self.gains[2].next();
        let high = self.gains[3].next();

        let left = low_1_aligned.0 * low
            + low_2_aligned.0 * low_mid
            + low_3_l * high_mid
            + high_3_l * high;
        let right = low_1_aligned.1 * low
            + low_2_aligned.1 * low_mid
            + low_3_r * high_mid
            + high_3_r * high;
        (left, right)
    }
}

#[cfg(test)]
mod tests {
    use super::FourBandEq;

    fn measured_gain(gains: [f32; 4], frequency: f32) -> f32 {
        let mut eq = FourBandEq::new(48_000.0);
        let mut input_energy = 0.0;
        let mut output_energy = 0.0;
        for index in 0..48_000 {
            let input = (std::f32::consts::TAU * frequency * index as f32 / 48_000.0).sin();
            let (left, _) = eq.process(input, 0.0, gains);
            if index > 12_000 {
                input_energy += input * input;
                output_energy += left * left;
            }
        }
        (output_energy / input_energy).sqrt()
    }

    #[test]
    fn neutral_bands_recombine_with_flat_magnitude() {
        for frequency in [60.0, 300.0, 1_500.0, 6_000.0, 12_000.0] {
            let gain = measured_gain([0.0; 4], frequency);
            assert!((gain - 1.0).abs() < 0.015, "{frequency} Hz: {gain}");
        }
    }

    #[test]
    fn minimum_gain_mutes_its_frequency_band() {
        assert!(measured_gain([-90.0, 0.0, 0.0, 0.0], 60.0) < 0.01);
        assert!(measured_gain([0.0, -90.0, 0.0, 0.0], 300.0) < 0.10);
        assert!(measured_gain([0.0, 0.0, -90.0, 0.0], 1_500.0) < 0.10);
        assert!(measured_gain([0.0, 0.0, 0.0, -90.0], 6_000.0) < 0.10);
    }

    #[test]
    fn positive_gain_boosts_only_selected_band() {
        let low_boost = measured_gain([12.0, 0.0, 0.0, 0.0], 60.0);
        let high_unity = measured_gain([0.0; 4], 6_000.0);
        assert!(low_boost > 3.8);
        assert!((high_unity - 1.0).abs() < 0.015);
    }
}
