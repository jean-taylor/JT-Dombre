
use nih_plug::prelude::*;
use nih_plug_egui::{create_egui_editor, egui, widgets};
use std::sync::Arc;

use crate::oscillator::Waveform;
use crate::parameters::HybridSynthParams;
use crate::OSCILLATOR_COUNT;

#[derive(Default)]
struct EditorState {
    drag_start_index: [usize; OSCILLATOR_COUNT],
    drag_start_pointer: [egui::Pos2; OSCILLATOR_COUNT],
    drag_start_angle: [f32; OSCILLATOR_COUNT],
    drag_mode: [u8; OSCILLATOR_COUNT],
    drag_active: [bool; OSCILLATOR_COUNT],
}

pub fn create_editor(
    params: Arc<HybridSynthParams>,
) -> Option<Box<dyn Editor>> {
    create_egui_editor(
        params.editor_state.clone(),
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
