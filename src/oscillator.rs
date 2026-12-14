
use nih_plug::prelude::Enum;

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waveform {
    #[id = "sine"]
    Sine,
    #[id = "triangle"]
    Triangle,
    #[id = "square"]
    Square,
    #[id = "saw"]
    Saw,
}

impl Waveform {
    pub fn label(self) -> &'static str {
        match self {
            Self::Sine => "Sine",
            Self::Triangle => "Triangle",
            Self::Square => "Square",
            Self::Saw => "Saw",
        }
    }

    pub fn sample(self, phase: f32, phase_increment: f32) -> f32 {
        let level_compensation = match self {
            Self::Square | Self::Saw => 0.5,
            Self::Sine | Self::Triangle => 1.0,
        };

        let raw_sample = match self {
            Self::Sine => (phase * std::f32::consts::TAU).sin(),

            Self::Triangle => {
                1.0 - 4.0 * (phase - 0.5).abs()
            }

            Self::Square => {
                let mut value = if phase < 0.5 { 1.0 } else { -1.0 };

                value += poly_blep(phase, phase_increment);
                value -= poly_blep(
                    (phase + 0.5) % 1.0,
                    phase_increment,
                );

                value
            }

            Self::Saw => {
                2.0 * phase - 1.0
                    - poly_blep(phase, phase_increment)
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

