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

// Four deliberately different, periodic nonlinear curves share one phase.
// Every curve meets itself at the cycle boundary, avoiding modulation clicks.
pub(crate) fn signal(phase: f32, source: f32) -> f32 {
    let source = source.clamp(0.0, 1.0);
    let root = source.sqrt();
    let source_squared = source * source;
    let p = phase.rem_euclid(1.0);
    let theta = std::f32::consts::TAU * p;

    // 1. Harmonic phase distortion:
    // Source changes nested phase warping and the weight of upper harmonics.
    let harmonic_warp = (source_squared * 2.7 + root * 0.9)
        * ((2.0 * theta + source * std::f32::consts::TAU).sin()
            + 0.35 * (5.0 * theta - root * std::f32::consts::PI).sin());
    let harmonic_stack = (theta + harmonic_warp).sin()
        + (0.15 + 0.65 * source) * (3.0 * theta + source * std::f32::consts::PI).sin()
        + 0.2 * source * (7.0 * theta - root * std::f32::consts::TAU).sin();
    let curve_one = harmonic_stack / (1.0 + 0.65 * source + 0.2 * source);

    // 2. Asymmetric wave folding:
    // Source controls drive, asymmetry, and a separate injected harmonic.
    let fundamental = theta.sin();
    let asymmetry = (source * 2.0 - 1.0) * 0.45;
    let injected = root * 0.35 * (3.0 * theta + source * std::f32::consts::PI).sin();
    let fold_input = fundamental
        + asymmetry * (fundamental * fundamental - 0.5)
        + injected;
    let fold_drive = 1.0 + source * 15.0;
    let curve_two = (fold_input * fold_drive).sin();

    // 3. Signed power shaping:
    // A nonlinear exponent is driven by Source squared; sqrt(Source) adds
    // a second, differently moving harmonic component.
    let power_input = (theta + (source - 1.0) * 0.3).sin();
    let exponent = 0.15 + 4.85 * source_squared;
    let signed_power = power_input.signum() * power_input.abs().powf(exponent);
    let power_harmonic = 0.22 * root
        * (2.0 * theta + (source - 1.0) * std::f32::consts::PI).sin();
    let curve_three = (signed_power + power_harmonic) / (1.0 + 0.22 * root);

    // 4. Multi-stage phase warping:
    // The warp is made from whole-cycle sinusoids, so it remains periodic.
    let warped_phase = p
        + (0.04 + 0.30 * source) * theta.sin()
        + (source - 1.0) * 0.12 * (2.0 * theta).sin()
        + root * 0.06 * (5.0 * theta + source * std::f32::consts::PI).sin();
    let curve_four = (std::f32::consts::TAU * warped_phase).sin();

    ((curve_one + curve_two + curve_three + curve_four) * 0.25)
        .clamp(-1.0, 1.0)
}
