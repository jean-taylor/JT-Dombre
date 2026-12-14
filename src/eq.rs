//! Reusable four-band stereo EQ DSP.
//!
//! Fixed topology: 100 Hz low shelf, 500 Hz bell, 2 kHz bell,
//! and 8 kHz high shelf. Band gains are limited to -12..+12 dB.
//! Coefficients ramp over 10 ms when a gain changes, avoiding zipper noise
//! without recalculating trigonometric filter coefficients every sample.

const FREQUENCIES_HZ: [f32; 4] = [100.0, 500.0, 2_000.0, 8_000.0];
const BELL_Q: f32 = 0.707_106_77;
const SHELF_SLOPE: f32 = 1.0;
const COEFFICIENT_SMOOTHING_SECONDS: f32 = 0.010;

#[derive(Clone, Copy)]
struct Coefficients {
    b0: f32, b1: f32, b2: f32, a1: f32, a2: f32,
}

impl Coefficients {
    fn identity() -> Self {
        Self { b0: 1.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0 }
    }

    fn difference(self, other: Self) -> Self {
        Self {
            b0: self.b0 - other.b0,
            b1: self.b1 - other.b1,
            b2: self.b2 - other.b2,
            a1: self.a1 - other.a1,
            a2: self.a2 - other.a2,
        }
    }

    fn add(self, other: Self) -> Self {
        Self {
            b0: self.b0 + other.b0,
            b1: self.b1 + other.b1,
            b2: self.b2 + other.b2,
            a1: self.a1 + other.a1,
            a2: self.a2 + other.a2,
        }
    }

    fn scale(self, amount: f32) -> Self {
        Self {
            b0: self.b0 * amount,
            b1: self.b1 * amount,
            b2: self.b2 * amount,
            a1: self.a1 * amount,
            a2: self.a2 * amount,
        }
    }
}

struct CoefficientRamp {
    current: Coefficients,
    target: Coefficients,
    step: Coefficients,
    remaining: u32,
    last_gain_db: f32,
}

impl Default for CoefficientRamp {
    fn default() -> Self {
        let identity = Coefficients::identity();
        Self {
            current: identity,
            target: identity,
            step: Coefficients { b0: 0.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0 },
            remaining: 0,
            last_gain_db: f32::NAN,
        }
    }
}

impl CoefficientRamp {
    fn set_gain(&mut self, sample_rate: f32, index: usize, gain_db: f32) {
        let gain_db = gain_db.clamp(-12.0, 12.0);
        if (gain_db - self.last_gain_db).abs() < 0.0001 {
            return;
        }

        self.last_gain_db = gain_db;
        self.target = match index {
            0 => low_shelf(sample_rate, FREQUENCIES_HZ[index], gain_db, SHELF_SLOPE),
            1 | 2 => peaking(sample_rate, FREQUENCIES_HZ[index], gain_db, BELL_Q),
            _ => high_shelf(sample_rate, FREQUENCIES_HZ[index], gain_db, SHELF_SLOPE),
        };

        self.remaining = (sample_rate * COEFFICIENT_SMOOTHING_SECONDS)
            .round().max(1.0) as u32;
        self.step = self.target.difference(self.current).scale(1.0 / self.remaining as f32);
    }

    #[inline]
    fn next(&mut self) -> Coefficients {
        if self.remaining > 0 {
            self.current = self.current.add(self.step);
            self.remaining -= 1;
            if self.remaining == 0 {
                self.current = self.target;
            }
        }
        self.current
    }
}

#[derive(Clone, Copy, Default)]
struct ChannelState { z1: f32, z2: f32 }

impl ChannelState {
    #[inline]
    fn process(&mut self, input: f32, c: Coefficients) -> f32 {
        // Direct Form II Transposed; left and right memories are independent.
        let output = c.b0 * input + self.z1;
        self.z1 = c.b1 * input - c.a1 * output + self.z2;
        self.z2 = c.b2 * input - c.a2 * output;
        output
    }
}

#[derive(Default)]
struct StereoBand { left: ChannelState, right: ChannelState }

impl StereoBand {
    #[inline]
    fn process(&mut self, left: f32, right: f32, c: Coefficients) -> (f32, f32) {
        (self.left.process(left, c), self.right.process(right, c))
    }
}

/// One independent stereo instance of Dombré's four-band EQ.
pub(crate) struct FourBandEq {
    sample_rate: f32,
    bands: [StereoBand; 4],
    ramps: [CoefficientRamp; 4],
}

impl Default for FourBandEq {
    fn default() -> Self { Self::new(44_100.0) }
}

impl FourBandEq {
    pub(crate) fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate: sample_rate.max(1.0),
            bands: std::array::from_fn(|_| StereoBand::default()),
            ramps: std::array::from_fn(|_| CoefficientRamp::default()),
        }
    }

    pub(crate) fn prepare(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate.max(1.0);
        self.reset();
        for ramp in &mut self.ramps {
            *ramp = CoefficientRamp::default();
        }
    }

    pub(crate) fn reset(&mut self) {
        self.bands = std::array::from_fn(|_| StereoBand::default());
    }

    /// Process one stereo sample. Gains are ordered low, low-mid, high-mid, high.
    #[inline]
    pub(crate) fn process(
        &mut self,
        input_left: f32,
        input_right: f32,
        gains_db: [f32; 4],
    ) -> (f32, f32) {
        let mut left = input_left;
        let mut right = input_right;

        for index in 0..4 {
            self.ramps[index].set_gain(self.sample_rate, index, gains_db[index]);
            let coefficients = self.ramps[index].next();
            (left, right) = self.bands[index].process(left, right, coefficients);
        }

        (left, right)
    }
}

#[inline]
fn normalized(b0: f32, b1: f32, b2: f32, a0: f32, a1: f32, a2: f32) -> Coefficients {
    let inverse_a0 = 1.0 / a0;
    Coefficients {
        b0: b0 * inverse_a0, b1: b1 * inverse_a0, b2: b2 * inverse_a0,
        a1: a1 * inverse_a0, a2: a2 * inverse_a0,
    }
}

#[inline]
fn safe_frequency(sample_rate: f32, frequency: f32) -> f32 {
    frequency.clamp(1.0, (sample_rate * 0.45).max(1.0))
}

fn peaking(sample_rate: f32, frequency: f32, gain_db: f32, q: f32) -> Coefficients {
    if gain_db.abs() < 0.0001 { return Coefficients::identity(); }
    let frequency = safe_frequency(sample_rate, frequency);
    let omega = std::f32::consts::TAU * frequency / sample_rate;
    let (sin, cos) = omega.sin_cos();
    let alpha = sin / (2.0 * q.max(0.1));
    let a = 10.0_f32.powf(gain_db / 40.0);
    normalized(
        1.0 + alpha * a, -2.0 * cos, 1.0 - alpha * a,
        1.0 + alpha / a, -2.0 * cos, 1.0 - alpha / a,
    )
}

fn low_shelf(sample_rate: f32, frequency: f32, gain_db: f32, slope: f32) -> Coefficients {
    if gain_db.abs() < 0.0001 { return Coefficients::identity(); }
    let frequency = safe_frequency(sample_rate, frequency);
    let omega = std::f32::consts::TAU * frequency / sample_rate;
    let (sin, cos) = omega.sin_cos();
    let a = 10.0_f32.powf(gain_db / 40.0);
    let alpha = sin * 0.5
        * (((a + 1.0 / a) * (1.0 / slope - 1.0) + 2.0).max(0.0)).sqrt();
    let beta = 2.0 * a.sqrt() * alpha;
    normalized(
        a * ((a + 1.0) - (a - 1.0) * cos + beta),
        2.0 * a * ((a - 1.0) - (a + 1.0) * cos),
        a * ((a + 1.0) - (a - 1.0) * cos - beta),
        (a + 1.0) + (a - 1.0) * cos + beta,
        -2.0 * ((a - 1.0) + (a + 1.0) * cos),
        (a + 1.0) + (a - 1.0) * cos - beta,
    )
}

fn high_shelf(sample_rate: f32, frequency: f32, gain_db: f32, slope: f32) -> Coefficients {
    if gain_db.abs() < 0.0001 { return Coefficients::identity(); }
    let frequency = safe_frequency(sample_rate, frequency);
    let omega = std::f32::consts::TAU * frequency / sample_rate;
    let (sin, cos) = omega.sin_cos();
    let a = 10.0_f32.powf(gain_db / 40.0);
    let alpha = sin * 0.5
        * (((a + 1.0 / a) * (1.0 / slope - 1.0) + 2.0).max(0.0)).sqrt();
    let beta = 2.0 * a.sqrt() * alpha;
    normalized(
        a * ((a + 1.0) + (a - 1.0) * cos + beta),
        -2.0 * a * ((a - 1.0) + (a + 1.0) * cos),
        a * ((a + 1.0) + (a - 1.0) * cos - beta),
        (a + 1.0) - (a - 1.0) * cos + beta,
        2.0 * ((a - 1.0) - (a + 1.0) * cos),
        (a + 1.0) - (a - 1.0) * cos - beta,
    )
}

#[cfg(test)]
mod tests {
    use super::FourBandEq;

    #[test]
    fn zero_gain_is_transparent() {
        let mut eq = FourBandEq::new(48_000.0);
        for index in 0..256 {
            let input = ((index as f32) * 0.17).sin() * 0.7;
            let (left, right) = eq.process(input, -input, [0.0; 4]);
            assert!((left - input).abs() < 1.0e-6);
            assert!((right + input).abs() < 1.0e-6);
        }
    }

    #[test]
    fn channels_have_independent_filter_state() {
        let mut eq = FourBandEq::new(48_000.0);
        let mut left_energy = 0.0;
        let mut right_energy = 0.0;
        for index in 0..512 {
            let input = if index == 0 { 1.0 } else { 0.0 };
            let (left, right) = eq.process(input, 0.0, [12.0, 0.0, 0.0, 0.0]);
            left_energy += left * left;
            right_energy += right * right;
        }
        assert!(left_energy > 0.0);
        assert_eq!(right_energy, 0.0);
    }

    #[test]
    fn gain_is_limited_to_twelve_decibels() {
        let mut limited = FourBandEq::new(48_000.0);
        let mut explicit = FourBandEq::new(48_000.0);
        for index in 0..512 {
            let input = if index == 0 { 1.0 } else { 0.0 };
            let a = limited.process(input, input, [30.0; 4]);
            let b = explicit.process(input, input, [12.0; 4]);
            assert!((a.0 - b.0).abs() < 1.0e-6);
            assert!((a.1 - b.1).abs() < 1.0e-6);
        }
    }
}
