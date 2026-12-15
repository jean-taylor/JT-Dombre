use nih_plug::prelude::Enum;

/// Available responses for Dombré's per-oscillator state-variable filters.
pub const FILTER_MODE_COUNT: usize = 4;

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterMode {
    #[id = "low_pass"]
    LowPass,
    #[id = "high_pass"]
    HighPass,
    #[id = "band_pass"]
    BandPass,
    #[id = "notch"]
    Notch,
}

impl FilterMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::LowPass => "LP",
            Self::HighPass => "HP",
            Self::BandPass => "BP",
            Self::Notch => "Notch",
        }
    }
}

/// Coefficients are calculated once per output sample and shared by every
/// active voice. Filter memory remains independent inside each voice.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SvfCoefficients {
    a1: f32,
    a2: f32,
    a3: f32,
    k: f32,
}

impl SvfCoefficients {
    pub(crate) fn new(sample_rate: f32, cutoff_hz: f32, resonance_q: f32) -> Self {
        let sample_rate = sample_rate.max(1.0);
        let cutoff = cutoff_hz.clamp(5.0, sample_rate * 0.45);
        let q = resonance_q.clamp(0.5, 12.0);
        let g = (std::f32::consts::PI * cutoff / sample_rate).tan();
        let k = 1.0 / q;
        let denominator = 1.0 + g * (g + k);
        let a1 = 1.0 / denominator;
        let a2 = g * a1;
        let a3 = g * a2;

        Self { a1, a2, a3, k }
    }
}

/// One mono filter's integrator memory. Each note owns four of these states.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SvfState {
    ic1eq: f32,
    ic2eq: f32,
}

impl Default for SvfState {
    fn default() -> Self {
        Self { ic1eq: 0.0, ic2eq: 0.0 }
    }
}

impl SvfState {
    pub(crate) fn reset(&mut self) {
        self.ic1eq = 0.0;
        self.ic2eq = 0.0;
    }

    pub(crate) fn process(
        &mut self,
        input: f32,
        coefficients: SvfCoefficients,
        mode: FilterMode,
    ) -> f32 {
        // Topology-preserving state-variable filter (TPT SVF).
        let v3 = input - self.ic2eq;
        let v1 = coefficients.a1 * self.ic1eq + coefficients.a2 * v3;
        let v2 = self.ic2eq + coefficients.a2 * self.ic1eq + coefficients.a3 * v3;

        self.ic1eq = 2.0 * v1 - self.ic1eq;
        self.ic2eq = 2.0 * v2 - self.ic2eq;

        let low_pass = v2;
        let band_pass = v1;
        let high_pass = input - coefficients.k * v1 - v2;

        match mode {
            FilterMode::LowPass => low_pass,
            FilterMode::HighPass => high_pass,
            FilterMode::BandPass => band_pass,
            FilterMode::Notch => high_pass + low_pass,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_filter_modes_remain_finite_and_bounded_for_normal_input() {
        let coefficients = SvfCoefficients::new(48_000.0, 2_000.0, 0.707);
        for mode in [
            FilterMode::LowPass,
            FilterMode::HighPass,
            FilterMode::BandPass,
            FilterMode::Notch,
        ] {
            let mut state = SvfState::default();
            for index in 0..48_000 {
                let input = (index as f32 * 440.0 * std::f32::consts::TAU / 48_000.0).sin();
                let output = state.process(input, coefficients, mode);
                assert!(output.is_finite(), "non-finite output in {:?}", mode);
                assert!(output.abs() < 20.0, "unstable output in {:?}", mode);
            }
        }
    }

    #[test]
    fn coefficients_clamp_cutoff_and_resonance_to_safe_ranges() {
        let low = SvfCoefficients::new(48_000.0, -100.0, 0.0);
        let high = SvfCoefficients::new(48_000.0, 100_000.0, 100.0);
        let mut low_state = SvfState::default();
        let mut high_state = SvfState::default();
        assert!(low_state.process(1.0, low, FilterMode::LowPass).is_finite());
        assert!(high_state.process(1.0, high, FilterMode::LowPass).is_finite());
    }
}
