
use nih_plug::prelude::*;
use nih_plug_egui::EguiState;
use std::sync::Arc;

use crate::oscillator::Waveform;
use crate::{DEFAULT_ATTACK_MS, DEFAULT_RELEASE_MS};

#[derive(Params)]
pub struct HybridSynthParams {
    #[persist = "editor-state"]
    pub editor_state: Arc<EguiState>,

    #[id = "gain"]
    pub gain: FloatParam,

    #[id = "attack"]
    pub attack: FloatParam,

    #[id = "release"]
    pub release: FloatParam,

    // Keep the original OSC 1 parameter ID for compatibility.
    #[id = "waveform"]
    pub osc1_waveform: EnumParam<Waveform>,

    #[id = "osc2_waveform"]
    pub osc2_waveform: EnumParam<Waveform>,

    #[id = "osc3_waveform"]
    pub osc3_waveform: EnumParam<Waveform>,

    #[id = "osc4_waveform"]
    pub osc4_waveform: EnumParam<Waveform>,

    #[id = "osc1_level"]
    pub osc1_level: FloatParam,

    #[id = "osc2_level"]
    pub osc2_level: FloatParam,

    #[id = "osc3_level"]
    pub osc3_level: FloatParam,

    #[id = "osc4_level"]
    pub osc4_level: FloatParam,
}

impl Default for HybridSynthParams {
    fn default() -> Self {
        Self {
            editor_state: EguiState::from_size(520, 760),

            gain: FloatParam::new(
                "Output",
                -12.0,
                FloatRange::Linear {
                    min: -36.0,
                    max: 6.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" dB"),

            attack: FloatParam::new(
                "Attack",
                DEFAULT_ATTACK_MS,
                FloatRange::Skewed {
                    min: 1.0,
                    max: 1000.0,
                    factor: FloatRange::skew_factor(-2.0),
                },
            )
            .with_unit(" ms"),

            release: FloatParam::new(
                "Release",
                DEFAULT_RELEASE_MS,
                FloatRange::Skewed {
                    min: 5.0,
                    max: 3000.0,
                    factor: FloatRange::skew_factor(-2.0),
                },
            )
            .with_unit(" ms"),

            osc1_waveform: EnumParam::new(
                "OSC 1 Waveform",
                Waveform::Saw,
            ),

            osc2_waveform: EnumParam::new(
                "OSC 2 Waveform",
                Waveform::Saw,
            ),

            osc3_waveform: EnumParam::new(
                "OSC 3 Waveform",
                Waveform::Saw,
            ),

            osc4_waveform: EnumParam::new(
                "OSC 4 Waveform",
                Waveform::Saw,
            ),

            osc1_level: FloatParam::new(
                "OSC 1 Level",
                1.0,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0)),

            osc2_level: FloatParam::new(
                "OSC 2 Level",
                0.0,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0)),

            osc3_level: FloatParam::new(
                "OSC 3 Level",
                0.0,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0)),

            osc4_level: FloatParam::new(
                "OSC 4 Level",
                0.0,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0)),
        }
    }
}

