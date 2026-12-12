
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

    // Oscillator waveforms
    // OSC 1 keeps its original parameter ID for compatibility.
    #[id = "waveform"]
    pub osc1_waveform: EnumParam<Waveform>,

    #[id = "osc2_waveform"]
    pub osc2_waveform: EnumParam<Waveform>,

    #[id = "osc3_waveform"]
    pub osc3_waveform: EnumParam<Waveform>,

    #[id = "osc4_waveform"]
    pub osc4_waveform: EnumParam<Waveform>,

    // Oscillator levels
    #[id = "osc1_level"]
    pub osc1_level: FloatParam,

    #[id = "osc2_level"]
    pub osc2_level: FloatParam,

    #[id = "osc3_level"]
    pub osc3_level: FloatParam,

    #[id = "osc4_level"]
    pub osc4_level: FloatParam,

    // OSC 1 controls
    #[id = "osc1_pan"]
    pub osc1_pan: FloatParam,

    #[id = "osc1_detune"]
    pub osc1_detune: FloatParam,

    #[id = "osc1_phase"]
    pub osc1_phase: FloatParam,

    // OSC 2 controls
    #[id = "osc2_pan"]
    pub osc2_pan: FloatParam,

    #[id = "osc2_detune"]
    pub osc2_detune: FloatParam,

    #[id = "osc2_phase"]
    pub osc2_phase: FloatParam,

    // OSC 3 controls
    #[id = "osc3_pan"]
    pub osc3_pan: FloatParam,

    #[id = "osc3_detune"]
    pub osc3_detune: FloatParam,

    #[id = "osc3_phase"]
    pub osc3_phase: FloatParam,

    // OSC 4 controls
    #[id = "osc4_pan"]
    pub osc4_pan: FloatParam,

    #[id = "osc4_detune"]
    pub osc4_detune: FloatParam,

    #[id = "osc4_phase"]
    pub osc4_phase: FloatParam,
}

impl Default for HybridSynthParams {
    fn default() -> Self {
        Self {
            editor_state: EguiState::from_size(900, 650),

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

            // Waveforms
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

            // Levels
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

            // Pan: -100% left to +100% right
            osc1_pan: FloatParam::new(
                "OSC 1 Pan",
                0.0,
                FloatRange::Linear { min: -100.0, max: 100.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" %"),

            osc2_pan: FloatParam::new(
                "OSC 2 Pan",
                0.0,
                FloatRange::Linear { min: -100.0, max: 100.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" %"),

            osc3_pan: FloatParam::new(
                "OSC 3 Pan",
                0.0,
                FloatRange::Linear { min: -100.0, max: 100.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" %"),

            osc4_pan: FloatParam::new(
                "OSC 4 Pan",
                0.0,
                FloatRange::Linear { min: -100.0, max: 100.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" %"),

            // Detune: -100 to +100 cents
            osc1_detune: FloatParam::new(
                "OSC 1 Detune",
                0.0,
                FloatRange::Linear { min: -100.0, max: 100.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" cents"),

            osc2_detune: FloatParam::new(
                "OSC 2 Detune",
                0.0,
                FloatRange::Linear { min: -100.0, max: 100.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" cents"),

            osc3_detune: FloatParam::new(
                "OSC 3 Detune",
                0.0,
                FloatRange::Linear { min: -100.0, max: 100.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" cents"),

            osc4_detune: FloatParam::new(
                "OSC 4 Detune",
                0.0,
                FloatRange::Linear { min: -100.0, max: 100.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" cents"),

            // Phase: 0 to 360 degrees
            osc1_phase: FloatParam::new(
                "OSC 1 Phase",
                0.0,
                FloatRange::Linear { min: 0.0, max: 360.0 },
            )
            .with_unit("°"),

            osc2_phase: FloatParam::new(
                "OSC 2 Phase",
                0.0,
                FloatRange::Linear { min: 0.0, max: 360.0 },
            )
            .with_unit("°"),

            osc3_phase: FloatParam::new(
                "OSC 3 Phase",
                0.0,
                FloatRange::Linear { min: 0.0, max: 360.0 },
            )
            .with_unit("°"),

            osc4_phase: FloatParam::new(
                "OSC 4 Phase",
                0.0,
                FloatRange::Linear { min: 0.0, max: 360.0 },
            )
            .with_unit("°"),
        }
    }
}
