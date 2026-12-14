//! Reusable four-band stereo EQ DSP.
//!
//! Fixed topology: 100 Hz low shelf, 500 Hz bell, 2 kHz bell,
//! and 8 kHz high shelf. Band gains are supplied in dB (-12..+12).
//! Filter state is independent for left and right channels.

const FREQUENCIES_HZ: [f32; 4] = [100.0, 500.0, 2_000.0, 8_000.0];
const BELL_Q: f32 = 0.707_106_77;
const SHELF_SLOPE: f32 = 1.0;

#[derive(Clone, Copy, Default)]
struct Coefficients {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
}

#[derive(Clone, Copy, Default)]
struct ChannelState {
    z1: f32,
    z2: f32,
}

impl ChannelState {
    #[inline]
    fn process(&mut self, input: f32, c: Coefficients) -> f32 {
        // Direct Form II Transposed. The two channel states are never shared.
        let output = c.b0 * input + self.z1;
        self.z1 = c.b1 * input - c.a1 * output + self.z2;
        self.z2 = c.b2 * input - c.a2 * output;
        output
    }

    fn reset(&mut self) {
        *self = Self::default();
    }
}

#[derive(Default)]
struct StereoBand {
    left: ChannelState,
    right: ChannelState,
}

impl StereoBand {
    #[inline]
    fn process(
        &mut self,
        left: f32,
        right: f32,
        coefficients: Coefficients,
    ) -> (f32, f32) {
        (
            self.left.process(left, coefficients),
            self.right.process(right, coefficients),
        )
    }

    fn reset(&mut self) {
        self.left.reset();
        self.right.reset();
    }
}

/// One independent stereo instance of Dombré's fixed four-band EQ.
pub(crate) struct FourBandEq {
    sample_rate: f32,
    bands: [StereoBand; 4],
}

impl Default for FourBandEq {
    fn default() -> Self {
        Self::new(44_100.0)
    }
}

impl FourBandEq {
    pub(crate) fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate: sample_rate.max(1.0),
            bands: std::array::from_fn(|_| StereoBand::default()),
        }
    }

    pub(crate) fn prepare(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate.max(1.0);
        self.reset();
    }

    pub(crate) fn reset(&mut self) {
        for band in &mut self.bands {
            band.reset();
        }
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
            let gain = gains_db[index].clamp(-12.0, 12.0);
            let coefficients = match index {
                0 => low_shelf(self.sample_rate, FREQUENCIES_HZ[index], gain, SHELF_SLOPE),
                1 | 2 => peaking(self.sample_rate, FREQUENCIES_HZ[index], gain, BELL_Q),
                _ => high_shelf(self.sample_rate, FREQUENCIES_HZ[index], gain, SHELF_SLOPE),
            };

            (left, right) = self.bands[index].process(left, right, coefficients);
        }

        (left, right)
    }
}

#[inline]
fn normalized(
    b0: f32,
    b1: f32,
    b2: f32,
    a0: f32,
    a1: f32,
    a2: f32,
) -> Coefficients {
    let inverse_a0 = 1.0 / a0;
    Coefficients {
        b0: b0 * inverse_a0,
        b1: b1 * inverse_a0,
        b2: b2 * inverse_a0,
        a1: a1 * inverse_a0,
        a2: a2 * inverse_a0,
    }
}

#[inline]
fn safe_frequency(sample_rate: f32, frequency: f32) -> f32 {
    frequency.clamp(1.0, sample_rate.max(2.0) * 0.45)
}

fn peaking(sample_rate: f32, frequency: f32, gain_db: f32, q: f32) -> Coefficients {
    if gain_db.abs() < 0.0001 {
        return identity();
    }

    let frequency = safe_frequency(sample_rate, frequency);
    let omega = std::f32::consts::TAU * frequency / sample_rate;
    let (sin, cos) = omega.sin_cos();
    let alpha = sin / (2.0 * q.max(0.1));
    let a = 10.0_f32.powf(gain_db / 40.0);

    normalized(
        1.0 + alpha * a,
        -2.0 * cos,
        1.0 - alpha * a,
        1.0 + alpha / a,
        -2.0 * cos,
        1.0 - alpha / a,
    )
}

fn low_shelf(sample_rate: f32, frequency: f32, gain_db: f32, slope: f32) -> Coefficients {
    if gain_db.abs() < 0.0001 {
        return identity();
    }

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
    if gain_db.abs() < 0.0001 {
        return identity();
    }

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

#[inline]
fn identity() -> Coefficients {
    Coefficients {
        b0: 1.0,
        b1: 0.0,
        b2: 0.0,
        a1: 0.0,
        a2: 0.0,
    }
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
        let (left, right) = eq.process(1.0, 0.0, [12.0, 0.0, 0.0, 0.0]);
        assert!(left.abs() > 0.0);
        assert_eq!(right, 0.0);
    }

    #[test]
    fn gain_is_limited_to_twelve_decibels() {
        let mut limited = FourBandEq::new(48_000.0);
        let mut explicit = FourBandEq::new(48_000.0);
        for index in 0..128 {
            let input = if index == 0 { 1.0 } else { 0.0 };
            let a = limited.process(input, input, [30.0; 4]);
            let b = explicit.process(input, input, [12.0; 4]);
            assert!((a.0 - b.0).abs() < 1.0e-6);
            assert!((a.1 - b.1).abs() < 1.0e-6);
        }
    }
}
