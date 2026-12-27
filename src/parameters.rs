
use nih_plug::prelude::*;
use nih_plug_egui::EguiState;
use std::sync::Arc;

use crate::filter::FilterMode;
use crate::oscillator::Waveform;
use crate::modulator::ModDestination;

/// Maximum number of MIDI note instances allowed to sound simultaneously.
#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaxPolyphony {
    #[id = "poly_1"]
    One,
    #[id = "poly_2"]
    Two,
    #[id = "poly_3"]
    Three,
    #[id = "poly_4"]
    Four,
    #[id = "poly_5"]
    Five,
    #[id = "poly_6"]
    Six,
    #[id = "poly_7"]
    Seven,
    #[id = "poly_8"]
    Eight,
    #[id = "poly_9"]
    Nine,
    #[id = "poly_10"]
    Ten,
    #[id = "poly_11"]
    Eleven,
    #[id = "poly_12"]
    Twelve,
    #[id = "poly_13"]
    Thirteen,
    #[id = "poly_14"]
    Fourteen,
    #[id = "poly_15"]
    Fifteen,
    #[id = "poly_16"]
    Sixteen,
}

impl MaxPolyphony {
    pub fn value(self) -> usize {
        match self {
            Self::One => 1,
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
            Self::Five => 5,
            Self::Six => 6,
            Self::Seven => 7,
            Self::Eight => 8,
            Self::Nine => 9,
            Self::Ten => 10,
            Self::Eleven => 11,
            Self::Twelve => 12,
            Self::Thirteen => 13,
            Self::Fourteen => 14,
            Self::Fifteen => 15,
            Self::Sixteen => 16,
        }
    }
}

#[derive(Params)]
pub struct HybridSynthParams {
    #[persist = "editor-state"]
    pub editor_state: Arc<EguiState>,


    // Independent four-band EQs. Gain controls are exposed to the host now;
    // the dedicated in-plugin sliders will be added in a later UI milestone.
    #[id = "osc1_eq_enabled"]
    pub osc1_eq_enabled: BoolParam,
    #[id = "osc1_eq_low"]
    pub osc1_eq_low: FloatParam,
    #[id = "osc1_eq_low_mid"]
    pub osc1_eq_low_mid: FloatParam,
    #[id = "osc1_eq_high_mid"]
    pub osc1_eq_high_mid: FloatParam,
    #[id = "osc1_eq_high"]
    pub osc1_eq_high: FloatParam,
    #[id = "osc2_eq_enabled"]
    pub osc2_eq_enabled: BoolParam,
    #[id = "osc2_eq_low"]
    pub osc2_eq_low: FloatParam,
    #[id = "osc2_eq_low_mid"]
    pub osc2_eq_low_mid: FloatParam,
    #[id = "osc2_eq_high_mid"]
    pub osc2_eq_high_mid: FloatParam,
    #[id = "osc2_eq_high"]
    pub osc2_eq_high: FloatParam,
    #[id = "osc3_eq_enabled"]
    pub osc3_eq_enabled: BoolParam,
    #[id = "osc3_eq_low"]
    pub osc3_eq_low: FloatParam,
    #[id = "osc3_eq_low_mid"]
    pub osc3_eq_low_mid: FloatParam,
    #[id = "osc3_eq_high_mid"]
    pub osc3_eq_high_mid: FloatParam,
    #[id = "osc3_eq_high"]
    pub osc3_eq_high: FloatParam,
    #[id = "osc4_eq_enabled"]
    pub osc4_eq_enabled: BoolParam,
    #[id = "osc4_eq_low"]
    pub osc4_eq_low: FloatParam,
    #[id = "osc4_eq_low_mid"]
    pub osc4_eq_low_mid: FloatParam,
    #[id = "osc4_eq_high_mid"]
    pub osc4_eq_high_mid: FloatParam,
    #[id = "osc4_eq_high"]
    pub osc4_eq_high: FloatParam,
    #[id = "sampler_eq_enabled"]
    pub sampler_eq_enabled: BoolParam,
    #[id = "sampler_eq_low"]
    pub sampler_eq_low: FloatParam,
    #[id = "sampler_eq_low_mid"]
    pub sampler_eq_low_mid: FloatParam,
    #[id = "sampler_eq_high_mid"]
    pub sampler_eq_high_mid: FloatParam,
    #[id = "sampler_eq_high"]
    pub sampler_eq_high: FloatParam,
    #[id = "pre_fx_eq_enabled"]
    pub pre_fx_eq_enabled: BoolParam,
    #[id = "pre_fx_eq_low"]
    pub pre_fx_eq_low: FloatParam,
    #[id = "pre_fx_eq_low_mid"]
    pub pre_fx_eq_low_mid: FloatParam,
    #[id = "pre_fx_eq_high_mid"]
    pub pre_fx_eq_high_mid: FloatParam,
    #[id = "pre_fx_eq_high"]
    pub pre_fx_eq_high: FloatParam,
    #[id = "delay_wet_eq_enabled"]
    pub delay_wet_eq_enabled: BoolParam,
    #[id = "delay_wet_eq_low"]
    pub delay_wet_eq_low: FloatParam,
    #[id = "delay_wet_eq_low_mid"]
    pub delay_wet_eq_low_mid: FloatParam,
    #[id = "delay_wet_eq_high_mid"]
    pub delay_wet_eq_high_mid: FloatParam,
    #[id = "delay_wet_eq_high"]
    pub delay_wet_eq_high: FloatParam,
    #[id = "reverb_wet_eq_enabled"]
    pub reverb_wet_eq_enabled: BoolParam,
    #[id = "reverb_wet_eq_low"]
    pub reverb_wet_eq_low: FloatParam,
    #[id = "reverb_wet_eq_low_mid"]
    pub reverb_wet_eq_low_mid: FloatParam,
    #[id = "reverb_wet_eq_high_mid"]
    pub reverb_wet_eq_high_mid: FloatParam,
    #[id = "reverb_wet_eq_high"]
    pub reverb_wet_eq_high: FloatParam,
    #[id = "master_out_eq_enabled"]
    pub master_out_eq_enabled: BoolParam,
    #[id = "master_out_eq_low"]
    pub master_out_eq_low: FloatParam,
    #[id = "master_out_eq_low_mid"]
    pub master_out_eq_low_mid: FloatParam,
    #[id = "master_out_eq_high_mid"]
    pub master_out_eq_high_mid: FloatParam,
    #[id = "master_out_eq_high"]
    pub master_out_eq_high: FloatParam,

    // Global velocity modulation amounts. Bipolar: negative reverses the response.
    #[id = "velocity_filter"]
    pub velocity_filter: FloatParam,
    #[id = "velocity_amp_attack"]
    pub velocity_amp_attack: FloatParam,
    #[id = "velocity_filter_attack"]
    pub velocity_filter_attack: FloatParam,
    #[id = "velocity_filter_decay"]
    pub velocity_filter_decay: FloatParam,

    // Global controls
    #[id = "max_polyphony"]
    pub max_polyphony: EnumParam<MaxPolyphony>,
    #[id = "legato"]
    pub legato: BoolParam,
    #[id = "portamento_enabled"]
    pub portamento_enabled: BoolParam,
    #[id = "portamento_time"]
    pub portamento_time: FloatParam,
    #[id = "gain"]
    pub gain: FloatParam,

    // WAV sampler controls
    #[id = "sampler_level"]
    pub sampler_level: FloatParam,

    #[id = "sampler_phase_invert"]
    pub sampler_phase_invert: BoolParam,

    #[id = "sampler_start_offset"]
    pub sampler_start_offset: FloatParam,

    #[id = "sampler_reverse"]
    pub sampler_reverse: BoolParam,

    #[id = "sampler_transpose"]
    pub sampler_transpose: FloatParam,

    #[id = "sampler_octave"]
    pub sampler_octave: FloatParam,

    // Shared normalized loop points for every sample in the loaded instrument.
    #[id = "sampler_loop_enabled"]
    pub sampler_loop_enabled: BoolParam,
    #[id = "sampler_loop_start"]
    pub sampler_loop_start: FloatParam,
    #[id = "sampler_loop_end"]
    pub sampler_loop_end: FloatParam,
    #[id = "sampler_loop_ping_pong"]
    pub sampler_loop_ping_pong: BoolParam,

    // Sampler's independent state-variable filter and filter envelope.
    #[id = "sampler_filter_enabled"]
    pub sampler_filter_enabled: BoolParam,
    #[id = "sampler_filter_mode"]
    pub sampler_filter_mode: EnumParam<FilterMode>,
    #[id = "sampler_filter_cutoff"]
    pub sampler_filter_cutoff: FloatParam,
    #[id = "sampler_filter_resonance"]
    pub sampler_filter_resonance: FloatParam,
    #[id = "sampler_filter_mix"]
    pub sampler_filter_mix: FloatParam,
    #[id = "sampler_filter_env_enabled"]
    pub sampler_filter_env_enabled: BoolParam,
    #[id = "sampler_filter_env_target_cutoff"]
    pub sampler_filter_env_target_cutoff: BoolParam,
    #[id = "sampler_filter_env_attack"]
    pub sampler_filter_env_attack: FloatParam,
    #[id = "sampler_filter_env_decay"]
    pub sampler_filter_env_decay: FloatParam,
    #[id = "sampler_filter_env_sustain"]
    pub sampler_filter_env_sustain: FloatParam,
    #[id = "sampler_filter_env_release"]
    pub sampler_filter_env_release: FloatParam,

    // Independent oscillator enable switches.
    #[id = "osc1_enabled"]
    pub osc1_enabled: BoolParam,
    #[id = "osc2_enabled"]
    pub osc2_enabled: BoolParam,
    #[id = "osc3_enabled"]
    pub osc3_enabled: BoolParam,
    #[id = "osc4_enabled"]
    pub osc4_enabled: BoolParam,

    // Independent per-oscillator filter controls.
    #[id = "osc1_filter_enabled"]
    pub osc1_filter_enabled: BoolParam,
    #[id = "osc1_filter_mode"]
    pub osc1_filter_mode: EnumParam<FilterMode>,
    #[id = "osc1_filter_cutoff"]
    pub osc1_filter_cutoff: FloatParam,
    #[id = "osc1_filter_resonance"]
    pub osc1_filter_resonance: FloatParam,
    #[id = "osc1_filter_mix"]
    pub osc1_filter_mix: FloatParam,
    #[id = "osc2_filter_enabled"]
    pub osc2_filter_enabled: BoolParam,
    #[id = "osc2_filter_mode"]
    pub osc2_filter_mode: EnumParam<FilterMode>,
    #[id = "osc2_filter_cutoff"]
    pub osc2_filter_cutoff: FloatParam,
    #[id = "osc2_filter_resonance"]
    pub osc2_filter_resonance: FloatParam,
    #[id = "osc2_filter_mix"]
    pub osc2_filter_mix: FloatParam,
    #[id = "osc3_filter_enabled"]
    pub osc3_filter_enabled: BoolParam,
    #[id = "osc3_filter_mode"]
    pub osc3_filter_mode: EnumParam<FilterMode>,
    #[id = "osc3_filter_cutoff"]
    pub osc3_filter_cutoff: FloatParam,
    #[id = "osc3_filter_resonance"]
    pub osc3_filter_resonance: FloatParam,
    #[id = "osc3_filter_mix"]
    pub osc3_filter_mix: FloatParam,
    #[id = "osc4_filter_enabled"]
    pub osc4_filter_enabled: BoolParam,
    #[id = "osc4_filter_mode"]
    pub osc4_filter_mode: EnumParam<FilterMode>,
    #[id = "osc4_filter_cutoff"]
    pub osc4_filter_cutoff: FloatParam,
    #[id = "osc4_filter_resonance"]
    pub osc4_filter_resonance: FloatParam,
    #[id = "osc4_filter_mix"]
    pub osc4_filter_mix: FloatParam,

    // Independent ADSR modulation for each oscillator filter.
    #[id = "osc1_filter_env_enabled"]
    pub osc1_filter_env_enabled: BoolParam,
    #[id = "osc1_filter_env_target_cutoff"]
    pub osc1_filter_env_target_cutoff: BoolParam,
    #[id = "osc1_filter_env_attack"]
    pub osc1_filter_env_attack: FloatParam,
    #[id = "osc1_filter_env_decay"]
    pub osc1_filter_env_decay: FloatParam,
    #[id = "osc1_filter_env_sustain"]
    pub osc1_filter_env_sustain: FloatParam,
    #[id = "osc1_filter_env_release"]
    pub osc1_filter_env_release: FloatParam,
    #[id = "osc2_filter_env_enabled"]
    pub osc2_filter_env_enabled: BoolParam,
    #[id = "osc2_filter_env_target_cutoff"]
    pub osc2_filter_env_target_cutoff: BoolParam,
    #[id = "osc2_filter_env_attack"]
    pub osc2_filter_env_attack: FloatParam,
    #[id = "osc2_filter_env_decay"]
    pub osc2_filter_env_decay: FloatParam,
    #[id = "osc2_filter_env_sustain"]
    pub osc2_filter_env_sustain: FloatParam,
    #[id = "osc2_filter_env_release"]
    pub osc2_filter_env_release: FloatParam,
    #[id = "osc3_filter_env_enabled"]
    pub osc3_filter_env_enabled: BoolParam,
    #[id = "osc3_filter_env_target_cutoff"]
    pub osc3_filter_env_target_cutoff: BoolParam,
    #[id = "osc3_filter_env_attack"]
    pub osc3_filter_env_attack: FloatParam,
    #[id = "osc3_filter_env_decay"]
    pub osc3_filter_env_decay: FloatParam,
    #[id = "osc3_filter_env_sustain"]
    pub osc3_filter_env_sustain: FloatParam,
    #[id = "osc3_filter_env_release"]
    pub osc3_filter_env_release: FloatParam,
    #[id = "osc4_filter_env_enabled"]
    pub osc4_filter_env_enabled: BoolParam,
    #[id = "osc4_filter_env_target_cutoff"]
    pub osc4_filter_env_target_cutoff: BoolParam,
    #[id = "osc4_filter_env_attack"]
    pub osc4_filter_env_attack: FloatParam,
    #[id = "osc4_filter_env_decay"]
    pub osc4_filter_env_decay: FloatParam,
    #[id = "osc4_filter_env_sustain"]
    pub osc4_filter_env_sustain: FloatParam,
    #[id = "osc4_filter_env_release"]
    pub osc4_filter_env_release: FloatParam,

    // Independent per-note amplitude ADSRs for each source and the global voice output.
    #[id = "osc1_amp_env_enabled"]
    pub osc1_amp_env_enabled: BoolParam,
    #[id = "osc1_amp_env_attack"]
    pub osc1_amp_env_attack: FloatParam,
    #[id = "osc1_amp_env_decay"]
    pub osc1_amp_env_decay: FloatParam,
    #[id = "osc1_amp_env_sustain"]
    pub osc1_amp_env_sustain: FloatParam,
    #[id = "osc1_amp_env_release"]
    pub osc1_amp_env_release: FloatParam,
    #[id = "osc2_amp_env_enabled"]
    pub osc2_amp_env_enabled: BoolParam,
    #[id = "osc2_amp_env_attack"]
    pub osc2_amp_env_attack: FloatParam,
    #[id = "osc2_amp_env_decay"]
    pub osc2_amp_env_decay: FloatParam,
    #[id = "osc2_amp_env_sustain"]
    pub osc2_amp_env_sustain: FloatParam,
    #[id = "osc2_amp_env_release"]
    pub osc2_amp_env_release: FloatParam,
    #[id = "osc3_amp_env_enabled"]
    pub osc3_amp_env_enabled: BoolParam,
    #[id = "osc3_amp_env_attack"]
    pub osc3_amp_env_attack: FloatParam,
    #[id = "osc3_amp_env_decay"]
    pub osc3_amp_env_decay: FloatParam,
    #[id = "osc3_amp_env_sustain"]
    pub osc3_amp_env_sustain: FloatParam,
    #[id = "osc3_amp_env_release"]
    pub osc3_amp_env_release: FloatParam,
    #[id = "osc4_amp_env_enabled"]
    pub osc4_amp_env_enabled: BoolParam,
    #[id = "osc4_amp_env_attack"]
    pub osc4_amp_env_attack: FloatParam,
    #[id = "osc4_amp_env_decay"]
    pub osc4_amp_env_decay: FloatParam,
    #[id = "osc4_amp_env_sustain"]
    pub osc4_amp_env_sustain: FloatParam,
    #[id = "osc4_amp_env_release"]
    pub osc4_amp_env_release: FloatParam,
    #[id = "sampler_amp_env_enabled"]
    pub sampler_amp_env_enabled: BoolParam,
    #[id = "sampler_amp_env_attack"]
    pub sampler_amp_env_attack: FloatParam,
    #[id = "sampler_amp_env_decay"]
    pub sampler_amp_env_decay: FloatParam,
    #[id = "sampler_amp_env_sustain"]
    pub sampler_amp_env_sustain: FloatParam,
    #[id = "sampler_amp_env_release"]
    pub sampler_amp_env_release: FloatParam,
    #[id = "global_amp_env_attack"]
    pub global_amp_env_attack: FloatParam,
    #[id = "global_amp_env_decay"]
    pub global_amp_env_decay: FloatParam,
    #[id = "global_amp_env_sustain"]
    pub global_amp_env_sustain: FloatParam,
    #[id = "global_amp_env_release"]
    pub global_amp_env_release: FloatParam,

    // Oscillator waveforms
    #[id = "waveform"]
    pub osc1_waveform: EnumParam<Waveform>,

    #[id = "osc2_waveform"]
    pub osc2_waveform: EnumParam<Waveform>,

    #[id = "osc3_waveform"]
    pub osc3_waveform: EnumParam<Waveform>,

    #[id = "osc4_waveform"]
    pub osc4_waveform: EnumParam<Waveform>,

    // Independent pulse-width controls (used by the Pulse waveform).
    #[id = "osc1_pulse_width"]
    pub osc1_pulse_width: FloatParam,
    #[id = "osc2_pulse_width"]
    pub osc2_pulse_width: FloatParam,
    #[id = "osc3_pulse_width"]
    pub osc3_pulse_width: FloatParam,
    #[id = "osc4_pulse_width"]
    pub osc4_pulse_width: FloatParam,

    // Oscillator levels
    #[id = "osc1_level"]
    pub osc1_level: FloatParam,

    #[id = "osc2_level"]
    pub osc2_level: FloatParam,

    #[id = "osc3_level"]
    pub osc3_level: FloatParam,

    #[id = "osc4_level"]
    pub osc4_level: FloatParam,

    // Oscillator octave controls
    #[id = "osc1_octave"]
    pub osc1_octave: FloatParam,

    #[id = "osc2_octave"]
    pub osc2_octave: FloatParam,

    #[id = "osc3_octave"]
    pub osc3_octave: FloatParam,

    #[id = "osc4_octave"]
    pub osc4_octave: FloatParam,

    // OSC 1 independent modulation engine
    #[id = "osc1_mod_source"]
    pub osc1_mod_source: FloatParam,
    #[id = "osc1_mod_rate"]
    pub osc1_mod_rate: FloatParam,
    #[id = "osc1_mod_amount"]
    pub osc1_mod_amount: FloatParam,
    #[id = "osc1_mod_destination"]
    pub osc1_mod_destination: EnumParam<ModDestination>,

    // OSC 2 independent modulation engine
    #[id = "osc2_mod_source"]
    pub osc2_mod_source: FloatParam,
    #[id = "osc2_mod_rate"]
    pub osc2_mod_rate: FloatParam,
    #[id = "osc2_mod_amount"]
    pub osc2_mod_amount: FloatParam,
    #[id = "osc2_mod_destination"]
    pub osc2_mod_destination: EnumParam<ModDestination>,

    // OSC 3 independent modulation engine
    #[id = "osc3_mod_source"]
    pub osc3_mod_source: FloatParam,
    #[id = "osc3_mod_rate"]
    pub osc3_mod_rate: FloatParam,
    #[id = "osc3_mod_amount"]
    pub osc3_mod_amount: FloatParam,
    #[id = "osc3_mod_destination"]
    pub osc3_mod_destination: EnumParam<ModDestination>,

    // OSC 4 independent modulation engine
    #[id = "osc4_mod_source"]
    pub osc4_mod_source: FloatParam,
    #[id = "osc4_mod_rate"]
    pub osc4_mod_rate: FloatParam,
    #[id = "osc4_mod_amount"]
    pub osc4_mod_amount: FloatParam,
    #[id = "osc4_mod_destination"]
    pub osc4_mod_destination: EnumParam<ModDestination>,
    // OSC 1
    #[id = "osc1_pan"]
    pub osc1_pan: FloatParam,

    #[id = "osc1_detune"]
    pub osc1_detune: FloatParam,

    #[id = "osc1_phase"]
    pub osc1_phase: FloatParam,

    // OSC 2
    #[id = "osc2_pan"]
    pub osc2_pan: FloatParam,

    #[id = "osc2_detune"]
    pub osc2_detune: FloatParam,

    #[id = "osc2_phase"]
    pub osc2_phase: FloatParam,

    // OSC 3
    #[id = "osc3_pan"]
    pub osc3_pan: FloatParam,

    #[id = "osc3_detune"]
    pub osc3_detune: FloatParam,

    #[id = "osc3_phase"]
    pub osc3_phase: FloatParam,

    // OSC 4
    #[id = "osc4_pan"]
    pub osc4_pan: FloatParam,

    #[id = "osc4_detune"]
    pub osc4_detune: FloatParam,

    #[id = "osc4_phase"]
    pub osc4_phase: FloatParam,

    // --------------------------------------------------
    // REVERB
    // --------------------------------------------------

    #[id = "reverb_enabled"]
    pub reverb_enabled: BoolParam,

    #[id = "reverb_size"]
    pub reverb_size: FloatParam,

    #[id = "reverb_decay"]
    pub reverb_decay: FloatParam,

    #[id = "reverb_damping"]
    pub reverb_damping: FloatParam,

    #[id = "reverb_mix"]
    pub reverb_mix: FloatParam,

    // --------------------------------------------------
    // DELAY
    // --------------------------------------------------

    #[id = "delay_enabled"]
    pub delay_enabled: BoolParam,

    // 0–7 represent the available musical time divisions.
    #[id = "delay_time"]
    pub delay_time: FloatParam,

    #[id = "delay_feedback"]
    pub delay_feedback: FloatParam,

    #[id = "delay_stereo"]
    pub delay_stereo: FloatParam,

    #[id = "delay_mix"]
    pub delay_mix: FloatParam,

    // --------------------------------------------------
    // DRIVE / SATURATION
    // --------------------------------------------------

    #[id = "drive_enabled"]
    pub drive_enabled: BoolParam,

    #[id = "drive_amount"]
    pub drive_amount: FloatParam,

    #[id = "drive_mix"]
    pub drive_mix: FloatParam,

    // --------------------------------------------------
    // COMPRESSOR
    // --------------------------------------------------

    #[id = "compressor_enabled"]
    pub compressor_enabled: BoolParam,

    #[id = "compressor_amount"]
    pub compressor_amount: FloatParam,

    #[id = "compressor_mix"]
    pub compressor_mix: FloatParam,
}

impl Default for HybridSynthParams {
    fn default() -> Self {
        Self {
            editor_state: EguiState::from_size(720, 560),


            // Four-band EQ defaults: neutral gains, enabled processing.
            osc1_eq_low: FloatParam::new("OSC 1 EQ Low", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            osc1_eq_low_mid: FloatParam::new("OSC 1 EQ Low Mid", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            osc1_eq_high_mid: FloatParam::new("OSC 1 EQ High Mid", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            osc1_eq_high: FloatParam::new("OSC 1 EQ High", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            osc1_eq_enabled: BoolParam::new("OSC 1 EQ On", true),
            osc2_eq_low: FloatParam::new("OSC 2 EQ Low", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            osc2_eq_low_mid: FloatParam::new("OSC 2 EQ Low Mid", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            osc2_eq_high_mid: FloatParam::new("OSC 2 EQ High Mid", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            osc2_eq_high: FloatParam::new("OSC 2 EQ High", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            osc2_eq_enabled: BoolParam::new("OSC 2 EQ On", true),
            osc3_eq_low: FloatParam::new("OSC 3 EQ Low", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            osc3_eq_low_mid: FloatParam::new("OSC 3 EQ Low Mid", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            osc3_eq_high_mid: FloatParam::new("OSC 3 EQ High Mid", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            osc3_eq_high: FloatParam::new("OSC 3 EQ High", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            osc3_eq_enabled: BoolParam::new("OSC 3 EQ On", true),
            osc4_eq_low: FloatParam::new("OSC 4 EQ Low", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            osc4_eq_low_mid: FloatParam::new("OSC 4 EQ Low Mid", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            osc4_eq_high_mid: FloatParam::new("OSC 4 EQ High Mid", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            osc4_eq_high: FloatParam::new("OSC 4 EQ High", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            osc4_eq_enabled: BoolParam::new("OSC 4 EQ On", true),
            sampler_eq_low: FloatParam::new("Sampler EQ Low", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            sampler_eq_low_mid: FloatParam::new("Sampler EQ Low Mid", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            sampler_eq_high_mid: FloatParam::new("Sampler EQ High Mid", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            sampler_eq_high: FloatParam::new("Sampler EQ High", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            sampler_eq_enabled: BoolParam::new("Sampler EQ On", true),
            pre_fx_eq_low: FloatParam::new("Pre-FX EQ Low", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            pre_fx_eq_low_mid: FloatParam::new("Pre-FX EQ Low Mid", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            pre_fx_eq_high_mid: FloatParam::new("Pre-FX EQ High Mid", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            pre_fx_eq_high: FloatParam::new("Pre-FX EQ High", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            pre_fx_eq_enabled: BoolParam::new("Pre-FX EQ On", true),
            delay_wet_eq_low: FloatParam::new("Delay Wet EQ Low", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            delay_wet_eq_low_mid: FloatParam::new("Delay Wet EQ Low Mid", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            delay_wet_eq_high_mid: FloatParam::new("Delay Wet EQ High Mid", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            delay_wet_eq_high: FloatParam::new("Delay Wet EQ High", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            delay_wet_eq_enabled: BoolParam::new("Delay Wet EQ On", true),
            reverb_wet_eq_low: FloatParam::new("Reverb Wet EQ Low", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            reverb_wet_eq_low_mid: FloatParam::new("Reverb Wet EQ Low Mid", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            reverb_wet_eq_high_mid: FloatParam::new("Reverb Wet EQ High Mid", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            reverb_wet_eq_high: FloatParam::new("Reverb Wet EQ High", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            reverb_wet_eq_enabled: BoolParam::new("Reverb Wet EQ On", true),
            master_out_eq_low: FloatParam::new("Master Out EQ Low", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            master_out_eq_low_mid: FloatParam::new("Master Out EQ Low Mid", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            master_out_eq_high_mid: FloatParam::new("Master Out EQ High Mid", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            master_out_eq_high: FloatParam::new("Master Out EQ High", 0.0, FloatRange::Linear { min: -90.0, max: 12.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" dB"),
            master_out_eq_enabled: BoolParam::new("Master Out EQ On", true),

            // Global controls
            gain: FloatParam::new(
                "Signal Level",
                -12.0,
                FloatRange::Linear {
                    min: -36.0,
                    max: 6.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" dB"),

            // WAV sampler
            sampler_level: FloatParam::new(
                "Sampler Level",
                100.0,
                FloatRange::Linear { min: 0.0, max: 100.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" %"),

            sampler_phase_invert: BoolParam::new(
                "Sampler Phase Invert",
                false,
            ),

            sampler_start_offset: FloatParam::new(
                "Sampler Start Offset",
                0.0,
                FloatRange::Linear { min: 0.0, max: 100.0 },
            )
            .with_unit(" %"),

            sampler_reverse: BoolParam::new(
                "Sampler Reverse",
                false,
            ),

            sampler_transpose: FloatParam::new(
                "Sampler Transpose",
                0.0,
                FloatRange::Linear { min: -12.0, max: 12.0 },
            )
            .with_step_size(1.0)
            .with_unit(" st"),

            sampler_octave: FloatParam::new(
                "Sampler Octave",
                0.0,
                FloatRange::Linear { min: -4.0, max: 4.0 },
            )
            .with_step_size(1.0)
            .with_unit(" oct"),

            sampler_loop_enabled: BoolParam::new("Sampler Loop On", false),
            sampler_loop_start: FloatParam::new(
                "Sampler Loop Start", 0.0,
                FloatRange::Linear { min: 0.0, max: 100.0 },
            ).with_unit(" %"),
            sampler_loop_end: FloatParam::new(
                "Sampler Loop End", 100.0,
                FloatRange::Linear { min: 0.0, max: 100.0 },
            ).with_unit(" %"),
            sampler_loop_ping_pong: BoolParam::new("Sampler Ping Pong", false),

            sampler_filter_enabled: BoolParam::new("Sampler Filter On", false),
            sampler_filter_mode: EnumParam::new("Sampler Filter Type", FilterMode::LowPass),
            sampler_filter_cutoff: FloatParam::new("Sampler Filter Frequency", 12_000.0, FloatRange::Skewed { min: 20.0, max: 20_000.0, factor: FloatRange::skew_factor(-2.0) }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" Hz"),
            sampler_filter_resonance: FloatParam::new("Sampler Filter Resonance", 0.707, FloatRange::Skewed { min: 0.5, max: 12.0, factor: FloatRange::skew_factor(-2.0) }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" Q"),
            sampler_filter_mix: FloatParam::new("Sampler Filter Wet Dry", 100.0, FloatRange::Linear { min: 0.0, max: 100.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),

            sampler_filter_env_enabled: BoolParam::new("Sampler Filter Envelope On", false),
            sampler_filter_env_target_cutoff: BoolParam::new("Sampler Filter Envelope Target Cutoff", false),
            sampler_filter_env_attack: FloatParam::new("Sampler Filter Envelope Attack", 0.0, FloatRange::Linear { min: 0.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            sampler_filter_env_decay: FloatParam::new("Sampler Filter Envelope Decay", 0.0, FloatRange::Linear { min: 0.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            sampler_filter_env_sustain: FloatParam::new("Sampler Filter Envelope Sustain", 100.0, FloatRange::Linear { min: 0.0, max: 100.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),
            sampler_filter_env_release: FloatParam::new("Sampler Filter Envelope Release",  2.0, FloatRange::Linear { min: 2.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),

            // Oscillator enable switches (all enabled by default).
            osc1_enabled: BoolParam::new("OSC 1 On", true),
            osc2_enabled: BoolParam::new("OSC 2 On", true),
            osc3_enabled: BoolParam::new("OSC 3 On", true),
            osc4_enabled: BoolParam::new("OSC 4 On", true),

            // Filters start bypassed to preserve the existing A20 sound by default.
            // Their wet/dry amount is ready at 100% when the user enables them.
            osc1_filter_enabled: BoolParam::new("OSC 1 Filter On", false),
            osc1_filter_mode: EnumParam::new("OSC 1 Filter Type", FilterMode::LowPass),
            osc1_filter_cutoff: FloatParam::new("OSC 1 Filter Frequency", 12_000.0, FloatRange::Skewed { min: 20.0, max: 20_000.0, factor: FloatRange::skew_factor(-2.0) }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" Hz"),
            osc1_filter_resonance: FloatParam::new("OSC 1 Filter Resonance", 0.707, FloatRange::Skewed { min: 0.5, max: 12.0, factor: FloatRange::skew_factor(-2.0) }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" Q"),
            osc1_filter_mix: FloatParam::new("OSC 1 Filter Wet Dry", 100.0, FloatRange::Linear { min: 0.0, max: 100.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),

            osc2_filter_enabled: BoolParam::new("OSC 2 Filter On", false),
            osc2_filter_mode: EnumParam::new("OSC 2 Filter Type", FilterMode::LowPass),
            osc2_filter_cutoff: FloatParam::new("OSC 2 Filter Frequency", 12_000.0, FloatRange::Skewed { min: 20.0, max: 20_000.0, factor: FloatRange::skew_factor(-2.0) }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" Hz"),
            osc2_filter_resonance: FloatParam::new("OSC 2 Filter Resonance", 0.707, FloatRange::Skewed { min: 0.5, max: 12.0, factor: FloatRange::skew_factor(-2.0) }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" Q"),
            osc2_filter_mix: FloatParam::new("OSC 2 Filter Wet Dry", 100.0, FloatRange::Linear { min: 0.0, max: 100.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),

            osc3_filter_enabled: BoolParam::new("OSC 3 Filter On", false),
            osc3_filter_mode: EnumParam::new("OSC 3 Filter Type", FilterMode::LowPass),
            osc3_filter_cutoff: FloatParam::new("OSC 3 Filter Frequency", 12_000.0, FloatRange::Skewed { min: 20.0, max: 20_000.0, factor: FloatRange::skew_factor(-2.0) }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" Hz"),
            osc3_filter_resonance: FloatParam::new("OSC 3 Filter Resonance", 0.707, FloatRange::Skewed { min: 0.5, max: 12.0, factor: FloatRange::skew_factor(-2.0) }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" Q"),
            osc3_filter_mix: FloatParam::new("OSC 3 Filter Wet Dry", 100.0, FloatRange::Linear { min: 0.0, max: 100.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),

            osc4_filter_enabled: BoolParam::new("OSC 4 Filter On", false),
            osc4_filter_mode: EnumParam::new("OSC 4 Filter Type", FilterMode::LowPass),
            osc4_filter_cutoff: FloatParam::new("OSC 4 Filter Frequency", 12_000.0, FloatRange::Skewed { min: 20.0, max: 20_000.0, factor: FloatRange::skew_factor(-2.0) }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" Hz"),
            osc4_filter_resonance: FloatParam::new("OSC 4 Filter Resonance", 0.707, FloatRange::Skewed { min: 0.5, max: 12.0, factor: FloatRange::skew_factor(-2.0) }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" Q"),
            osc4_filter_mix: FloatParam::new("OSC 4 Filter Wet Dry", 100.0, FloatRange::Linear { min: 0.0, max: 100.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),

            osc1_filter_env_enabled: BoolParam::new("OSC 1 Filter Envelope On", false),
            osc1_filter_env_target_cutoff: BoolParam::new("OSC 1 Filter Envelope Target Cutoff", false),
            osc1_filter_env_attack: FloatParam::new("OSC 1 Filter Envelope Attack", 0.0, FloatRange::Linear { min: 0.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            osc1_filter_env_decay: FloatParam::new("OSC 1 Filter Envelope Decay", 0.0, FloatRange::Linear { min: 0.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            osc1_filter_env_sustain: FloatParam::new("OSC 1 Filter Envelope Sustain", 100.0, FloatRange::Linear { min: 0.0, max: 100.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),
            osc1_filter_env_release: FloatParam::new("OSC 1 Filter Envelope Release",  2.0, FloatRange::Linear { min: 2.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),

            osc2_filter_env_enabled: BoolParam::new("OSC 2 Filter Envelope On", false),
            osc2_filter_env_target_cutoff: BoolParam::new("OSC 2 Filter Envelope Target Cutoff", false),
            osc2_filter_env_attack: FloatParam::new("OSC 2 Filter Envelope Attack", 0.0, FloatRange::Linear { min: 0.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            osc2_filter_env_decay: FloatParam::new("OSC 2 Filter Envelope Decay", 0.0, FloatRange::Linear { min: 0.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            osc2_filter_env_sustain: FloatParam::new("OSC 2 Filter Envelope Sustain", 100.0, FloatRange::Linear { min: 0.0, max: 100.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),
            osc2_filter_env_release: FloatParam::new("OSC 2 Filter Envelope Release",  2.0, FloatRange::Linear { min: 2.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),

            osc3_filter_env_enabled: BoolParam::new("OSC 3 Filter Envelope On", false),
            osc3_filter_env_target_cutoff: BoolParam::new("OSC 3 Filter Envelope Target Cutoff", false),
            osc3_filter_env_attack: FloatParam::new("OSC 3 Filter Envelope Attack", 0.0, FloatRange::Linear { min: 0.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            osc3_filter_env_decay: FloatParam::new("OSC 3 Filter Envelope Decay", 0.0, FloatRange::Linear { min: 0.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            osc3_filter_env_sustain: FloatParam::new("OSC 3 Filter Envelope Sustain", 100.0, FloatRange::Linear { min: 0.0, max: 100.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),
            osc3_filter_env_release: FloatParam::new("OSC 3 Filter Envelope Release",  2.0, FloatRange::Linear { min: 2.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),

            osc4_filter_env_enabled: BoolParam::new("OSC 4 Filter Envelope On", false),
            osc4_filter_env_target_cutoff: BoolParam::new("OSC 4 Filter Envelope Target Cutoff", false),
            osc4_filter_env_attack: FloatParam::new("OSC 4 Filter Envelope Attack", 0.0, FloatRange::Linear { min: 0.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            osc4_filter_env_decay: FloatParam::new("OSC 4 Filter Envelope Decay", 0.0, FloatRange::Linear { min: 0.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            osc4_filter_env_sustain: FloatParam::new("OSC 4 Filter Envelope Sustain", 100.0, FloatRange::Linear { min: 0.0, max: 100.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),
            osc4_filter_env_release: FloatParam::new("OSC 4 Filter Envelope Release",  2.0, FloatRange::Linear { min: 2.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),

            // Per-note amplitude envelopes. Attack and release have a 2 ms minimum to prevent abrupt discontinuities.
            osc1_amp_env_enabled: BoolParam::new("OSC 1 Amplitude Envelope On", false),
            osc1_amp_env_attack: FloatParam::new("OSC 1 Amplitude Envelope Attack", 2.0, FloatRange::Linear { min: 2.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            osc1_amp_env_decay: FloatParam::new("OSC 1 Amplitude Envelope Decay", 0.0, FloatRange::Linear { min: 0.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            osc1_amp_env_sustain: FloatParam::new("OSC 1 Amplitude Envelope Sustain", 100.0, FloatRange::Linear { min: 0.0, max: 100.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),
            osc1_amp_env_release: FloatParam::new("OSC 1 Amplitude Envelope Release", 2.0, FloatRange::Linear { min: 2.0, max: 1500.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            osc2_amp_env_enabled: BoolParam::new("OSC 2 Amplitude Envelope On", false),
            osc2_amp_env_attack: FloatParam::new("OSC 2 Amplitude Envelope Attack", 2.0, FloatRange::Linear { min: 2.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            osc2_amp_env_decay: FloatParam::new("OSC 2 Amplitude Envelope Decay", 0.0, FloatRange::Linear { min: 0.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            osc2_amp_env_sustain: FloatParam::new("OSC 2 Amplitude Envelope Sustain", 100.0, FloatRange::Linear { min: 0.0, max: 100.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),
            osc2_amp_env_release: FloatParam::new("OSC 2 Amplitude Envelope Release", 2.0, FloatRange::Linear { min: 2.0, max: 1500.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            osc3_amp_env_enabled: BoolParam::new("OSC 3 Amplitude Envelope On", false),
            osc3_amp_env_attack: FloatParam::new("OSC 3 Amplitude Envelope Attack", 2.0, FloatRange::Linear { min: 2.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            osc3_amp_env_decay: FloatParam::new("OSC 3 Amplitude Envelope Decay", 0.0, FloatRange::Linear { min: 0.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            osc3_amp_env_sustain: FloatParam::new("OSC 3 Amplitude Envelope Sustain", 100.0, FloatRange::Linear { min: 0.0, max: 100.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),
            osc3_amp_env_release: FloatParam::new("OSC 3 Amplitude Envelope Release", 2.0, FloatRange::Linear { min: 2.0, max: 1500.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            osc4_amp_env_enabled: BoolParam::new("OSC 4 Amplitude Envelope On", false),
            osc4_amp_env_attack: FloatParam::new("OSC 4 Amplitude Envelope Attack", 2.0, FloatRange::Linear { min: 2.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            osc4_amp_env_decay: FloatParam::new("OSC 4 Amplitude Envelope Decay", 0.0, FloatRange::Linear { min: 0.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            osc4_amp_env_sustain: FloatParam::new("OSC 4 Amplitude Envelope Sustain", 100.0, FloatRange::Linear { min: 0.0, max: 100.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),
            osc4_amp_env_release: FloatParam::new("OSC 4 Amplitude Envelope Release", 2.0, FloatRange::Linear { min: 2.0, max: 1500.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            sampler_amp_env_enabled: BoolParam::new("Sampler Amplitude Envelope On", false),
            sampler_amp_env_attack: FloatParam::new("Sampler Amplitude Envelope Attack", 2.0, FloatRange::Linear { min: 2.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            sampler_amp_env_decay: FloatParam::new("Sampler Amplitude Envelope Decay", 0.0, FloatRange::Linear { min: 0.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            sampler_amp_env_sustain: FloatParam::new("Sampler Amplitude Envelope Sustain", 100.0, FloatRange::Linear { min: 0.0, max: 100.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),
            sampler_amp_env_release: FloatParam::new("Sampler Amplitude Envelope Release", 2.0, FloatRange::Linear { min: 2.0, max: 1500.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            global_amp_env_attack: FloatParam::new("Global Amplitude Envelope Attack", 2.0, FloatRange::Linear { min: 2.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            global_amp_env_decay: FloatParam::new("Global Amplitude Envelope Decay", 5000.0, FloatRange::Linear { min: 0.0, max: 5000.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),
            global_amp_env_sustain: FloatParam::new("Global Amplitude Envelope Sustain", 100.0, FloatRange::Linear { min: 0.0, max: 100.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),
            global_amp_env_release: FloatParam::new("Global Amplitude Envelope Release", 250.0, FloatRange::Linear { min: 2.0, max: 1500.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),

            velocity_filter: FloatParam::new("Velocity Filter", 0.0, FloatRange::Linear { min: -100.0, max: 100.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),
            velocity_amp_attack: FloatParam::new("Velocity Amp Attack", 0.0, FloatRange::Linear { min: -100.0, max: 100.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),
            velocity_filter_attack: FloatParam::new("Velocity Filter Attack", 0.0, FloatRange::Linear { min: -100.0, max: 100.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),
            velocity_filter_decay: FloatParam::new("Velocity Filter Decay", 0.0, FloatRange::Linear { min: -100.0, max: 100.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),

            max_polyphony: EnumParam::new("Maximum MIDI Polyphony", MaxPolyphony::Sixteen),
            legato: BoolParam::new("Legato", false),
            portamento_enabled: BoolParam::new("Portamento Enabled", false),
            portamento_time: FloatParam::new("Portamento Time", 0.0, FloatRange::Linear { min: 0.0, max: 100.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" ms"),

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

            osc1_pulse_width: FloatParam::new("OSC 1 Pulse Width", 50.0, FloatRange::Linear { min: 5.0, max: 95.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),
            osc2_pulse_width: FloatParam::new("OSC 2 Pulse Width", 50.0, FloatRange::Linear { min: 5.0, max: 95.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),
            osc3_pulse_width: FloatParam::new("OSC 3 Pulse Width", 50.0, FloatRange::Linear { min: 5.0, max: 95.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),
            osc4_pulse_width: FloatParam::new("OSC 4 Pulse Width", 50.0, FloatRange::Linear { min: 5.0, max: 95.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),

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

            // Octave
            osc1_octave: FloatParam::new("OSC 1 Octave", 0.0, FloatRange::Linear { min: -4.0, max: 4.0 }).with_step_size(1.0).with_unit(" oct"),
            osc2_octave: FloatParam::new("OSC 2 Octave", 0.0, FloatRange::Linear { min: -4.0, max: 4.0 }).with_step_size(1.0).with_unit(" oct"),
            osc3_octave: FloatParam::new("OSC 3 Octave", 0.0, FloatRange::Linear { min: -4.0, max: 4.0 }).with_step_size(1.0).with_unit(" oct"),
            osc4_octave: FloatParam::new("OSC 4 Octave", 0.0, FloatRange::Linear { min: -4.0, max: 4.0 }).with_step_size(1.0).with_unit(" oct"),

            osc1_mod_source: FloatParam::new("OSC 1 Mod Source", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 }).with_smoother(SmoothingStyle::Linear(10.0)),
            osc1_mod_rate: FloatParam::new("OSC 1 Mod Rate", 1.0, FloatRange::Skewed { min: 0.05, max: 20.0, factor: FloatRange::skew_factor(-2.0) }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" Hz"),
            osc1_mod_amount: FloatParam::new("OSC 1 Mod Amount", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),
            osc1_mod_destination: EnumParam::new("OSC 1 Mod Destination", ModDestination::Amplitude),

            osc2_mod_source: FloatParam::new("OSC 2 Mod Source", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 }).with_smoother(SmoothingStyle::Linear(10.0)),
            osc2_mod_rate: FloatParam::new("OSC 2 Mod Rate", 1.0, FloatRange::Skewed { min: 0.05, max: 20.0, factor: FloatRange::skew_factor(-2.0) }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" Hz"),
            osc2_mod_amount: FloatParam::new("OSC 2 Mod Amount", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),
            osc2_mod_destination: EnumParam::new("OSC 2 Mod Destination", ModDestination::Amplitude),

            osc3_mod_source: FloatParam::new("OSC 3 Mod Source", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 }).with_smoother(SmoothingStyle::Linear(10.0)),
            osc3_mod_rate: FloatParam::new("OSC 3 Mod Rate", 1.0, FloatRange::Skewed { min: 0.05, max: 20.0, factor: FloatRange::skew_factor(-2.0) }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" Hz"),
            osc3_mod_amount: FloatParam::new("OSC 3 Mod Amount", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),
            osc3_mod_destination: EnumParam::new("OSC 3 Mod Destination", ModDestination::Amplitude),

            osc4_mod_source: FloatParam::new("OSC 4 Mod Source", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 }).with_smoother(SmoothingStyle::Linear(10.0)),
            osc4_mod_rate: FloatParam::new("OSC 4 Mod Rate", 1.0, FloatRange::Skewed { min: 0.05, max: 20.0, factor: FloatRange::skew_factor(-2.0) }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" Hz"),
            osc4_mod_amount: FloatParam::new("OSC 4 Mod Amount", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 }).with_smoother(SmoothingStyle::Linear(10.0)).with_unit(" %"),
            osc4_mod_destination: EnumParam::new("OSC 4 Mod Destination", ModDestination::Amplitude),
            // Pan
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

            // Detune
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

            // Phase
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

            // REVERB
            reverb_enabled: BoolParam::new(
                "Reverb On",
                false,
            ),

            reverb_size: FloatParam::new(
                "Reverb Size",
                50.0,
                FloatRange::Linear { min: 0.0, max: 100.0 },
            )
            .with_smoother(SmoothingStyle::Linear(20.0)),

            reverb_decay: FloatParam::new(
                "Reverb Decay",
                2.5,
                FloatRange::Linear { min: 0.1, max: 10.0 },
            )
            .with_smoother(SmoothingStyle::Linear(20.0))
            .with_unit(" s"),

            reverb_damping: FloatParam::new(
                "Reverb Damping",
                50.0,
                FloatRange::Linear { min: 0.0, max: 100.0 },
            )
            .with_smoother(SmoothingStyle::Linear(20.0)),

            reverb_mix: FloatParam::new(
                "Reverb Mix",
                25.0,
                FloatRange::Linear { min: 0.0, max: 100.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" %"),

            // DELAY
            delay_enabled: BoolParam::new(
                "Delay On",
                false,
            ),

            // Index mapping:
            // 0 = 1/1, 1 = 1/2, 2 = 1/4, 3 = 1/8,
            // 4 = 1/16, 5 = dotted 1/8, 6 = dotted 1/4,
            // 7 = triplet 1/8.
            delay_time: FloatParam::new(
                "Delay Time",
                3.0,
                FloatRange::Linear { min: 0.0, max: 7.0 },
            )
            .with_step_size(1.0),

            delay_feedback: FloatParam::new(
                "Delay Feedback",
                35.0,
                FloatRange::Linear { min: 0.0, max: 95.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" %"),

            delay_stereo: FloatParam::new(
                "Delay Stereo",
                50.0,
                FloatRange::Linear { min: 0.0, max: 100.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" %"),

            delay_mix: FloatParam::new(
                "Delay Mix",
                20.0,
                FloatRange::Linear { min: 0.0, max: 100.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" %"),

            // DRIVE / SATURATION
            drive_enabled: BoolParam::new(
                "Drive On",
                false,
            ),

            drive_amount: FloatParam::new(
                "Drive Amount",
                6.0,
                FloatRange::Linear { min: 0.0, max: 24.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" dB"),

            drive_mix: FloatParam::new(
                "Drive Mix",
                100.0,
                FloatRange::Linear { min: 0.0, max: 100.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" %"),

            // COMPRESSOR
            compressor_enabled: BoolParam::new(
                "Compressor On",
                false,
            ),

            compressor_amount: FloatParam::new(
                "Compressor Amount",
                35.0,
                FloatRange::Linear { min: 0.0, max: 100.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" %"),

            compressor_mix: FloatParam::new(
                "Compressor Mix",
                100.0,
                FloatRange::Linear { min: 0.0, max: 100.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" %"),
        }
    }
}
