use nih_plug::prelude::Enum;

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModDestination {
    #[id = "amplitude"]
    Amplitude,
    #[id = "frequency"]
    Frequency,
    #[id = "phase"]
    Phase,
    #[id = "wave_shape"]
    WaveShape,
}

impl ModDestination {
    pub fn label(self) -> &'static str {
        match self {
            Self::Amplitude => "AMP",
            Self::Frequency => "FREQ",
            Self::Phase => "PHASE",
            Self::WaveShape => "SHAPE",
        }
    }
}

// Four different curves share one independent modulation phase.
// Source changes the character of each curve before they are combined.
pub(crate) fn signal(phase: f32, source: f32) -> f32 {
    let source = source.clamp(0.0, 1.0);
    let p = phase.rem_euclid(1.0);

    let curve_one = (std::f32::consts::TAU * (p + source * 0.25)).sin();

    let triangle_phase = (p + source * 0.5).rem_euclid(1.0);
    let curve_two = 1.0 - 4.0 * (triangle_phase - 0.5).abs();

    let bipolar = 2.0 * p - 1.0;
    let exponent = 1.0 + source * 4.0;
    let curve_three = bipolar.signum() * bipolar.abs().powf(exponent);

    let curve_four = (
        std::f32::consts::TAU * p * (1.0 + source * 3.0)
    ).sin();

    ((curve_one + curve_two + curve_three + curve_four) * 0.25)
        .clamp(-1.0, 1.0)
}
