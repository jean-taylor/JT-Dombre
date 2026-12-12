
use nih_plug::prelude::*;
use nih_plug_egui::{create_egui_editor, egui};
use std::sync::Arc;

use crate::oscillator::Waveform;
use crate::parameters::HybridSynthParams;
use crate::OSCILLATOR_COUNT;

const PANEL: egui::Color32 = egui::Color32::from_rgb(145, 151, 153);
const MODULE: egui::Color32 = egui::Color32::from_rgb(185, 189, 188);
const KNOB: egui::Color32 = egui::Color32::from_rgb(218, 219, 213);
const KNOB_EDGE: egui::Color32 = egui::Color32::from_rgb(95, 99, 99);
const INK: egui::Color32 = egui::Color32::from_rgb(35, 38, 38);
const ACCENT: egui::Color32 = egui::Color32::from_rgb(45, 105, 100);

#[derive(Default)]
struct EditorState {
    drag_start_index: [usize; OSCILLATOR_COUNT],
    drag_start_pointer: [egui::Pos2; OSCILLATOR_COUNT],
    drag_start_angle: [f32; OSCILLATOR_COUNT],
    drag_mode: [u8; OSCILLATOR_COUNT],
    drag_active: [bool; OSCILLATOR_COUNT],

    // 16 oscillator knobs + 3 global knobs
    knob_start_value: [f32; 19],
    knob_start_pointer: [egui::Pos2; 19],
    knob_active: [bool; 19],
}

pub fn create_editor(
    params: Arc<HybridSynthParams>,
) -> Option<Box<dyn Editor>> {
    create_egui_editor(
        params.editor_state.clone(),
        EditorState::default(),
        |_, _| {},
        move |egui_ctx, setter, state| {
            egui_ctx.set_visuals(egui::Visuals::light());

            egui::CentralPanel::default()
                .frame(
                    egui::Frame::default()
                        .fill(PANEL)
                        .inner_margin(egui::Margin::same(12)),
                )
                .show(egui_ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.heading(
                            egui::RichText::new("DOMBRÉ")
                                .size(27.0)
                                .strong()
                                .color(INK),
                        );
                        ui.label(
                            egui::RichText::new("by JT")
                                .size(12.0)
                                .color(INK),
                        );
                    });

                    ui.add_space(8.0);
                    dark_separator(ui);
                    ui.add_space(8.0);

                    let oscillators = [
                        (
                            &params.osc1_waveform,
                            &params.osc1_level,
                            &params.osc1_pan,
                            &params.osc1_detune,
                            &params.osc1_phase,
                        ),
                        (
                            &params.osc2_waveform,
                            &params.osc2_level,
                            &params.osc2_pan,
                            &params.osc2_detune,
                            &params.osc2_phase,
                        ),
                        (
                            &params.osc3_waveform,
                            &params.osc3_level,
                            &params.osc3_pan,
                            &params.osc3_detune,
                            &params.osc3_phase,
                        ),
                        (
                            &params.osc4_waveform,
                            &params.osc4_level,
                            &params.osc4_pan,
                            &params.osc4_detune,
                            &params.osc4_phase,
                        ),
                    ];

                    egui::Grid::new("dombre_oscillator_grid")
                        .num_columns(2)
                        .spacing(egui::vec2(12.0, 12.0))
                        .show(ui, |ui| {
                            for (index, (waveform, level, pan, detune, phase))
                                in oscillators.iter().enumerate()
                            {
                                oscillator_section(
                                    ui,
                                    index,
                                    waveform,
                                    level,
                                    pan,
                                    detune,
                                    phase,
                                    setter,
                                    state,
                                );

                                if index % 2 == 1 {
                                    ui.end_row();
                                }
                            }
                        });

                    ui.add_space(8.0);
                    dark_separator(ui);
                    ui.add_space(8.0);

                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new("GLOBAL CONTROLS")
                                .strong()
                                .size(14.0)
                                .color(INK),
                        );
                    });

                    ui.add_space(6.0);

                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing.x = 28.0;

                        float_knob(
                            ui,
                            &params.gain,
                            setter,
                            state,
                            16,
                            "OUTPUT",
                            -36.0,
                            6.0,
                            -12.0,
                            " dB",
                            "-36        0        +6",
                        );

                        float_knob(
                            ui,
                            &params.attack,
                            setter,
                            state,
                            17,
                            "ATTACK",
                            1.0,
                            1000.0,
                            5.0,
                            " ms",
                            "1                 1000",
                        );

                        float_knob(
                            ui,
                            &params.release,
                            setter,
                            state,
                            18,
                            "RELEASE",
                            5.0,
                            3000.0,
                            120.0,
                            " ms",
                            "5                 3000",
                        );
                    });
                });
        },
    )
}

fn dark_separator(ui: &mut egui::Ui) {
    let rect = ui.available_rect_before_wrap();
    let y = rect.min.y + 1.0;

    ui.painter().line_segment(
        [
            egui::pos2(rect.min.x, y),
            egui::pos2(rect.max.x, y),
        ],
        egui::Stroke::new(1.0, KNOB_EDGE),
    );

    ui.add_space(3.0);
}

fn oscillator_section(
    ui: &mut egui::Ui,
    index: usize,
    waveform: &EnumParam<Waveform>,
    level: &FloatParam,
    pan: &FloatParam,
    detune: &FloatParam,
    phase: &FloatParam,
    setter: &ParamSetter,
    state: &mut EditorState,
) {
    egui::Frame::group(ui.style())
        .fill(MODULE)
        .stroke(egui::Stroke::new(1.5, KNOB_EDGE))
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.set_min_width(390.0);

            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!("OSCILLATOR {}", index + 1))
                        .strong()
                        .size(14.0)
                        .color(INK),
                );

                ui.add_space(12.0);

                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("WAVEFORM")
                            .size(10.0)
                            .strong()
                            .color(INK),
                    );

                    waveform_knob(
                        ui,
                        waveform,
                        setter,
                        state,
                        index,
                    );
                });
            });

            ui.add_space(5.0);
            dark_separator(ui);
            ui.add_space(4.0);

            // Reserve four independent state slots per oscillator.
            let base = index * 4;

            ui.columns(4, |columns| {
                float_knob(
                    &mut columns[0],
                    level,
                    setter,
                    state,
                    base,
                    "LEVEL",
                    0.0,
                    1.0,
                    if index == 0 { 1.0 } else { 0.0 },
                    "",
                    "0       50      100",
                );

                float_knob(
                    &mut columns[1],
                    pan,
                    setter,
                    state,
                    base + 1,
                    "PAN",
                    -100.0,
                    100.0,
                    0.0,
                    "%",
                    "L       C       R",
                );

                float_knob(
                    &mut columns[2],
                    detune,
                    setter,
                    state,
                    base + 2,
                    "DETUNE",
                    -100.0,
                    100.0,
                    0.0,
                    " ct",
                    "-100     0     +100",
                );

                float_knob(
                    &mut columns[3],
                    phase,
                    setter,
                    state,
                    base + 3,
                    "PHASE",
                    0.0,
                    360.0,
                    0.0,
                    "°",
                    "0       180      360",
                );
            });
        });
}

fn float_knob(
    ui: &mut egui::Ui,
    param: &FloatParam,
    setter: &ParamSetter,
    state: &mut EditorState,
    knob_index: usize,
    label: &str,
    min: f32,
    max: f32,
    default: f32,
    suffix: &str,
    scale_hint: &str,
) {
    let current = param.value();

    ui.vertical_centered(|ui| {
        ui.label(
            egui::RichText::new(label)
                .strong()
                .size(10.0)
                .color(INK),
        );

        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(72.0, 68.0),
            egui::Sense::click_and_drag(),
        );

        let center = rect.center();
        let painter = ui.painter();

        let normalized =
            ((current - min) / (max - min)).clamp(0.0, 1.0);

        let start_angle = -135.0_f32.to_radians();
        let end_angle = 135.0_f32.to_radians();

        // Graduated scale
        for tick in 0..=10 {
            let fraction = tick as f32 / 10.0;
            let angle =
                start_angle + fraction * (end_angle - start_angle);

            let direction =
                egui::vec2(angle.cos(), angle.sin());

            let outer = center + direction * 29.0;
            let inner = center + direction *
                if tick % 5 == 0 { 23.0 } else { 25.5 };

            painter.line_segment(
                [inner, outer],
                egui::Stroke::new(
                    if tick % 5 == 0 { 2.0 } else { 1.0 },
                    INK,
                ),
            );
        }

        // Knob shadow
        painter.circle_filled(
            center + egui::vec2(1.5, 2.0),
            21.0,
            egui::Color32::from_gray(95),
        );

        // Plastic knob body
        painter.circle_filled(center, 21.0, KNOB);

        painter.circle_stroke(
            center,
            21.0,
            egui::Stroke::new(1.5, KNOB_EDGE),
        );

        // Subtle inner highlight
        painter.circle_stroke(
            center - egui::vec2(0.0, 1.0),
            17.5,
            egui::Stroke::new(
                1.0,
                egui::Color32::from_rgb(245, 245, 238),
            ),
        );

        // Position indicator
        let angle =
            start_angle + normalized * (end_angle - start_angle);

        let direction =
            egui::vec2(angle.cos(), angle.sin());

        painter.line_segment(
            [
                center,
                center + direction * 16.0,
            ],
            egui::Stroke::new(2.5, INK),
        );

        painter.circle_filled(center, 2.5, INK);

        // Drag interaction
        if response.drag_started_by(egui::PointerButton::Primary) {
            if let Some(pointer) = response.interact_pointer_pos() {
                state.knob_start_value[knob_index] = current;
                state.knob_start_pointer[knob_index] = pointer;
                state.knob_active[knob_index] = true;

                setter.begin_set_parameter(param);
            }
        }

        if response.dragged_by(egui::PointerButton::Primary) {
            if let Some(pointer) = response.interact_pointer_pos() {
                if state.knob_active[knob_index] {
                    let delta_y =
                        state.knob_start_pointer[knob_index].y - pointer.y;

                    let sensitivity = (max - min) / 150.0;

                    let new_value = (
                        state.knob_start_value[knob_index]
                        + delta_y * sensitivity
                    )
                    .clamp(min, max);

                    setter.set_parameter(param, new_value);
                }
            }
        }

        if response.drag_stopped_by(egui::PointerButton::Primary) {
            if state.knob_active[knob_index] {
                setter.end_set_parameter(param);
                state.knob_active[knob_index] = false;
            }
        }

        if response.double_clicked_by(egui::PointerButton::Primary) {
            setter.begin_set_parameter(param);
            setter.set_parameter(param, default);
            setter.end_set_parameter(param);
        }

        response.on_hover_text(
            "Drag vertically to adjust. Double-click to reset.",
        );

        ui.label(
            egui::RichText::new(format!("{:.0}{}", current, suffix))
                .strong()
                .size(11.0)
                .color(INK),
        );

        ui.label(
            egui::RichText::new(scale_hint)
                .size(8.0)
                .color(INK),
        );
    });
}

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
        egui::vec2(58.0, 58.0),
        egui::Sense::click_and_drag(),
    );

    let center = rect.center();
    let radius = 17.0;
    let painter = ui.painter();

    // Graduated selector positions
    for index in 0..4 {
        let angle =
            (-135.0 + index as f32 * 90.0).to_radians();

        let direction =
            egui::vec2(angle.cos(), angle.sin());

        painter.line_segment(
            [
                center + direction * 21.0,
                center + direction * 26.0,
            ],
            egui::Stroke::new(
                2.0,
                if index == current_index { ACCENT } else { INK },
            ),
        );
    }

    painter.circle_filled(
        center + egui::vec2(1.0, 2.0),
        radius,
        egui::Color32::from_gray(95),
    );

    painter.circle_filled(center, radius, KNOB);

    painter.circle_stroke(
        center,
        radius,
        egui::Stroke::new(1.5, KNOB_EDGE),
    );

    let angle =
        (-135.0 + current_index as f32 * 90.0).to_radians();

    let direction =
        egui::vec2(angle.cos(), angle.sin());

    painter.line_segment(
        [
            center,
            center + direction * 13.0,
        ],
        egui::Stroke::new(2.5, INK),
    );

    if response.drag_started_by(egui::PointerButton::Primary) {
        if let Some(pointer) = response.interact_pointer_pos() {
            let offset = pointer - center;

            state.drag_start_index[oscillator_index] = current_index;
            state.drag_start_pointer[oscillator_index] = pointer;
            state.drag_start_angle[oscillator_index] =
                offset.y.atan2(offset.x);

            state.drag_mode[oscillator_index] =
                if offset.length() >= 20.0 { 1 } else { 0 };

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

                    (angle_delta / std::f32::consts::FRAC_PI_2).round()
                        as i32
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

    if response.double_clicked_by(egui::PointerButton::Primary) {
        setter.begin_set_parameter(param);
        setter.set_parameter(param, Waveform::Saw);
        setter.end_set_parameter(param);
    }

    response.on_hover_text(
        "Drag or use the wheel to change waveform. Double-click resets to Saw.",
    );

    ui.label(
        egui::RichText::new(current.label())
            .strong()
            .size(10.0)
            .color(INK),
    );
}
