
use nih_plug::prelude::*;
use nih_plug_egui::{create_egui_editor, egui, widgets, EguiState};
use std::sync::Arc;

const MAX_VOICES: usize = 16;
const OSCILLATOR_COUNT: usize = 4;
const DEFAULT_ATTACK_MS: f32 = 5.0;
const DEFAULT_RELEASE_MS: f32 = 120.0;

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
enum Waveform {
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
    fn label(self) -> &'static str {
        match self {
            Self::Sine => "Sine",
            Self::Triangle => "Triangle",
            Self::Square => "Square",
            Self::Saw => "Saw",
        }
    }

    fn sample(self, phase: f32, phase_increment: f32) -> f32 {
        match self {
            Self::Sine => (phase * std::f32::consts::TAU).sin(),

            Self::Triangle => 1.0 - 4.0 * (phase - 0.5).abs(),

            Self::Square => {
                let mut square =
                    if phase < 0.5 { 1.0 } else { -1.0 };

                square += poly_blep(phase, phase_increment);

                let second_edge = (phase + 0.5) % 1.0;
                square -= poly_blep(second_edge, phase_increment);

                square
            }

            Self::Saw => {
                2.0 * phase - 1.0
                    - poly_blep(phase, phase_increment)
            }
        }
    }
}

#[derive(Default)]
struct EditorState {
    drag_start_index: [usize; OSCILLATOR_COUNT],
    drag_start_pointer: [egui::Pos2; OSCILLATOR_COUNT],
    drag_start_angle: [f32; OSCILLATOR_COUNT],
    drag_mode: [u8; OSCILLATOR_COUNT],
    drag_active: [bool; OSCILLATOR_COUNT],
}

struct Voice {
    active: bool,
    releasing: bool,
    note: u8,
    velocity: f32,
    phases: [f32; OSCILLATOR_COUNT],
    envelope: f32,
    release_step: f32,
    age: u64,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            active: false,
            releasing: false,
            note: 0,
            velocity: 0.0,
            phases: [0.0; OSCILLATOR_COUNT],
            envelope: 0.0,
            release_step: 0.0,
            age: 0,
        }
    }
}

impl Voice {
    fn start(&mut self, note: u8, velocity: f32, age: u64) {
        self.active = true;
        self.releasing = false;
        self.note = note;
        self.velocity = velocity.clamp(0.0, 1.0);
        self.phases = [0.0; OSCILLATOR_COUNT];
        self.envelope = 0.0;
        self.release_step = 0.0;
        self.age = age;
    }

    fn release(&mut self, sample_rate: f32, release_ms: f32) {
        if self.active && !self.releasing {
            self.releasing = true;

            let release_samples =
                (release_ms.max(1.0) * 0.001 * sample_rate).max(1.0);

            self.release_step = self.envelope / release_samples;
        }
    }
}

#[derive(Params)]
struct HybridSynthParams {
    #[persist = "editor-state"]
    editor_state: Arc<EguiState>,

    #[id = "gain"]
    gain: FloatParam,

    #[id = "attack"]
    attack: FloatParam,

    #[id = "release"]
    release: FloatParam,

    // Keep the original OSC 1 parameter ID for compatibility.
    #[id = "waveform"]
    osc1_waveform: EnumParam<Waveform>,

    #[id = "osc2_waveform"]
    osc2_waveform: EnumParam<Waveform>,

    #[id = "osc3_waveform"]
    osc3_waveform: EnumParam<Waveform>,

    #[id = "osc4_waveform"]
    osc4_waveform: EnumParam<Waveform>,

    #[id = "osc1_level"]
    osc1_level: FloatParam,

    #[id = "osc2_level"]
    osc2_level: FloatParam,

    #[id = "osc3_level"]
    osc3_level: FloatParam,

    #[id = "osc4_level"]
    osc4_level: FloatParam,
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

pub struct HybridSynth {
    params: Arc<HybridSynthParams>,
    voices: [Voice; MAX_VOICES],
    sample_rate: f32,
    next_age: u64,
}

impl Default for HybridSynth {
    fn default() -> Self {
        Self {
            params: Arc::new(HybridSynthParams::default()),
            voices: std::array::from_fn(|_| Voice::default()),
            sample_rate: 44_100.0,
            next_age: 0,
        }
    }
}

#[inline]
fn poly_blep(phase: f32, phase_increment: f32) -> f32 {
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

impl HybridSynth {
    fn start_voice(&mut self, note: u8, velocity: f32) {
        self.next_age = self.next_age.wrapping_add(1);

        let slot = self.voices.iter().position(|v| !v.active).unwrap_or_else(|| {
            self.voices
                .iter()
                .enumerate()
                .min_by_key(|(_, v)| v.age)
                .map(|(i, _)| i)
                .unwrap_or(0)
        });

        self.voices[slot].start(note, velocity, self.next_age);
    }

    fn release_note(&mut self, note: u8, release_ms: f32) {
        for voice in &mut self.voices {
            if voice.active && voice.note == note {
                voice.release(self.sample_rate, release_ms);
            }
        }
    }

    fn next_voice_sample(
        voice: &mut Voice,
        sample_rate: f32,
        attack_ms: f32,
        waveforms: [Waveform; OSCILLATOR_COUNT],
        levels: [f32; OSCILLATOR_COUNT],
    ) -> f32 {
        if !voice.active {
            return 0.0;
        }

        // One shared envelope controls all four oscillators.
        if voice.releasing {
            voice.envelope =
                (voice.envelope - voice.release_step).max(0.0);

            if voice.envelope <= 0.00001 {
                voice.active = false;
                return 0.0;
            }
        } else {
            let attack_samples =
                (attack_ms.max(1.0) * 0.001 * sample_rate).max(1.0);

            voice.envelope =
                (voice.envelope + 1.0 / attack_samples).min(1.0);
        }

        let frequency = util::midi_note_to_freq(voice.note);
        let phase_increment = (frequency / sample_rate).clamp(0.0, 0.49);

        let mut mixed = 0.0;

        for index in 0..OSCILLATOR_COUNT {
            let oscillator = waveforms[index].sample(
                voice.phases[index],
                phase_increment,
            );

            mixed += oscillator * levels[index];

            voice.phases[index] += phase_increment;

            if voice.phases[index] >= 1.0 {
                voice.phases[index] -= 1.0;
            }
        }

        mixed * voice.envelope * voice.velocity
    }
}

// Drag mode:
// 0 = not started
// 1 = circular drag
// 2 = horizontal drag
// 3 = vertical drag
fn waveform_knob(
    ui: &mut egui::Ui,
    param: &EnumParam<Waveform>,
    setter: &ParamSetter,
    state: &mut EditorState,
    oscillator_index: usize,
) {
    let current = param.value();
    let current_index = current.to_index();

    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(86.0, 86.0),
        egui::Sense::click_and_drag(),
    );

    let center = rect.center();
    let radius = 25.0;

    let painter = ui.painter();

    painter.circle_filled(
        center,
        radius,
        egui::Color32::from_gray(43),
    );

    painter.circle_stroke(
        center,
        radius,
        egui::Stroke::new(2.0, egui::Color32::from_gray(155)),
    );

    for index in 0..4 {
        let angle =
            (-135.0 + index as f32 * 90.0).to_radians();

        let direction =
            egui::vec2(angle.cos(), angle.sin());

        let color = if index == current_index {
            egui::Color32::from_rgb(70, 200, 170)
        } else {
            egui::Color32::from_gray(110)
        };

        painter.line_segment(
            [
                center + direction * (radius + 5.0),
                center + direction * (radius + 12.0),
            ],
            egui::Stroke::new(3.0, color),
        );
    }

    let angle =
        (-135.0 + current_index as f32 * 90.0).to_radians();

    let direction =
        egui::vec2(angle.cos(), angle.sin());

    painter.line_segment(
        [
            center,
            center + direction * (radius - 7.0),
        ],
        egui::Stroke::new(
            3.0,
            egui::Color32::from_rgb(100, 235, 195),
        ),
    );

    // Start gesture only with the primary mouse button.
    if response.drag_started_by(egui::PointerButton::Primary) {
        if let Some(pointer) = response.interact_pointer_pos() {
            let offset = pointer - center;

            state.drag_start_index[oscillator_index] = current_index;
            state.drag_start_pointer[oscillator_index] = pointer;
            state.drag_start_angle[oscillator_index] =
                offset.y.atan2(offset.x);

            // The outer ring selects circular mode.
            state.drag_mode[oscillator_index] =
                if offset.length() >= 27.0 { 1 } else { 0 };

            state.drag_active[oscillator_index] = true;

            setter.begin_set_parameter(param);
        }
    }

    if response.dragged_by(egui::PointerButton::Primary) {
        if let Some(pointer) = response.interact_pointer_pos() {
            let start_index =
                state.drag_start_index[oscillator_index];

            let start_pointer =
                state.drag_start_pointer[oscillator_index];

            let delta = pointer - start_pointer;

            // Choose horizontal or vertical mode from the initial movement.
            if state.drag_mode[oscillator_index] == 0
                && delta.length() >= 3.0
            {
                state.drag_mode[oscillator_index] =
                    if delta.x.abs() > delta.y.abs() { 2 } else { 3 };
            }

            let steps = match state.drag_mode[oscillator_index] {
                1 => {
                    let offset = pointer - center;
                    let current_angle = offset.y.atan2(offset.x);

                    let mut angle_delta =
                        current_angle
                            - state.drag_start_angle[oscillator_index];

                    while angle_delta > std::f32::consts::PI {
                        angle_delta -= std::f32::consts::TAU;
                    }

                    while angle_delta < -std::f32::consts::PI {
                        angle_delta += std::f32::consts::TAU;
                    }

                    (angle_delta / std::f32::consts::FRAC_PI_2).round() as i32
                }

                2 => (delta.x / 22.0).round() as i32,

                3 => (-delta.y / 22.0).round() as i32,

                _ => 0,
            };

            let index =
                (start_index as i32 + steps).rem_euclid(4) as usize;

            let new_waveform = Waveform::from_index(index);

            if param.value() != new_waveform {
                setter.set_parameter(param, new_waveform);
            }
        }
    }

    if response.drag_stopped_by(egui::PointerButton::Primary) {
        if state.drag_active[oscillator_index] {
            setter.end_set_parameter(param);
            state.drag_active[oscillator_index] = false;
            state.drag_mode[oscillator_index] = 0;
        }
    }

    // Mouse wheel: one position per wheel event.
    if response.hovered() {
        let scroll = ui.input(|input| input.raw_scroll_delta.y);

        if scroll.abs() > 0.0 {
            let next_index = if scroll > 0.0 {
                (current_index + 1) % 4
            } else {
                (current_index + 3) % 4
            };

            setter.begin_set_parameter(param);
            setter.set_parameter(param, Waveform::from_index(next_index));
            setter.end_set_parameter(param);
        }
    }

    // Double-click resets to Saw.
    if response.double_clicked_by(egui::PointerButton::Primary) {
        setter.begin_set_parameter(param);
        setter.set_parameter(param, Waveform::Saw);
        setter.end_set_parameter(param);
    }

    response.on_hover_text(
        "Drag inside vertically or horizontally. Drag the outer ring circularly. Wheel changes waveform. Double-click resets to Saw.",
    );

    ui.label(current.label());
}

impl Plugin for HybridSynth {
    const NAME: &'static str = "Dombre";
    const VENDOR: &'static str = "JT";
    const URL: &'static str = "https://github.com/jean-taylor/JT-Dombre";
    const EMAIL: &'static str = "not-provided@example.invalid";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];

    const MIDI_INPUT: MidiConfig = MidiConfig::Basic;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(
        &mut self,
        _async_executor: AsyncExecutor<Self>,
    ) -> Option<Box<dyn Editor>> {
        let params = self.params.clone();

        create_egui_editor(
            self.params.editor_state.clone(),
            EditorState::default(),
            |_, _| {},
            move |egui_ctx, setter, state| {
                egui::CentralPanel::default().show(egui_ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.heading("Dombre");
                            ui.label("by JT");
                        });

                        ui.separator();

                        let oscillators = [
                            (&params.osc1_waveform, &params.osc1_level),
                            (&params.osc2_waveform, &params.osc2_level),
                            (&params.osc3_waveform, &params.osc3_level),
                            (&params.osc4_waveform, &params.osc4_level),
                        ];

                        for (index, (waveform, level)) in
                            oscillators.iter().enumerate()
                        {
                            ui.group(|ui| {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(format!("OSC {}", index + 1));

                                        waveform_knob(
                                            ui,
                                            waveform,
                                            setter,
                                            state,
                                            index,
                                        );
                                    });

                                    ui.vertical(|ui| {
                                        ui.label("LEVEL");

                                        ui.add(
                                            widgets::ParamSlider::for_param(
                                                *level,
                                                setter,
                                            ),
                                        );
                                    });
                                });
                            });
                        }

                        ui.separator();

                        ui.label("Output");
                        ui.add(widgets::ParamSlider::for_param(
                            &params.gain,
                            setter,
                        ));

                        ui.label("Attack");
                        ui.add(widgets::ParamSlider::for_param(
                            &params.attack,
                            setter,
                        ));

                        ui.label("Release");
                        ui.add(widgets::ParamSlider::for_param(
                            &params.release,
                            setter,
                        ));
                    });
                });
            },
        )
    }

    fn initialize(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        self.sample_rate = buffer_config.sample_rate.max(1.0);
        true
    }

    fn reset(&mut self) {
        for voice in &mut self.voices {
            *voice = Voice::default();
        }
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let mut next_event = context.next_event();

        for (sample_index, channel_samples) in buffer.iter_samples().enumerate() {
            while let Some(event) = next_event {
                if event.timing() > sample_index as u32 {
                    break;
                }

                match event {
                    NoteEvent::NoteOn { note, velocity, .. } => {
                        self.start_voice(note, velocity);
                    }

                    NoteEvent::NoteOff { note, .. } => {
                        self.release_note(
                            note,
                            self.params.release.value(),
                        );
                    }

                    _ => {}
                }

                next_event = context.next_event();
            }

            let attack_ms = self.params.attack.value();

            let waveforms = [
                self.params.osc1_waveform.value(),
                self.params.osc2_waveform.value(),
                self.params.osc3_waveform.value(),
                self.params.osc4_waveform.value(),
            ];

            let levels = [
                self.params.osc1_level.smoothed.next(),
                self.params.osc2_level.smoothed.next(),
                self.params.osc3_level.smoothed.next(),
                self.params.osc4_level.smoothed.next(),
            ];

            let mut mixed = 0.0;
            let mut active_count = 0usize;

            for voice in &mut self.voices {
                if voice.active {
                    active_count += 1;

                    mixed += Self::next_voice_sample(
                        voice,
                        self.sample_rate,
                        attack_ms,
                        waveforms,
                        levels,
                    );
                }
            }

            if active_count > 1 {
                mixed /= (active_count as f32).sqrt();
            }

            let output =
                mixed * util::db_to_gain_fast(
                    self.params.gain.smoothed.next(),
                );

            for channel in channel_samples {
                *channel = output;
            }
        }

        ProcessStatus::KeepAlive
    }
}

impl ClapPlugin for HybridSynth {
    const CLAP_ID: &'static str = "org.hybridsynth.v001.instrument";

    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Dombre by JT - polyphonic synthesizer");

    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;

    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::Instrument,
        ClapFeature::Synthesizer,
        ClapFeature::Stereo,
    ];
}

nih_export_clap!(HybridSynth);
