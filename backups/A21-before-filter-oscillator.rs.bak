use nih_plug::prelude::Enum;

pub const WAVEFORM_COUNT: usize = 12;

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waveform {
    // Keep these first four variants in their original order for preset compatibility.
    #[id = "sine"]
    Sine,
    #[id = "triangle"]
    Triangle,
    #[id = "square"]
    Square,
    #[id = "saw"]
    Saw,
    #[id = "pulse"]
    Pulse,
    #[id = "reverse_saw"]
    ReverseSaw,
    #[id = "half_sine"]
    HalfSine,
    #[id = "rectified_sine"]
    RectifiedSine,
    #[id = "folded_sine"]
    FoldedSine,
    #[id = "double_sine"]
    DoubleSine,
    #[id = "trapezoid"]
    Trapezoid,
    #[id = "organ"]
    Organ,
}

impl Waveform {
    pub fn label(self) -> &'static str {
        match self {
            Self::Sine => "Sine",
            Self::Triangle => "Triangle",
            Self::Square => "Square",
            Self::Saw => "Saw",
            Self::Pulse => "Pulse",
            Self::ReverseSaw => "Reverse Saw",
            Self::HalfSine => "Half Sine",
            Self::RectifiedSine => "Rectified Sine",
            Self::FoldedSine => "Folded Sine",
            Self::DoubleSine => "Double Sine",
            Self::Trapezoid => "Trapezoid",
            Self::Organ => "Organ",
        }
    }

    pub fn sample(self, phase: f32, phase_increment: f32, pulse_width: f32) -> f32 {
        let phase = phase.rem_euclid(1.0);
        let level_compensation = match self {
            Self::Square | Self::Saw | Self::Pulse | Self::ReverseSaw => 0.5,
            _ => 1.0,
        };

        let raw_sample = match self {
            Self::Sine => (phase * std::f32::consts::TAU).sin(),
            Self::Triangle => 1.0 - 4.0 * (phase - 0.5).abs(),
            Self::Square => {
                let mut value = if phase < 0.5 { 1.0 } else { -1.0 };
                value += poly_blep(phase, phase_increment);
                value -= poly_blep((phase + 0.5).rem_euclid(1.0), phase_increment);
                value
            }
            Self::Saw => 2.0 * phase - 1.0 - poly_blep(phase, phase_increment),
            Self::Pulse => {
                let width = pulse_width.clamp(0.05, 0.95);
                let mut value = if phase < width { 1.0 } else { -1.0 };
                value += poly_blep(phase, phase_increment);
                value -= poly_blep((phase - width).rem_euclid(1.0), phase_increment);
                value
            }
            Self::ReverseSaw => 1.0 - 2.0 * phase + poly_blep(phase, phase_increment),
            Self::HalfSine => {
                if phase < 0.5 {
                    (phase * std::f32::consts::TAU).sin()
                } else {
                    0.0
                }
            }
            Self::RectifiedSine => (phase * std::f32::consts::TAU).sin().abs(),
            Self::FoldedSine => {
                let input = (phase * std::f32::consts::TAU).sin() * 2.5;
                let folded = (input + 1.0).rem_euclid(4.0);
                if folded < 2.0 { folded - 1.0 } else { 3.0 - folded }
            }
            Self::DoubleSine => {
                let angle = phase * std::f32::consts::TAU;
                (angle.sin() + 0.5 * (2.0 * angle).sin()) / 1.5
            }
            Self::Trapezoid => {
                if phase < 0.2 {
                    -1.0 + phase * 10.0
                } else if phase < 0.3 {
                    1.0
                } else if phase < 0.7 {
                    1.0 - (phase - 0.3) * 5.0
                } else if phase < 0.8 {
                    -1.0
                } else {
                    -1.0 + (phase - 0.8) * 10.0
                }
            }
            Self::Organ => {
                // Additive partials are omitted above Nyquist.
                let angle = phase * std::f32::consts::TAU;
                let max_harmonic = (0.5 / phase_increment.max(1.0e-9)).floor() as usize;
                let mut sum = 0.0;
                let mut weight = 0.0;
                for (harmonic, amplitude) in [(1usize, 1.0f32), (2, 0.5), (3, 0.3333), (4, 0.25), (5, 0.2)] {
                    if harmonic <= max_harmonic {
                        sum += (angle * harmonic as f32).sin() * amplitude;
                        weight += amplitude;
                    }
                }
                if weight > 0.0 { sum / weight } else { 0.0 }
            }
        };

        raw_sample * level_compensation
    }
}

pub fn poly_blep(phase: f32, phase_increment: f32) -> f32 {
    if phase_increment <= 0.0 {
        return 0.0;
    }
    if phase < phase_increment {
        let t = phase / phase_increment;
        t + t - t * t - 1.0
    } else if phase > 1.0 - phase_increment {
        let t = (phase - 1.0) / phase_increment;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pulse_width_changes_duty_cycle_and_stays_bounded() {
        let narrow = Waveform::Pulse.sample(0.2, 0.001, 0.1);
        let wide = Waveform::Pulse.sample(0.2, 0.001, 0.9);
        assert!(narrow > wide);
        for index in 0..1000 {
            let phase = index as f32 / 1000.0;
            let sample = Waveform::Pulse.sample(phase, 0.001, 0.37);
            assert!(sample.is_finite());
            assert!(sample.abs() <= 0.51);
        }
    }

    #[test]
    fn all_waveforms_return_finite_samples() {
        for index in 0..WAVEFORM_COUNT {
            let waveform = Waveform::from_index(index);
            for phase_index in 0..1000 {
                let phase = phase_index as f32 / 1000.0;
                let sample = waveform.sample(phase, 0.001, 0.5);
                assert!(sample.is_finite(), "non-finite sample for {}", waveform.label());
            }
        }
    }
}
