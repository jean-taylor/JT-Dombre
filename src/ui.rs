
use nih_plug::prelude::*;
use nih_plug_egui::{create_egui_editor, egui};
use std::sync::Arc;
use arc_swap::ArcSwapOption;

use crate::filter::{FilterMode, FILTER_MODE_COUNT};
use crate::oscillator::{Waveform, WAVEFORM_COUNT};
use crate::modulator::ModDestination;
use crate::parameters::{HybridSynthParams, MaxPolyphony};
use crate::sampler::{SampleInstrument, SamplerMonitor, SamplerTask};
use crate::ui_layout::{
    ControlSlot, GridCell, LowerBay, ModuleBlueprint, ModuleGeometry,
    MODULE_GRID_HEIGHT, MODULE_HEADER_HEIGHT, MODULE_HEIGHT, MODULE_WIDTH,
    UPPER_CELL_COUNT,
};
use crate::OSCILLATOR_COUNT;

const UI_SCALE: f32 = 0.75;

fn s(value: f32) -> f32 {
    value * UI_SCALE
}

fn sm(value: i8) -> i8 {
    (value as f32 * UI_SCALE).round() as i8
}

struct EditorState {
    drag_start_index: [usize; OSCILLATOR_COUNT],
    drag_start_pointer: [egui::Pos2; OSCILLATOR_COUNT],
    drag_start_angle: [f32; OSCILLATOR_COUNT],
    drag_mode: [u8; OSCILLATOR_COUNT],
    drag_active: [bool; OSCILLATOR_COUNT],

    // 20 oscillator knobs, 12 modulation knobs, 4 pulse-width controls,
    // 3 filter controls per oscillator, 3 global, 12 FX, and 4 sampler controls.
    knob_start_value: [f32; 128],
    knob_start_pointer: [egui::Pos2; 128],
    knob_active: [bool; 128],
    skin_index: usize,
    selected_sampler_zone: usize,
    pending_sampler_loop_start: Option<f32>,
    sampler_loop_drag_mode: u8,
    sampler_loop_drag_pointer_start: f32,
    sampler_loop_drag_start: f32,
    sampler_loop_drag_end: f32,
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            drag_start_index: [0; OSCILLATOR_COUNT],
            drag_start_pointer: [egui::Pos2::ZERO; OSCILLATOR_COUNT],
            drag_start_angle: [0.0; OSCILLATOR_COUNT],
            drag_mode: [0; OSCILLATOR_COUNT],
            drag_active: [false; OSCILLATOR_COUNT],
            knob_start_value: [0.0; 128],
            knob_start_pointer: [egui::Pos2::ZERO; 128],
            knob_active: [false; 128],
            skin_index: 0,
            selected_sampler_zone: 0,
            pending_sampler_loop_start: None,
            sampler_loop_drag_mode: 0,
            sampler_loop_drag_pointer_start: 0.0,
            sampler_loop_drag_start: 0.0,
            sampler_loop_drag_end: 100.0,
        }
    }
}

pub fn create_editor(
    params: Arc<HybridSynthParams>,
    async_executor: AsyncExecutor<crate::HybridSynth>,
    sample: Arc<ArcSwapOption<SampleInstrument>>,
    sampler_monitor: Arc<SamplerMonitor>,
) -> Option<Box<dyn Editor>> {
    let skins = crate::ui_theme::load_external_skins();

    create_egui_editor(
        params.editor_state.clone(),
        EditorState::default(),
        |egui_ctx, _| {
            // Register bundled fonts once when the editor opens. Font bytes are
            // decoded by build.rs and embedded in the plugin binary.
            let mut definitions = egui::FontDefinitions::default();
            let bundled = [
                ("Roboto", include_bytes!(concat!(env!("OUT_DIR"), "/roboto.ttf")).as_slice()),
                ("Oswald", include_bytes!(concat!(env!("OUT_DIR"), "/oswald.ttf")).as_slice()),
                ("Orbitron", include_bytes!(concat!(env!("OUT_DIR"), "/orbitron.ttf")).as_slice()),
                ("Rajdhani", include_bytes!(concat!(env!("OUT_DIR"), "/rajdhani.ttf")).as_slice()),
                ("IBM Plex Mono", include_bytes!(concat!(env!("OUT_DIR"), "/ibm-plex-mono.ttf")).as_slice()),
                ("Audiowide", include_bytes!(concat!(env!("OUT_DIR"), "/audiowide.ttf")).as_slice()),
                ("Chakra Petch", include_bytes!(concat!(env!("OUT_DIR"), "/chakra-petch.ttf")).as_slice()),
                ("Exo 2", include_bytes!(concat!(env!("OUT_DIR"), "/exo2.ttf")).as_slice()),
                ("Share Tech Mono", include_bytes!(concat!(env!("OUT_DIR"), "/share-tech-mono.ttf")).as_slice()),
                ("Barlow Condensed", include_bytes!(concat!(env!("OUT_DIR"), "/barlow-condensed.ttf")).as_slice()),
                ("Silkscreen", include_bytes!(concat!(env!("OUT_DIR"), "/silkscreen.ttf")).as_slice()),
            ];
            for (name, bytes) in bundled {
                definitions.font_data.insert(
                    name.to_string(),
                    Arc::new(egui::FontData::from_static(bytes)),
                );
                definitions.families.insert(
                    egui::FontFamily::Name(Arc::from(name)),
                    vec![name.to_string()],
                );
            }
            egui_ctx.set_fonts(definitions);
        },
        move |egui_ctx, setter, state| {
            // Skin selection changes only egui appearance. The module
            // renderers, geometry, controls and parameter bindings stay intact.
            let skin_entry = &skins[state.skin_index % skins.len()];
            let skin = &skin_entry.palette;
            let mut visuals = egui::Visuals::light();
            visuals.panel_fill = skin.panel;
            visuals.window_fill = skin.panel;
            visuals.extreme_bg_color = skin.module;
            visuals.faint_bg_color = skin.cell;
            visuals.override_text_color = Some(skin.ink);
            visuals.selection.bg_fill = skin.accent;
            visuals.widgets.noninteractive.bg_fill = skin.module;
            visuals.widgets.noninteractive.bg_stroke.color = skin.knob_edge;
            visuals.widgets.noninteractive.fg_stroke.color = skin.ink;
            visuals.widgets.inactive.bg_fill = skin.knob;
            visuals.widgets.inactive.bg_stroke.color = skin.knob_edge;
            visuals.widgets.inactive.fg_stroke.color = skin.ink;
            visuals.widgets.hovered.bg_fill = skin.accent;
            visuals.widgets.active.bg_fill = skin.accent;
            egui_ctx.set_visuals(visuals);

            let skin_font = skin_entry.font_family.clone();
            egui_ctx.style_mut(|style| {
                for font_id in style.text_styles.values_mut() {
                    font_id.family = skin_font.clone();
                }
            });

            egui::CentralPanel::default()
                .frame(
                    egui::Frame::default()
                        .fill(skin.panel)
                        .inner_margin(egui::Margin::same(sm(6))),
                )
                .show(egui_ctx, |ui| {
                    ui.spacing_mut().item_spacing =
                        egui::vec2(s(8.0), s(3.0));
                    ui.spacing_mut().button_padding =
                        egui::vec2(s(8.0), s(4.0));
                    ui.spacing_mut().interact_size =
                        egui::vec2(s(40.0), s(18.0));

                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new("DOMBRÉ")
                                .size(s(20.0))
                                .strong()
                                .color(ui.visuals().text_color()),
                        );
                        ui.label(
                            egui::RichText::new("by JT")
                                .size(s(9.0))
                                .color(ui.visuals().text_color()),
                        );

                        let current_skin = &skin_entry.name;
                        let skin_label = format!("SKIN: {}  ›", current_skin);
                        if hardware_button(
                            ui, &skin_label,
                            ui.style().text_styles[&egui::TextStyle::Button].size,
                            None, egui::Vec2::ZERO, false, true, true,
                            Some((skin.cell, skin.accent, skin.ink, skin.cell_edge)),
                        ) {
                            state.skin_index = (state.skin_index + 1) % skins.len();
                        }
                    });

                    ui.add_space(s(3.0));
                    dark_separator(ui);
                    ui.add_space(s(4.0));

                    let oscillators = [
                        (
                            &params.osc1_enabled,
                            &params.osc1_waveform,
                            &params.osc1_pulse_width,
                            &params.osc1_level,
                            &params.osc1_pan,
                            &params.osc1_detune,
                            &params.osc1_phase,
                            &params.osc1_octave,
                            &params.osc1_mod_source,
                            &params.osc1_mod_rate,
                            &params.osc1_mod_amount,
                            &params.osc1_mod_destination,
                        ),
                        (
                            &params.osc2_enabled,
                            &params.osc2_waveform,
                            &params.osc2_pulse_width,
                            &params.osc2_level,
                            &params.osc2_pan,
                            &params.osc2_detune,
                            &params.osc2_phase,
                            &params.osc2_octave,
                            &params.osc2_mod_source,
                            &params.osc2_mod_rate,
                            &params.osc2_mod_amount,
                            &params.osc2_mod_destination,
                        ),
                        (
                            &params.osc3_enabled,
                            &params.osc3_waveform,
                            &params.osc3_pulse_width,
                            &params.osc3_level,
                            &params.osc3_pan,
                            &params.osc3_detune,
                            &params.osc3_phase,
                            &params.osc3_octave,
                            &params.osc3_mod_source,
                            &params.osc3_mod_rate,
                            &params.osc3_mod_amount,
                            &params.osc3_mod_destination,
                        ),
                        (
                            &params.osc4_enabled,
                            &params.osc4_waveform,
                            &params.osc4_pulse_width,
                            &params.osc4_level,
                            &params.osc4_pan,
                            &params.osc4_detune,
                            &params.osc4_phase,
                            &params.osc4_octave,
                            &params.osc4_mod_source,
                            &params.osc4_mod_rate,
                            &params.osc4_mod_amount,
                            &params.osc4_mod_destination,
                        ),
                    ];

                    egui::ScrollArea::both()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            // Seven fixed two-column rows form the complete rack.
                            // The three upper rows use the full-size module footprint;
                            // the four processor/monitoring rows use the compact footprint.
                            let module_width = MODULE_WIDTH;
                            let module_height = s(MODULE_HEIGHT);
                            let module_gap = s(8.0);
                            let compact_height = s(172.0);
                            let row_gap = module_gap;
                            let content_width = module_width * 2.0 + module_gap;
                            let full_row_height = module_height;
                            let compact_rows_height = compact_height * 4.0 + row_gap * 3.0;
                            let content_height =
                                full_row_height * 3.0 + row_gap * 3.0
                                + compact_rows_height;
                            let content_size = egui::vec2(content_width, content_height);

                            ui.set_min_width(content_size.x);
                            let (content, _) =
                                ui.allocate_exact_size(content_size, egui::Sense::hover());

                            let left_x = content.left();
                            let right_x = content.left() + module_width + module_gap;
                            let row_y = |index: usize| {
                                if index < 3 {
                                    content.top() + index as f32 * (full_row_height + row_gap)
                                } else {
                                    content.top() + 3.0 * (full_row_height + row_gap)
                                        + (index - 3) as f32 * (compact_height + row_gap)
                                }
                            };
                            let full_rect = |x: f32, y: f32| {
                                egui::Rect::from_min_size(
                                    egui::pos2(x, y),
                                    egui::vec2(module_width, module_height),
                                )
                            };
                            let compact_rect = |x: f32, y: f32| {
                                egui::Rect::from_min_size(
                                    egui::pos2(x, y),
                                    egui::vec2(module_width, compact_height),
                                )
                            };

                            // Rows 1-2: four oscillators.
                            for index in 0..OSCILLATOR_COUNT {
                                let column_x = if index % 2 == 0 { left_x } else { right_x };
                                let bounds = full_rect(column_x, row_y(index / 2));
                                let (enabled, w, pw, l, p, d, ph, oct, src, rate, amount, dest) =
                                    oscillators[index];
                                let oscillator_skin = skin_entry.palette_for(&format!("OSC{}", index + 1));
                                themed_scope(ui, oscillator_skin, |ui| {
                                    oscillator_section(
                                        ui, bounds, index, enabled, w, pw, l, p, d, ph, oct, src, rate,
                                        amount, dest, params.as_ref(), &oscillator_skin, setter, state,
                                    );
                                });
                            }

                            // Row 3: Explorer and Sampler.
                            let explorer_rect = full_rect(left_x, row_y(2));
                            let sampler_rect = full_rect(right_x, row_y(2));
                            themed_scope(ui, skin_entry.palette_for("Explorer"), |ui| {
                                explorer_module(ui, explorer_rect, &skin_entry.palette_for("Explorer"));
                            });
                            themed_scope(ui, skin_entry.palette_for("Sampler"), |ui| {
                                sampler_module(
                                    ui, sampler_rect, params.as_ref(), setter, state,
                                    &async_executor, &sample, &sampler_monitor, &skin_entry.palette_for("Sampler"),
                                );
                            });

                            // Row 4: pre-FX processing and its independent monitor.
                            let pre_fx_rect = compact_rect(left_x, row_y(3));
                            let pre_fx_monitor_rect = compact_rect(right_x, row_y(3));
                            themed_scope(ui, skin_entry.palette_for("PreFX"), |ui| global_section(ui, pre_fx_rect, params.as_ref(), setter, state));
                            themed_scope(ui, skin_entry.palette_for("PreFXMonitoring"), |ui| monitoring_module(ui, pre_fx_monitor_rect, "PRE FX MONITORING"));

                            // Row 5: saturation and compression.
                            let saturation_rect = compact_rect(left_x, row_y(4));
                            let compressor_rect = compact_rect(right_x, row_y(4));
                            themed_scope(ui, skin_entry.palette_for("Saturation"), |ui| saturation_section(ui, saturation_rect, params.as_ref(), setter, state));
                            themed_scope(ui, skin_entry.palette_for("Compressor"), |ui| compressor_section(ui, compressor_rect, params.as_ref(), setter, state));

                            // Row 6: delay and reverb.
                            let delay_rect = compact_rect(left_x, row_y(5));
                            let reverb_rect = compact_rect(right_x, row_y(5));
                            themed_scope(ui, skin_entry.palette_for("Delay"), |ui| delay_section(ui, delay_rect, params.as_ref(), setter, state));
                            themed_scope(ui, skin_entry.palette_for("Reverb"), |ui| reverb_section(ui, reverb_rect, params.as_ref(), setter, state));

                            // Row 7: master output and its independent monitor.
                            let master_out_rect = compact_rect(left_x, row_y(6));
                            let master_monitor_rect = compact_rect(right_x, row_y(6));
                            themed_scope(ui, skin_entry.palette_for("MasterOut"), |ui| master_out_section(ui, master_out_rect, params.as_ref(), setter, state));
                            themed_scope(ui, skin_entry.palette_for("MasterOutMonitoring"), |ui| monitoring_module(ui, master_monitor_rect, "MASTER OUT MONITORING"));
                        });
                });
        },
    )
}


fn themed_scope<R>(
    ui: &mut egui::Ui,
    palette: crate::ui_theme::SkinPalette,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    ui.scope(|ui| {
        let mut style = (**ui.style()).clone();
        let visuals = &mut style.visuals;
        visuals.panel_fill = palette.panel;
        visuals.window_fill = palette.panel;
        visuals.extreme_bg_color = palette.module;
        visuals.faint_bg_color = palette.cell;
        visuals.override_text_color = Some(palette.ink);
        visuals.selection.bg_fill = palette.accent;
        visuals.widgets.noninteractive.bg_fill = palette.module;
        visuals.widgets.noninteractive.bg_stroke.color = palette.knob_edge;
        visuals.widgets.noninteractive.fg_stroke.color = palette.ink;
        visuals.widgets.inactive.bg_fill = palette.knob;
        visuals.widgets.inactive.bg_stroke.color = palette.knob_edge;
        visuals.widgets.inactive.fg_stroke.color = palette.ink;
        visuals.widgets.hovered.bg_fill = palette.accent;
        visuals.widgets.active.bg_fill = palette.accent;
        ui.set_style(style);
        add(ui)
    }).inner
}

fn skin_header_font_id(ui: &egui::Ui, size: f32) -> egui::FontId {
    let family = ui.style()
        .text_styles
        .get(&egui::TextStyle::Body)
        .map(|font| font.family.clone())
        .unwrap_or(egui::FontFamily::Proportional);
    egui::FontId::new(size, family)
}

fn dark_separator(ui: &mut egui::Ui) {
    let rect = ui.available_rect_before_wrap();
    let y = rect.min.y + s(1.0);

    ui.painter().line_segment(
        [
            egui::pos2(rect.min.x, y),
            egui::pos2(rect.max.x, y),
        ],
        egui::Stroke::new(s(1.0), ui.visuals().widgets.noninteractive.bg_stroke.color),
    );

    ui.add_space(s(2.0));
}

fn oscillator_section(
    ui: &mut egui::Ui,
    bounds: egui::Rect,
    index: usize,
    enabled: &BoolParam,
    waveform: &EnumParam<Waveform>,
    pulse_width: &FloatParam,
    level: &FloatParam,
    pan: &FloatParam,
    detune: &FloatParam,
    phase: &FloatParam,
    octave: &FloatParam,
    mod_source: &FloatParam,
    mod_rate: &FloatParam,
    mod_amount: &FloatParam,
    mod_destination: &EnumParam<ModDestination>,
    params: &HybridSynthParams,
    screen_skin: &crate::ui_theme::SkinPalette,
    setter: &ParamSetter,
    state: &mut EditorState,
) {
    // All four oscillators share the same control map and waveform screen.
    // None entries are intentional holes reserved for future controls.
    let blueprint = ModuleBlueprint::new(
        [
            // Row 1: level, waveform display (cells 2-4), pan.
            Some(ControlSlot::Level),
            None, None, None,
            Some(ControlSlot::Pan),
            // Row 2: pitch controls, with phase in the third cell.
            Some(ControlSlot::Detune),
            Some(ControlSlot::Octave),
            Some(ControlSlot::Phase),
            Some(ControlSlot::PulseWidth),
            None,
            // Row 3: all filter controls share one row.
            Some(ControlSlot::FilterControls),
            Some(ControlSlot::FilterCutoff),
            Some(ControlSlot::FilterResonance),
            Some(ControlSlot::FilterMix),
            None,
            // Row 4: modulation controls grouped together.
            Some(ControlSlot::ModSource),
            Some(ControlSlot::ModRate),
            Some(ControlSlot::ModAmount),
            Some(ControlSlot::ModDestination),
            None,
        ],
        [
            LowerBay::EnvelopeOne,
            LowerBay::FilterAdsr,
            LowerBay::FourBandEq,
        ],
    );

    // The caller supplies this module's exact rectangle. All drawing and
    // controls are positioned inside it; this renderer never advances the
    // parent's layout cursor.
    ui.painter().rect_filled(bounds, s(3.0), ui.visuals().widgets.noninteractive.bg_fill);
    ui.painter().rect_stroke(
        bounds,
        s(3.0),
        egui::Stroke::new(s(1.0), ui.visuals().widgets.noninteractive.bg_stroke.color),
        egui::StrokeKind::Inside,
    );

    let geometry = ModuleGeometry {
        bounds,
        header_height: s(MODULE_HEADER_HEIGHT),
        upper_height: s(MODULE_GRID_HEIGHT),
        inner_gap: s(6.0),
        cell_gap: egui::vec2(s(1.0), s(1.0)),
    };

    let header_rect = egui::Rect::from_min_size(
        egui::pos2(bounds.left() + s(8.0), bounds.top() + s(3.0)),
        egui::vec2((bounds.width() - s(16.0)).max(0.0), s(18.0)),
    );
    ui.painter().text(
        header_rect.left_center(),
        egui::Align2::LEFT_CENTER,
        format!("OSC {}", index + 1),
        skin_header_font_id(ui, s(11.0)),
        ui.visuals().text_color(),
    );
    let osc_enabled = enabled.value();
    let enable_button_rect = egui::Rect::from_min_size(
        egui::pos2(header_rect.right() - s(34.0), header_rect.top() + s(1.0)),
        egui::vec2(s(32.0), s(16.0)),
    );
    if hardware_button_at(
        ui, enable_button_rect, if osc_enabled { "ON" } else { "OFF" },
        s(8.0), egui::Vec2::ZERO, osc_enabled, false, true,
        ("osc-enable", index),
    ) {
        setter.begin_set_parameter(enabled);
        setter.set_parameter(enabled, !osc_enabled);
        setter.end_set_parameter(enabled);
    }

    let (filter_enabled, filter_mode, filter_cutoff, filter_resonance, filter_mix) = match index {
        0 => (&params.osc1_filter_enabled, &params.osc1_filter_mode, &params.osc1_filter_cutoff, &params.osc1_filter_resonance, &params.osc1_filter_mix),
        1 => (&params.osc2_filter_enabled, &params.osc2_filter_mode, &params.osc2_filter_cutoff, &params.osc2_filter_resonance, &params.osc2_filter_mix),
        2 => (&params.osc3_filter_enabled, &params.osc3_filter_mode, &params.osc3_filter_cutoff, &params.osc3_filter_resonance, &params.osc3_filter_mix),
        _ => (&params.osc4_filter_enabled, &params.osc4_filter_mode, &params.osc4_filter_cutoff, &params.osc4_filter_resonance, &params.osc4_filter_mix),
    };

    let base = index * 4;
    let waveform_screen_bounds = geometry
        .upper_cell(GridCell { row: 0, column: 1 })
        .expect("waveform screen start")
        .union(
            geometry
                .upper_cell(GridCell { row: 0, column: 3 })
                .expect("waveform screen end"),
        );

    for cell_index in 0..UPPER_CELL_COUNT {
        // The three-cell waveform screen replaces cells 2, 3 and 4 on every OSC.
        if (1..=3).contains(&cell_index) {
            continue;
        }

        let cell = GridCell::from_index(cell_index).expect("valid blueprint cell");
        let rect = geometry.upper_cell(cell).expect("valid upper cell");
        let slot = blueprint.control_at(cell);

        // Every slot gets a visible, fixed rectangle, even when it is empty.
        ui.painter().rect_filled(
            rect,
            s(1.5),
            ui.visuals().faint_bg_color,
        );
        ui.painter().rect_stroke(
            rect,
            s(1.5),
            egui::Stroke::new(s(0.5), ui.visuals().widgets.noninteractive.bg_stroke.color),
        egui::StrokeKind::Inside,
        );

        if let Some(slot) = slot {
            ui.allocate_ui_at_rect(rect.shrink(s(1.0)), |cell_ui| {
                cell_ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                match slot {
                    ControlSlot::Level => float_knob(
                        cell_ui, level, setter, state, base,
                        "LEVEL", 0.0, 1.0,
                        if index == 0 { 1.0 } else { 0.0 },
                        "%", "0  50  100", 100.0,
                    ),
                    ControlSlot::Waveform => {
                        cell_ui.vertical_centered(|cell_ui| {
                            cell_ui.label(
                                egui::RichText::new("WAVE")
                                    .strong().size(s(7.5)).color(cell_ui.visuals().text_color()),
                            );
                            if index == 0 {
                                waveform_cycle_selector(cell_ui, waveform, setter);
                            } else {
                                waveform_knob(cell_ui, waveform, setter, state, index);
                                cell_ui.label(
                                    egui::RichText::new(waveform.value().label())
                                        .size(s(6.0)).color(cell_ui.visuals().text_color()),
                                );
                            }
                        });
                    }
                    ControlSlot::Pan => float_knob(
                        cell_ui, pan, setter, state, base + 1,
                        "PAN", -100.0, 100.0, 0.0,
                        "%", "L  C  R", 1.0,
                    ),
                    ControlSlot::Detune => float_knob(
                        cell_ui, detune, setter, state, base + 2,
                        "DETUNE", -100.0, 100.0, 0.0,
                        "ct", "-100  0  +100", 1.0,
                    ),
                    ControlSlot::Phase => float_knob(
                        cell_ui, phase, setter, state, base + 3,
                        "PHASE", 0.0, 360.0, 0.0,
                        "°", "0  180  360", 1.0,
                    ),
                    ControlSlot::Octave => float_knob(                        cell_ui, octave, setter, state, 34 + index,
                        "OCT", -4.0, 4.0, 0.0,                        " oct", "-4  0  +4", 1.0,
                    ),
                    ControlSlot::ModSource => float_knob(
                        cell_ui, mod_source, setter, state, 38 + index * 3,
                        "SOURCE", 0.0, 1.0, 0.0,
                        "", "0  .5  1", 1.0,
                    ),
                    ControlSlot::ModRate => float_knob(
                        cell_ui, mod_rate, setter, state, 39 + index * 3,
                        "RATE", 0.05, 20.0, 1.0,
                        " Hz", ".05  1  20", 1.0,
                    ),
                    ControlSlot::ModAmount => float_knob(
                        cell_ui, mod_amount, setter, state, 40 + index * 3,
                        "AMOUNT", 0.0, 1.0, 0.0,
                        "%", "0  50  100", 100.0,
                    ),
                    ControlSlot::ModDestination => destination_knob(
                        cell_ui, mod_destination, setter, state, index,
                    ),
                    ControlSlot::PulseWidth => float_knob(
                        cell_ui, pulse_width, setter, state, 50 + index,
                        "PULSE WIDTH", 5.0, 95.0, 50.0, "%",
                        "5  50  95", 1.0,
                    ),
                    ControlSlot::FilterControls => filter_controls_cell(cell_ui, filter_enabled, filter_mode, setter, index),
                    ControlSlot::FilterCutoff => float_knob(
                        cell_ui, filter_cutoff, setter, state, 54 + index * 3,
                        "FREQUENCY", 20.0, 20_000.0, 12_000.0,
                        " Hz", "20  1k  20k", 1.0,
                    ),
                    ControlSlot::FilterResonance => float_knob(
                        cell_ui, filter_resonance, setter, state, 55 + index * 3,
                        "RESONANCE", 0.5, 12.0, 0.707,
                        " Q", ".5  6  12", 1.0,
                    ),
                    ControlSlot::FilterMix => float_knob(
                        cell_ui, filter_mix, setter, state, 56 + index * 3,
                        "WET / DRY", 0.0, 100.0, 100.0,
                        " %", "0  50  100", 1.0,
                    ),
                    _ => {}
                }
            });
        }
    }

    // Render this oscillator's waveform display after the surrounding grid cells.
    oscillator_waveform_screen(
            ui,
            waveform_screen_bounds,
            index,
            waveform,
            pulse_width,
            phase,
            octave,
            detune,
            mod_source,
            mod_rate,
            mod_amount,
            mod_destination,
            setter,
            screen_skin,
        );

    // The center bay now hosts the filter ADSR; the right-hand EQ bay keeps
    // its original position and renderer.
    for zone in 0..3 {
        if let Some(rect) = geometry.lower_zone(zone) {
            ui.painter().rect_filled(
                rect,
                s(1.5),
                ui.visuals().faint_bg_color,
            );
            ui.painter().rect_stroke(
                rect,
                s(1.5),
                egui::Stroke::new(s(0.5), ui.visuals().widgets.noninteractive.bg_stroke.color),
            egui::StrokeKind::Inside,
            );

            let label = match blueprint.lower_at(zone) {
                Some(LowerBay::EnvelopeOne) => "ADSR 1",
                Some(LowerBay::FilterAdsr) => "FILTER ADSR",
                Some(LowerBay::FourBandEq) => "4-BAND EQ",
                Some(LowerBay::VerticalControls) => "CONTROLS",
                Some(LowerBay::Reserved) | None => "RESERVED",
            };

            if zone == 0 {
                let adsr = match index {
                    0 => AmplitudeAdsrBay { enabled: Some(&params.osc1_amp_env_enabled), attack: &params.osc1_amp_env_attack, decay: &params.osc1_amp_env_decay, sustain: &params.osc1_amp_env_sustain, release: &params.osc1_amp_env_release, id: "osc1" },
                    1 => AmplitudeAdsrBay { enabled: Some(&params.osc2_amp_env_enabled), attack: &params.osc2_amp_env_attack, decay: &params.osc2_amp_env_decay, sustain: &params.osc2_amp_env_sustain, release: &params.osc2_amp_env_release, id: "osc2" },
                    2 => AmplitudeAdsrBay { enabled: Some(&params.osc3_amp_env_enabled), attack: &params.osc3_amp_env_attack, decay: &params.osc3_amp_env_decay, sustain: &params.osc3_amp_env_sustain, release: &params.osc3_amp_env_release, id: "osc3" },
                    _ => AmplitudeAdsrBay { enabled: Some(&params.osc4_amp_env_enabled), attack: &params.osc4_amp_env_attack, decay: &params.osc4_amp_env_decay, sustain: &params.osc4_amp_env_sustain, release: &params.osc4_amp_env_release, id: "osc4" },
                };
                amplitude_adsr_bay(ui, rect, adsr, setter);
            } else if zone == 1 {
                let adsr = match index {
                    0 => FilterAdsrBay { enabled: &params.osc1_filter_env_enabled, target_cutoff: &params.osc1_filter_env_target_cutoff, attack: &params.osc1_filter_env_attack, decay: &params.osc1_filter_env_decay, sustain: &params.osc1_filter_env_sustain, release: &params.osc1_filter_env_release, id: "osc1" },
                    1 => FilterAdsrBay { enabled: &params.osc2_filter_env_enabled, target_cutoff: &params.osc2_filter_env_target_cutoff, attack: &params.osc2_filter_env_attack, decay: &params.osc2_filter_env_decay, sustain: &params.osc2_filter_env_sustain, release: &params.osc2_filter_env_release, id: "osc2" },
                    2 => FilterAdsrBay { enabled: &params.osc3_filter_env_enabled, target_cutoff: &params.osc3_filter_env_target_cutoff, attack: &params.osc3_filter_env_attack, decay: &params.osc3_filter_env_decay, sustain: &params.osc3_filter_env_sustain, release: &params.osc3_filter_env_release, id: "osc3" },
                    _ => FilterAdsrBay { enabled: &params.osc4_filter_env_enabled, target_cutoff: &params.osc4_filter_env_target_cutoff, attack: &params.osc4_filter_env_attack, decay: &params.osc4_filter_env_decay, sustain: &params.osc4_filter_env_sustain, release: &params.osc4_filter_env_release, id: "osc4" },
                };
                filter_adsr_bay(ui, rect, adsr, setter);
            } else if zone == 2 {
                let eq = match index {
                    0 => EqBay { enabled: &params.osc1_eq_enabled, bands: [&params.osc1_eq_low, &params.osc1_eq_low_mid, &params.osc1_eq_high_mid, &params.osc1_eq_high], id: "osc1" },
                    1 => EqBay { enabled: &params.osc2_eq_enabled, bands: [&params.osc2_eq_low, &params.osc2_eq_low_mid, &params.osc2_eq_high_mid, &params.osc2_eq_high], id: "osc2" },
                    2 => EqBay { enabled: &params.osc3_eq_enabled, bands: [&params.osc3_eq_low, &params.osc3_eq_low_mid, &params.osc3_eq_high_mid, &params.osc3_eq_high], id: "osc3" },
                    _ => EqBay { enabled: &params.osc4_eq_enabled, bands: [&params.osc4_eq_low, &params.osc4_eq_low_mid, &params.osc4_eq_high_mid, &params.osc4_eq_high], id: "osc4" },
                };
                four_band_eq_bay(ui, rect, eq, setter);
            } else {
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    label,
                    skin_header_font_id(ui, s(8.0)),
                    ui.visuals().text_color(),
                );
            }
        }
    }
}

#[derive(Clone, Copy)]
struct FilterAdsrBay<'a> {
    enabled: &'a BoolParam,
    target_cutoff: &'a BoolParam,
    attack: &'a FloatParam,
    decay: &'a FloatParam,
    sustain: &'a FloatParam,
    release: &'a FloatParam,
    id: &'static str,
}

fn filter_adsr_bay(ui: &mut egui::Ui, rect: egui::Rect, adsr: FilterAdsrBay<'_>, setter: &ParamSetter) {
    let enabled = adsr.enabled.value();
    let target_cutoff = adsr.target_cutoff.value();
    let header = egui::Rect::from_min_size(
        rect.min + egui::vec2(s(2.0), s(2.0)),
        egui::vec2((rect.width() - s(4.0)).max(0.0), s(12.0)),
    );
    ui.painter().text(
        header.left_center(), egui::Align2::LEFT_CENTER, "FILTER ADSR",
        skin_header_font_id(ui, s(5.8)), ui.visuals().text_color(),
    );

    // Keep the envelope ON/OFF switch at the same top-right position
    // and footprint as the four-band EQ's bypass switch.
    let button_size = egui::vec2(s(19.0), s(12.0));
    let enabled_rect = egui::Rect::from_min_size(
        egui::pos2(header.right() - button_size.x, header.center().y - button_size.y * 0.5),
        button_size,
    );
    if hardware_button_at(
        ui, enabled_rect, if enabled { "ON" } else { "OFF" }, s(5.0),
        egui::vec2(s(2.0), s(2.0)), enabled, false, true,
        ("filter-adsr-enable", adsr.id),
    ) {
        setter.begin_set_parameter(adsr.enabled);
        setter.set_parameter(adsr.enabled, !enabled);
        setter.end_set_parameter(adsr.enabled);
    }
    let target_rect = egui::Rect::from_min_size(
        egui::pos2(enabled_rect.left() - s(20.0), enabled_rect.top()),
        button_size,
    );
    if hardware_button_at(
        ui, target_rect, if target_cutoff { "CUT" } else { "D/W" }, s(4.8),
        egui::vec2(s(2.0), s(2.0)), target_cutoff, false, true,
        ("filter-adsr-target", adsr.id),
    ) {
        setter.begin_set_parameter(adsr.target_cutoff);
        setter.set_parameter(adsr.target_cutoff, !target_cutoff);
        setter.end_set_parameter(adsr.target_cutoff);
    }

    let controls = [
        (adsr.attack, "A", 5000.0, "ms"),
        (adsr.decay, "D", 5000.0, "ms"),
        (adsr.sustain, "S", 100.0, "%"),
        (adsr.release, "R", 1500.0, "ms"),
    ];
    let content_top = rect.top() + s(15.0);
    let content_height = (rect.bottom() - content_top - s(1.0)).max(s(10.0));
    let band_width = (rect.width() - s(8.0)) / 4.0;
    for (index, (param, label, maximum, unit)) in controls.iter().enumerate() {
        let param = *param;
        let label = *label;
        let maximum = *maximum;
        let unit = *unit;
        let band_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left() + s(4.0) + index as f32 * band_width, content_top),
            egui::vec2(band_width, content_height),
        );
        ui.allocate_ui_at_rect(band_rect, |band_ui| {
            band_ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
            let center_x = band_rect.center().x;
            let rail_top = band_rect.top() + s(3.0);
            let rail_bottom = band_rect.bottom() - s(10.0);
            let rail_height = (rail_bottom - rail_top).max(s(6.0));
            let rail = egui::Rect::from_min_max(
                egui::pos2(center_x - s(1.0), rail_top),
                egui::pos2(center_x + s(1.0), rail_bottom),
            );
            let painter = band_ui.painter();
            let text = band_ui.visuals().text_color();
            let edge = band_ui.visuals().widgets.noninteractive.bg_stroke.color;
            let face = band_ui.visuals().widgets.inactive.bg_fill;
            painter.text(
                egui::pos2(center_x, band_rect.top()), egui::Align2::CENTER_TOP,
                label, skin_header_font_id(band_ui, s(5.5)), text,
            );
            painter.rect_filled(rail, s(1.0), band_ui.visuals().faint_bg_color);
            painter.rect_stroke(rail, s(1.0), egui::Stroke::new(s(0.6), edge), egui::StrokeKind::Inside);
            // Time controls use a power curve so the useful short-time range
            // gets more physical fader travel. Sustain remains linear.
            // The filter release has a hidden 2 ms DSP safety floor.
            // Keep the visual scale starting at 0 ms, matching the AMP ADSRs.
            let minimum = if index == 3 { 2.0 } else { 0.0 };
            let logical_value = ((param.value() - minimum) / (maximum - minimum))
                .clamp(0.0, 1.0) * maximum;
            let normalized = if index == 2 {
                (logical_value / maximum).clamp(0.0, 1.0)
            } else {
                (logical_value / maximum).clamp(0.0, 1.0).powf(1.0 / 2.5)
            };
            let handle_center = egui::pos2(center_x, rail_bottom - normalized * rail_height);
            let handle = egui::Rect::from_center_size(handle_center, egui::vec2((band_width - s(3.0)).max(s(6.0)), s(5.0)));
            painter.rect_filled(handle.translate(egui::vec2(s(1.0), s(1.0))), s(1.0), egui::Color32::from_gray(95));
            painter.rect_filled(handle, s(1.0), face);
            painter.rect_stroke(handle, s(1.0), egui::Stroke::new(s(0.8), edge), egui::StrokeKind::Inside);
            let shown = format!("{:.0}", logical_value);
            painter.text(
                egui::pos2(center_x, band_rect.bottom() - s(5.0)),
                egui::Align2::CENTER_CENTER, shown, skin_header_font_id(band_ui, s(5.0)), text,
            );
            let hit = egui::Rect::from_min_max(
                egui::pos2(band_rect.left(), rail_top),
                egui::pos2(band_rect.right(), rail_bottom),
            );
            let response = band_ui.interact(hit, band_ui.id().with(("filter-adsr-fader", adsr.id, index)), egui::Sense::click_and_drag());
            let from_pointer = |y: f32| {
                let position = ((rail_bottom - y) / rail_height).clamp(0.0, 1.0);
                if index == 2 {
                    position * maximum
                } else {
                    minimum + position.powf(2.5) * (maximum - minimum)
                }
            };
            if response.drag_started_by(egui::PointerButton::Primary) {
                if let Some(pointer) = response.interact_pointer_pos() {
                    setter.begin_set_parameter(param);
                    setter.set_parameter(param, from_pointer(pointer.y));
                }
            }
            if response.dragged_by(egui::PointerButton::Primary) {
                if let Some(pointer) = response.interact_pointer_pos() {
                    setter.set_parameter(param, from_pointer(pointer.y));
                }
            }
            if response.drag_stopped_by(egui::PointerButton::Primary) {
                setter.end_set_parameter(param);
            }
            response.on_hover_text(format!("{}: 0–{} {}", label, maximum, unit));
        });
    }
}


/// Four bipolar velocity faders for the Global module's ADSR 2 bay.
fn velocity_bay(ui: &mut egui::Ui, rect: egui::Rect, params: [&FloatParam; 4], setter: &ParamSetter) {
    let header = egui::Rect::from_min_size(
        rect.min + egui::vec2(s(2.0), s(2.0)),
        egui::vec2((rect.width() - s(4.0)).max(0.0), s(12.0)),
    );
    ui.painter().text(
        header.left_center(), egui::Align2::LEFT_CENTER, "VELOCITY",
        skin_header_font_id(ui, s(5.8)), ui.visuals().text_color(),
    );
    let labels = ["FILTER", "AMP ATT", "FILTER A", "FILTER D"];
    let content_top = rect.top() + s(15.0);
    let content_height = (rect.bottom() - content_top - s(1.0)).max(s(10.0));
    let band_width = (rect.width() - s(8.0)) / 4.0;
    for (index, param) in params.iter().enumerate() {
        let param = *param;
        let band_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left() + s(4.0) + index as f32 * band_width, content_top),
            egui::vec2(band_width, content_height),
        );
        ui.allocate_ui_at_rect(band_rect, |band_ui| {
            band_ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
            let center_x = band_rect.center().x;
            let rail_top = band_rect.top() + s(10.0);
            let rail_bottom = band_rect.bottom() - s(10.0);
            let rail_height = (rail_bottom - rail_top).max(s(6.0));
            let rail = egui::Rect::from_min_max(
                egui::pos2(center_x - s(1.0), rail_top),
                egui::pos2(center_x + s(1.0), rail_bottom),
            );
            let painter = band_ui.painter();
            let text = band_ui.visuals().text_color();
            let edge = band_ui.visuals().widgets.noninteractive.bg_stroke.color;
            let face = band_ui.visuals().widgets.inactive.bg_fill;
            painter.text(egui::pos2(center_x, band_rect.top()), egui::Align2::CENTER_TOP,
                labels[index], skin_header_font_id(band_ui, s(5.0)), text);
            painter.rect_filled(rail, s(1.0), band_ui.visuals().faint_bg_color);
            painter.rect_stroke(rail, s(1.0), egui::Stroke::new(s(0.6), edge), egui::StrokeKind::Inside);
            let zero_y = egui::lerp(rail_top..=rail_bottom, 0.5);
            painter.line_segment([egui::pos2(center_x - s(3.0), zero_y), egui::pos2(center_x + s(3.0), zero_y)],
                egui::Stroke::new(s(0.8), text));
            let value = param.value().clamp(-100.0, 100.0);
            let normalized = (100.0 - value) * 0.005;
            let handle_center = egui::pos2(center_x, rail_top + normalized * rail_height);
            let handle = egui::Rect::from_center_size(handle_center, egui::vec2((band_width - s(3.0)).max(s(6.0)), s(5.0)));
            painter.rect_filled(handle.translate(egui::vec2(s(1.0), s(1.0))), s(1.0), egui::Color32::from_gray(95));
            painter.rect_filled(handle, s(1.0), face);
            painter.rect_stroke(handle, s(1.0), egui::Stroke::new(s(0.8), edge), egui::StrokeKind::Inside);
            painter.text(egui::pos2(center_x, band_rect.bottom() - s(4.0)), egui::Align2::CENTER_CENTER,
                format!("{value:.0}"), skin_header_font_id(band_ui, s(5.0)), text);
            let hit = egui::Rect::from_min_max(egui::pos2(band_rect.left(), rail_top), egui::pos2(band_rect.right(), rail_bottom));
            let response = band_ui.interact(hit, band_ui.id().with(("velocity-fader", index)), egui::Sense::click_and_drag());
            let from_pointer = |y: f32| {
                (100.0 - ((y - rail_top) / rail_height).clamp(0.0, 1.0) * 200.0).clamp(-100.0, 100.0)
            };
            if response.drag_started_by(egui::PointerButton::Primary) {
                if let Some(pointer) = response.interact_pointer_pos() {
                    setter.begin_set_parameter(param);
                    setter.set_parameter(param, from_pointer(pointer.y));
                }
            }
            if response.dragged_by(egui::PointerButton::Primary) {
                if let Some(pointer) = response.interact_pointer_pos() {
                    setter.set_parameter(param, from_pointer(pointer.y));
                }
            }
            if response.drag_stopped_by(egui::PointerButton::Primary) {
                setter.end_set_parameter(param);
            }
            response.on_hover_text(format!("{}: -100% to +100%; 0% disables velocity modulation", labels[index]));
        });
    }
}

#[derive(Clone, Copy)]
struct AmplitudeAdsrBay<'a> {
    enabled: Option<&'a BoolParam>,
    attack: &'a FloatParam,
    decay: &'a FloatParam,
    sustain: &'a FloatParam,
    release: &'a FloatParam,
    id: &'static str,
}

fn amplitude_adsr_bay(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    adsr: AmplitudeAdsrBay<'_>,
    setter: &ParamSetter,
) {
    let header = egui::Rect::from_min_size(
        rect.min + egui::vec2(s(2.0), s(2.0)),
        egui::vec2((rect.width() - s(4.0)).max(0.0), s(12.0)),
    );
    ui.painter().text(
        header.left_center(), egui::Align2::LEFT_CENTER,
        if adsr.enabled.is_some() { "AMP ADSR" } else { "AMP ADSR — ALWAYS ON" },
        skin_header_font_id(ui, s(5.8)), ui.visuals().text_color(),
    );
    if let Some(enabled_param) = adsr.enabled {
        let enabled = enabled_param.value();
        let button_size = egui::vec2(s(19.0), s(12.0));
        let enabled_rect = egui::Rect::from_min_size(
            egui::pos2(header.right() - button_size.x, header.center().y - button_size.y * 0.5),
            button_size,
        );
        if hardware_button_at(ui, enabled_rect, if enabled { "ON" } else { "OFF" }, s(5.0),
            egui::vec2(s(2.0), s(2.0)), enabled, false, true, ("amp-adsr-enable", adsr.id)) {
            setter.begin_set_parameter(enabled_param);
            setter.set_parameter(enabled_param, !enabled);
            setter.end_set_parameter(enabled_param);
        }
    }

    let controls = [
        (adsr.attack, "A", 5000.0, "ms"),
        (adsr.decay, "D", 5000.0, "ms"),
        (adsr.sustain, "S", 100.0, "%"),
        (adsr.release, "R", 5000.0, "ms"),
    ];
    let content_top = rect.top() + s(15.0);
    let content_height = (rect.bottom() - content_top - s(1.0)).max(s(10.0));
    let band_width = (rect.width() - s(8.0)) / 4.0;
    for (index, (param, label, maximum, unit)) in controls.iter().enumerate() {
        let param = *param;
        let label = *label;
        let maximum = *maximum;
        let unit = *unit;
        let band_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left() + s(4.0) + index as f32 * band_width, content_top),
            egui::vec2(band_width, content_height),
        );
        ui.allocate_ui_at_rect(band_rect, |band_ui| {
            band_ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
            let center_x = band_rect.center().x;
            let rail_top = band_rect.top() + s(3.0);
            let rail_bottom = band_rect.bottom() - s(10.0);
            let rail_height = (rail_bottom - rail_top).max(s(6.0));
            let rail = egui::Rect::from_min_max(
                egui::pos2(center_x - s(1.0), rail_top),
                egui::pos2(center_x + s(1.0), rail_bottom),
            );
            let painter = band_ui.painter();
            let text = band_ui.visuals().text_color();
            let edge = band_ui.visuals().widgets.noninteractive.bg_stroke.color;
            let face = band_ui.visuals().widgets.inactive.bg_fill;
            painter.text(
                egui::pos2(center_x, band_rect.top()), egui::Align2::CENTER_TOP,
                label, skin_header_font_id(band_ui, s(5.5)), text,
            );
            painter.rect_filled(rail, s(1.0), band_ui.visuals().faint_bg_color);
            painter.rect_stroke(rail, s(1.0), egui::Stroke::new(s(0.6), edge), egui::StrokeKind::Inside);
            // Display the protected 2 ms floor as the user's logical zero.
            // The DSP parameter remains >= 2 ms; only the UI scale is offset.
            let minimum = if index == 0 || index == 3 { 2.0 } else { 0.0 };
            let logical_value = ((param.value() - minimum) / (maximum - minimum)).clamp(0.0, 1.0) * maximum;
            let normalized = if index == 2 {
                (logical_value / maximum).clamp(0.0, 1.0)
            } else {
                (logical_value / maximum).clamp(0.0, 1.0).powf(1.0 / 2.5)
            };
            let handle_center = egui::pos2(center_x, rail_bottom - normalized * rail_height);
            let handle = egui::Rect::from_center_size(
                handle_center,
                egui::vec2((band_width - s(3.0)).max(s(6.0)), s(5.0)),
            );
            painter.rect_filled(handle.translate(egui::vec2(s(1.0), s(1.0))), s(1.0), egui::Color32::from_gray(95));
            painter.rect_filled(handle, s(1.0), face);
            painter.rect_stroke(handle, s(1.0), egui::Stroke::new(s(0.8), edge), egui::StrokeKind::Inside);
            let shown = format!("{:.0}", logical_value);
            painter.text(
                egui::pos2(center_x, band_rect.bottom() - s(5.0)),
                egui::Align2::CENTER_CENTER, shown, skin_header_font_id(band_ui, s(5.0)), text,
            );
            let hit = egui::Rect::from_min_max(
                egui::pos2(band_rect.left(), rail_top),
                egui::pos2(band_rect.right(), rail_bottom),
            );
            let response = band_ui.interact(
                hit,
                band_ui.id().with(("amp-adsr-fader", adsr.id, index)),
                egui::Sense::click_and_drag(),
            );
            let from_pointer = |y: f32| {
                let position = ((rail_bottom - y) / rail_height).clamp(0.0, 1.0);
                let minimum = if index == 0 || index == 3 { 2.0 } else { 0.0 };
                minimum + if index == 2 {
                    position * (maximum - minimum)
                } else {
                    position.powf(2.5) * (maximum - minimum)
                }
            };
            if response.drag_started_by(egui::PointerButton::Primary) {
                if let Some(pointer) = response.interact_pointer_pos() {
                    setter.begin_set_parameter(param);
                    setter.set_parameter(param, from_pointer(pointer.y));
                }
            }
            if response.dragged_by(egui::PointerButton::Primary) {
                if let Some(pointer) = response.interact_pointer_pos() {
                    setter.set_parameter(param, from_pointer(pointer.y));
                }
            }
            if response.drag_stopped_by(egui::PointerButton::Primary) {
                setter.end_set_parameter(param);
            }
            response.on_hover_text(format!("{}: 0–{} {}", label, maximum, unit));
        });
    }
}

#[derive(Clone, Copy)]
struct EqBay<'a> {
    enabled: &'a BoolParam,
    bands: [&'a FloatParam; 4],
    id: &'static str,
}

fn four_band_eq_bay(ui: &mut egui::Ui, rect: egui::Rect, eq: EqBay<'_>, setter: &ParamSetter) {
    let enabled = eq.enabled.value();
    let top = egui::Rect::from_min_size(
        rect.min + egui::vec2(s(3.0), s(2.0)),
        egui::vec2((rect.width() - s(6.0)).max(0.0), s(13.0)),
    );
    ui.painter().text(top.left_center(), egui::Align2::LEFT_CENTER, "4-BAND EQ",
        skin_header_font_id(ui, s(7.0)), ui.visuals().text_color());
    let hit_size = egui::vec2(s(19.0), s(12.0));
    let hit_rect = egui::Rect::from_min_size(
        egui::pos2(top.right() - hit_size.x, top.center().y - hit_size.y * 0.5), hit_size);
    let eq_toggle_clicked = hardware_button_at(
        ui, hit_rect, if enabled { "ON" } else { "OFF" }, s(5.0),
        egui::vec2(s(2.0), s(2.0)), enabled, false, true,
        ("eq-bypass", eq.id),
    );
    if eq_toggle_clicked {
        setter.begin_set_parameter(eq.enabled);
        setter.set_parameter(eq.enabled, !enabled);
        setter.end_set_parameter(eq.enabled);
    }

    let bands = [(eq.bands[0], "<150", "LOW"), (eq.bands[1], "150-600", "LOW-MID"),
        (eq.bands[2], "600-3k", "HIGH-MID"), (eq.bands[3], ">3k", "HIGH")];
    let content_top = rect.top() + s(16.0);
    let content_height = (rect.bottom() - content_top - s(1.0)).max(s(12.0));
    let band_width = (rect.width() - s(8.0)) / 4.0;
    for (index, (param, frequency, label)) in bands.iter().enumerate() {
        let param = *param;
        let band_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left() + s(4.0) + index as f32 * band_width, content_top),
            egui::vec2(band_width, content_height));
        ui.allocate_ui_at_rect(band_rect, |band_ui| {
            band_ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
            let width = band_rect.width();
            let frequency_y = band_rect.top() + s(3.0);
            let rail_top = band_rect.top() + s(10.0);
            let rail_bottom = band_rect.bottom() - s(10.0);
            let rail_height = (rail_bottom - rail_top).max(s(8.0));
            let center_x = band_rect.center().x;
            let rail_rect = egui::Rect::from_min_max(
                egui::pos2(center_x - s(1.0), rail_top), egui::pos2(center_x + s(1.0), rail_bottom));
            let painter = band_ui.painter();
            let text_color = band_ui.visuals().text_color();
            let face = band_ui.visuals().widgets.inactive.bg_fill;
            let edge = band_ui.visuals().widgets.noninteractive.bg_stroke.color;
            let accent = band_ui.visuals().selection.bg_fill;
            painter.text(egui::pos2(center_x, frequency_y), egui::Align2::CENTER_CENTER,
                *frequency, egui::FontId::proportional(s(5.5)), text_color);
            painter.rect_filled(rail_rect, s(1.0), band_ui.visuals().faint_bg_color);
            painter.rect_stroke(rail_rect, s(1.0), egui::Stroke::new(s(0.6), edge),
                egui::StrokeKind::Inside);
            for tick in 0..=8 {
                let y = rail_top + tick as f32 / 8.0 * rail_height;
                let half_width = if tick == 4 { s(4.0) } else if tick % 2 == 0 { s(3.0) } else { s(1.8) };
                let color = if tick == 4 { accent } else { text_color };
                painter.line_segment([egui::pos2(center_x - half_width, y), egui::pos2(center_x + half_width, y)],
                    egui::Stroke::new(s(if tick == 4 { 1.0 } else { 0.6 }), color));
            }
            let value = param.value().clamp(-90.0, 12.0);
            let normalized = if value >= 0.0 {
                (12.0 - value) / 24.0
            } else {
                0.5 + (-value / 180.0)
            }.clamp(0.0, 1.0);
            let handle_center = egui::pos2(center_x, rail_top + normalized * rail_height);
            let handle_size = egui::vec2((width - s(3.0)).max(s(6.0)), s(5.5));
            let handle = egui::Rect::from_center_size(handle_center, handle_size);
            painter.rect_filled(handle.translate(egui::vec2(s(1.0), s(1.2))), s(1.0), egui::Color32::from_gray(95));
            painter.rect_filled(handle, s(1.0), face);
            painter.rect_stroke(handle, s(1.0), egui::Stroke::new(s(0.8), edge), egui::StrokeKind::Inside);
            painter.line_segment(
                [handle.left_top() + egui::vec2(s(1.0), s(0.8)), handle.right_top() - egui::vec2(s(1.0), -s(0.8))],
                egui::Stroke::new(s(0.6), egui::Color32::from_rgb(245, 245, 238)));
            let value_y = band_rect.bottom() - s(6.5);
            painter.text(egui::pos2(center_x, value_y - s(3.5)), egui::Align2::CENTER_CENTER,
                if param.value() <= -89.5 { "−∞".to_string() } else { format!("{:+.0}", param.value()) }, egui::FontId::proportional(s(5.8)), text_color);
            painter.text(egui::pos2(center_x, band_rect.bottom() - s(0.5)), egui::Align2::CENTER_BOTTOM,
                *label, egui::FontId::proportional(s(5.5)), text_color);
            let fader_hit_rect = egui::Rect::from_min_max(
                egui::pos2(center_x - width * 0.5, rail_top), egui::pos2(center_x + width * 0.5, rail_bottom));
            let response = band_ui.interact(fader_hit_rect, band_ui.id().with(("eq-fader", eq.id, index)),
                egui::Sense::click_and_drag());
            let set_from_pointer = |pointer_y: f32| {
                { let position = ((pointer_y - rail_top) / rail_height).clamp(0.0, 1.0);
                if position <= 0.5 { 12.0 - position * 24.0 }
                else { -(position - 0.5) * 180.0 }
            }
            };
            if response.drag_started_by(egui::PointerButton::Primary) {
                if let Some(pointer) = response.interact_pointer_pos() {
                    setter.begin_set_parameter(param);
                    setter.set_parameter(param, set_from_pointer(pointer.y));
                }
            }
            if response.dragged_by(egui::PointerButton::Primary) {
                if let Some(pointer) = response.interact_pointer_pos() {
                    setter.set_parameter(param, set_from_pointer(pointer.y));
                }
            }
            if response.drag_stopped_by(egui::PointerButton::Primary) { setter.end_set_parameter(param); }
            response.on_hover_text(format!("{} band: -∞ dB (muted) to +12 dB. Crossovers: 150 Hz / 600 Hz / 3 kHz.", label));
        });
    }
}

fn destination_knob(
    ui: &mut egui::Ui,
    param: &EnumParam<ModDestination>,
    setter: &ParamSetter,
    state: &mut EditorState,
    oscillator_index: usize,
) {
    let destinations = [
        ModDestination::Amplitude,
        ModDestination::Frequency,
        ModDestination::Phase,
        ModDestination::WaveShape,
    ];
    let current = param.value();
    let current_index = destinations.iter().position(|item| *item == current).unwrap_or(0);

    ui.vertical_centered(|ui| {
        ui.label(
            egui::RichText::new("DEST")
                .strong()
                .size(s(7.5))
                .color(ui.visuals().text_color()),
        );

        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(s(44.0), s(39.0)),
            egui::Sense::click_and_drag(),
        );
        let center = rect.center();
        let painter = ui.painter();

        for tick in 0..4 {
            let angle = (-135.0 + tick as f32 * 90.0).to_radians();
            let direction = egui::vec2(angle.cos(), angle.sin());
            painter.line_segment(
                [center + direction * s(16.0), center + direction * s(19.0)],
                egui::Stroke::new(s(1.2), if tick == current_index { ui.visuals().selection.bg_fill } else { ui.visuals().text_color() }),
            );
        }

        painter.circle_filled(center + egui::vec2(s(1.0), s(1.5)), s(12.5), egui::Color32::from_gray(95));
        painter.circle_filled(center, s(12.5), ui.visuals().widgets.inactive.bg_fill);
        painter.circle_stroke(center, s(12.5), egui::Stroke::new(s(1.0), ui.visuals().widgets.noninteractive.bg_stroke.color));

        let angle = (-135.0 + current_index as f32 * 90.0).to_radians();
        let direction = egui::vec2(angle.cos(), angle.sin());
        painter.line_segment([center, center + direction * s(9.0)], egui::Stroke::new(s(1.5), ui.visuals().text_color()));
        painter.circle_filled(center, s(1.5), ui.visuals().text_color());

        if response.drag_started_by(egui::PointerButton::Primary) {
            if let Some(pointer) = response.interact_pointer_pos() {
                state.drag_start_index[oscillator_index] = current_index;
                state.drag_start_pointer[oscillator_index] = pointer;
                state.drag_active[oscillator_index] = true;
                setter.begin_set_parameter(param);
            }
        }

        if response.dragged_by(egui::PointerButton::Primary) {
            if let Some(pointer) = response.interact_pointer_pos() {
                let delta = state.drag_start_pointer[oscillator_index].y - pointer.y;
                let steps = (delta / s(18.0)).round() as i32;
                let next = (state.drag_start_index[oscillator_index] as i32 + steps).rem_euclid(4) as usize;
                setter.set_parameter(param, destinations[next]);
            }
        }

        if response.drag_stopped_by(egui::PointerButton::Primary)
            && state.drag_active[oscillator_index]
        {
            setter.end_set_parameter(param);
            state.drag_active[oscillator_index] = false;
        }

        if response.clicked() {
            let next = (current_index + 1) % destinations.len();
            setter.begin_set_parameter(param);
            setter.set_parameter(param, destinations[next]);
            setter.end_set_parameter(param);
        }

        response.on_hover_text("Drag vertically or click to change modulation destination.");
        ui.label(
            egui::RichText::new(current.label())
                .size(s(6.0))
                .color(ui.visuals().text_color()),
        );
    });
}

fn global_section(
    ui: &mut egui::Ui,
    bounds: egui::Rect,
    params: &HybridSynthParams,
    setter: &ParamSetter,
    state: &mut EditorState,
) {
    // Global uses the same five-cell control row and three lower bays as
    // an oscillator, but only one upper row is needed here.
    ui.painter().rect_filled(bounds, s(3.0), ui.visuals().widgets.noninteractive.bg_fill);
    ui.painter().rect_stroke(
        bounds,
        s(3.0),
        egui::Stroke::new(s(1.0), ui.visuals().widgets.noninteractive.bg_stroke.color),
        egui::StrokeKind::Inside,
    );

    let inner = bounds.shrink(s(6.0));
    let header_height = s(MODULE_HEADER_HEIGHT);
    let cell_gap = s(1.0);
    let header_rect = egui::Rect::from_min_size(
        egui::pos2(inner.left() + s(2.0), inner.top() + s(1.0)),
        egui::vec2((inner.width() - s(4.0)).max(0.0), s(18.0)),
    );
    ui.painter().text(
        header_rect.left_center(),
        egui::Align2::LEFT_CENTER,
        "GLOBAL — PRE-FX",
        skin_header_font_id(ui, s(11.0)),
        ui.visuals().text_color(),
    );
    // Match the compact 19 x 12 px footprint of the module bypass switches.
    let poly_button_size = egui::vec2(s(19.0), s(12.0));
    let poly_button_rect = egui::Rect::from_min_size(
        egui::pos2(
            header_rect.right() - poly_button_size.x,
            header_rect.center().y - poly_button_size.y * 0.5,
        ),
        poly_button_size,
    );
    ui.allocate_ui_at_rect(poly_button_rect, |poly_ui| {
        let mut compact_style = (**poly_ui.style()).clone();
        compact_style.spacing.button_padding = egui::vec2(s(2.0), s(1.0));
        if let Some(button_font) = compact_style.text_styles.get_mut(&egui::TextStyle::Button) {
            button_font.size = s(5.0);
        }
        poly_ui.set_style(compact_style);
        egui::ComboBox::from_id_salt("global-max-polyphony")
            .width(s(19.0))
            .selected_text(format!("{}", params.max_polyphony.value().value()))
            .show_ui(poly_ui, |menu| {
                for choice in [
                    MaxPolyphony::One, MaxPolyphony::Two, MaxPolyphony::Three, MaxPolyphony::Four,
                    MaxPolyphony::Five, MaxPolyphony::Six, MaxPolyphony::Seven, MaxPolyphony::Eight,
                    MaxPolyphony::Nine, MaxPolyphony::Ten, MaxPolyphony::Eleven, MaxPolyphony::Twelve,
                    MaxPolyphony::Thirteen, MaxPolyphony::Fourteen, MaxPolyphony::Fifteen, MaxPolyphony::Sixteen,
                ] {
                    if menu.selectable_label(
                        params.max_polyphony.value() == choice,
                        format!("{}", choice.value()),
                    ).clicked() {
                        setter.begin_set_parameter(&params.max_polyphony);
                        setter.set_parameter(&params.max_polyphony, choice);
                        setter.end_set_parameter(&params.max_polyphony);
                    }
                }
            });
    });

    // Five equal cells with the same width, gap, and height as an OSC row.
    // The final two cells remain reserved and intentionally empty.
    let row_top = inner.top() + header_height;
    let row_height = (s(MODULE_GRID_HEIGHT) - cell_gap * 3.0) / 4.0;
    let row_rect = egui::Rect::from_min_size(
        egui::pos2(inner.left(), row_top),
        egui::vec2(inner.width(), row_height),
    );
    let cell_width = (row_rect.width() - cell_gap * 4.0) / 5.0;
    let controls = [
        Some((&params.gain, 16, "SIGNAL LEVEL", -36.0, 6.0, -12.0, " dB", "-36  0  +6")),
        Some((&params.portamento_time, 57, "SLIDE TIME", 0.0, 100.0, 0.0, " ms", "0  50  100")),
        None,
        None,
        None,
    ];

    for (index, control) in controls.into_iter().enumerate() {
        let rect = egui::Rect::from_min_size(
            egui::pos2(
                row_rect.left() + index as f32 * (cell_width + cell_gap),
                row_rect.top(),
            ),
            egui::vec2(cell_width, row_rect.height()),
        );
        ui.painter().rect_filled(
            rect,
            s(1.5),
            ui.visuals().faint_bg_color,
        );
        ui.painter().rect_stroke(
            rect,
            s(1.5),
            egui::Stroke::new(s(0.5), ui.visuals().widgets.noninteractive.bg_stroke.color),
            egui::StrokeKind::Inside,
        );

        if let Some((param, knob_index, label, min, max, default, suffix, hint)) = control {
            ui.allocate_ui_at_rect(rect.shrink(s(1.0)), |cell_ui| {
                cell_ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                float_knob(
                    cell_ui, param, setter, state, knob_index, label,
                    min, max, default, suffix, hint, 1.0,
                );
            });
        } else if index == 2 {
            // Stack both global switches in one cell, like Phase Invert and Reverse.
            let switch_gap = s(0.5);
            let switch_height = (rect.height() - switch_gap) * 0.5;
            let legato_rect = egui::Rect::from_min_size(
                rect.min,
                egui::vec2(rect.width(), switch_height),
            );
            let porta_rect = egui::Rect::from_min_size(
                egui::pos2(rect.left(), legato_rect.bottom() + switch_gap),
                egui::vec2(rect.width(), switch_height),
            );

            if sampler_switch_value(
                ui, legato_rect, "LEGATO",
                if params.legato.value() { "ON" } else { "OFF" },
                params.legato.value(), false, "global-legato",
            ) {
                let enabled = !params.legato.value();
                setter.begin_set_parameter(&params.legato);
                setter.set_parameter(&params.legato, enabled);
                setter.end_set_parameter(&params.legato);
            }

            if sampler_switch_value(
                ui, porta_rect, "PORTA",
                if params.portamento_enabled.value() { "ON" } else { "OFF" },
                params.portamento_enabled.value(), false, "global-porta",
            ) {
                let enabled = !params.portamento_enabled.value();
                setter.begin_set_parameter(&params.portamento_enabled);
                setter.set_parameter(&params.portamento_enabled, enabled);
                setter.end_set_parameter(&params.portamento_enabled);
            }
        }
    }

    // Match the oscillator module's vertical gap and lower-bay height.
    // The Global panel has only one upper row, so its overall footprint is
    // shorter, but the ADSR/EQ bays retain the same proportions as the OSC bays.
    let lower_top = row_rect.bottom() + s(6.0);
    let lower_height = s(
        MODULE_HEIGHT - 12.0 - MODULE_HEADER_HEIGHT - MODULE_GRID_HEIGHT - 6.0,
    );
    let lower_rect = egui::Rect::from_min_size(
        egui::pos2(inner.left(), lower_top),
        egui::vec2(inner.width(), lower_height),
    );
    let bay_width = (lower_rect.width() - cell_gap * 2.0) / 3.0;
    let labels = ["ADSR 1", "ADSR 2", "4-BAND EQ"];

    for (index, label) in labels.iter().enumerate() {
        let rect = egui::Rect::from_min_size(
            egui::pos2(
                lower_rect.left() + index as f32 * (bay_width + cell_gap),
                lower_rect.top(),
            ),
            egui::vec2(bay_width, lower_rect.height()),
        );
        ui.painter().rect_filled(
            rect,
            s(1.5),
            ui.visuals().faint_bg_color,
        );
        ui.painter().rect_stroke(
            rect,
            s(1.5),
            egui::Stroke::new(s(0.5), ui.visuals().widgets.noninteractive.bg_stroke.color),
            egui::StrokeKind::Inside,
        );
        if index == 0 {
            amplitude_adsr_bay(ui, rect, AmplitudeAdsrBay {
                enabled: None,
                attack: &params.global_amp_env_attack,
                decay: &params.global_amp_env_decay,
                sustain: &params.global_amp_env_sustain,
                release: &params.global_amp_env_release,
                id: "global",
            }, setter);
        } else if index == 1 {
            velocity_bay(ui, rect, [
                &params.velocity_filter,
                &params.velocity_amp_attack,
                &params.velocity_filter_attack,
                &params.velocity_filter_decay,
            ], setter);
        } else if index == 2 {
            four_band_eq_bay(ui, rect, EqBay {
                enabled: &params.pre_fx_eq_enabled,
                bands: [&params.pre_fx_eq_low, &params.pre_fx_eq_low_mid, &params.pre_fx_eq_high_mid, &params.pre_fx_eq_high],
                id: "pre-fx",
            }, setter);
        } else {
            ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        *label,
                        skin_header_font_id(ui, s(8.0)),
                        ui.visuals().text_color(),
                    );
        }
    }
}


fn saturation_section(
    ui: &mut egui::Ui,
    bounds: egui::Rect,
    params: &HybridSynthParams,
    setter: &ParamSetter,
    state: &mut EditorState,
) {
    // Saturation shares Global's compact five-cell row and three lower bays.
    // Only the Drive and Mix parameters exist today; all other cells remain
    // reserved for later saturation and multiband features.
    ui.painter().rect_filled(bounds, s(3.0), ui.visuals().widgets.noninteractive.bg_fill);
    ui.painter().rect_stroke(
        bounds,
        s(3.0),
        egui::Stroke::new(s(1.0), ui.visuals().widgets.noninteractive.bg_stroke.color),
        egui::StrokeKind::Inside,
    );

    let inner = bounds.shrink(s(6.0));
    let header_height = s(MODULE_HEADER_HEIGHT);
    let cell_gap = s(1.0);
    let header_rect = egui::Rect::from_min_size(
        egui::pos2(inner.left() + s(2.0), inner.top() + s(1.0)),
        egui::vec2((inner.width() - s(4.0)).max(0.0), s(18.0)),
    );

    let enabled = params.drive_enabled.value();
    let button_text = if enabled { "ON" } else { "OFF" };

    ui.allocate_ui_at_rect(header_rect, |header_ui| {
        header_ui.horizontal(|header_ui| {
            header_ui.label(
                egui::RichText::new("SATURATION")
                    .strong()
                    .size(s(11.0))
                    .font(skin_header_font_id(header_ui, s(11.0)))
                    .color(header_ui.visuals().text_color()),
            );

            header_ui.with_layout(
                egui::Layout::right_to_left(egui::Align::Center),
                |header_ui| {
                    if hardware_button(
                        header_ui, button_text, s(8.0), None,
                        egui::Vec2::ZERO, enabled, false, true, None,
                    ) {
                        setter.begin_set_parameter(&params.drive_enabled);
                        setter.set_parameter(&params.drive_enabled, !enabled);
                        setter.end_set_parameter(&params.drive_enabled);
                    }
                },
            );
        });
    });

    // Five equal cells, matching the Global and oscillator module geometry.
    let row_top = inner.top() + header_height;
    let row_height = (s(MODULE_GRID_HEIGHT) - cell_gap * 3.0) / 4.0;
    let row_rect = egui::Rect::from_min_size(
        egui::pos2(inner.left(), row_top),
        egui::vec2(inner.width(), row_height),
    );
    let cell_width = (row_rect.width() - cell_gap * 4.0) / 5.0;
    let controls = [
        Some((&params.drive_amount, 26, "DRIVE", 0.0, 24.0, 6.0, " dB", "0  12  24")),
        Some((&params.drive_mix, 27, "MIX", 0.0, 100.0, 100.0, "%", "0  50  100")),
        None,
        None,
        None,
    ];

    for (index, control) in controls.into_iter().enumerate() {
        let rect = egui::Rect::from_min_size(
            egui::pos2(
                row_rect.left() + index as f32 * (cell_width + cell_gap),
                row_rect.top(),
            ),
            egui::vec2(cell_width, row_rect.height()),
        );
        ui.painter().rect_filled(
            rect,
            s(1.5),
            ui.visuals().faint_bg_color,
        );
        ui.painter().rect_stroke(
            rect,
            s(1.5),
            egui::Stroke::new(s(0.5), ui.visuals().widgets.noninteractive.bg_stroke.color),
            egui::StrokeKind::Inside,
        );

        if let Some((param, knob_index, label, min, max, default, suffix, hint)) = control {
            ui.allocate_ui_at_rect(rect.shrink(s(1.0)), |cell_ui| {
                cell_ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                float_knob(
                    cell_ui, param, setter, state, knob_index, label,
                    min, max, default, suffix, hint, 1.0,
                );
            });
        }
    }

    // Preserve the same three lower-bay proportions as Global. These are
    // visual placeholders only: no ADSR or multiband DSP is added here.
    let lower_top = row_rect.bottom() + s(6.0);
    let lower_height = s(
        MODULE_HEIGHT - 12.0 - MODULE_HEADER_HEIGHT - MODULE_GRID_HEIGHT - 6.0,
    );
    let lower_rect = egui::Rect::from_min_size(
        egui::pos2(inner.left(), lower_top),
        egui::vec2(inner.width(), lower_height),
    );
    let bay_width = (lower_rect.width() - cell_gap * 2.0) / 3.0;
    let labels = ["ADSR 1", "ADSR 2", "MULTIBAND"];

    for (index, label) in labels.iter().enumerate() {
        let rect = egui::Rect::from_min_size(
            egui::pos2(
                lower_rect.left() + index as f32 * (bay_width + cell_gap),
                lower_rect.top(),
            ),
            egui::vec2(bay_width, lower_rect.height()),
        );
        ui.painter().rect_filled(
            rect,
            s(1.5),
            ui.visuals().faint_bg_color,
        );
        ui.painter().rect_stroke(
            rect,
            s(1.5),
            egui::Stroke::new(s(0.5), ui.visuals().widgets.noninteractive.bg_stroke.color),
            egui::StrokeKind::Inside,
        );
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            *label,
            skin_header_font_id(ui, s(8.0)),
            ui.visuals().text_color(),
        );
    }
}


fn compact_effect_module<F>(
    ui: &mut egui::Ui,
    bounds: egui::Rect,
    title: &str,
    enabled: bool,
    enabled_param: &BoolParam,
    setter: &ParamSetter,
    eq_bay: Option<EqBay<'_>>,
    mut draw_control: F,
)
where
    F: FnMut(&mut egui::Ui, usize),
{
    // Shared five-cell / three-bay shell used by the compact effects modules.
    ui.painter().rect_filled(bounds, s(3.0), ui.visuals().widgets.noninteractive.bg_fill);
    ui.painter().rect_stroke(
        bounds,
        s(3.0),
        egui::Stroke::new(s(1.0), ui.visuals().widgets.noninteractive.bg_stroke.color),
        egui::StrokeKind::Inside,
    );

    let inner = bounds.shrink(s(6.0));
    let header_height = s(MODULE_HEADER_HEIGHT);
    let cell_gap = s(1.0);
    let header_rect = egui::Rect::from_min_size(
        egui::pos2(inner.left() + s(2.0), inner.top() + s(1.0)),
        egui::vec2((inner.width() - s(4.0)).max(0.0), s(18.0)),
    );
    let button_text = if enabled { "ON" } else { "OFF" };

    ui.allocate_ui_at_rect(header_rect, |header_ui| {
        header_ui.horizontal(|header_ui| {
            header_ui.label(
                egui::RichText::new(title)
                    .strong()
                    .size(s(11.0))
                    .font(skin_header_font_id(header_ui, s(11.0)))
                    .color(header_ui.visuals().text_color()),
            );
            header_ui.with_layout(
                egui::Layout::right_to_left(egui::Align::Center),
                |header_ui| {
                    if hardware_button(
                        header_ui, button_text, s(8.0), None,
                        egui::Vec2::ZERO, enabled, false, true, None,
                    ) {
                        setter.begin_set_parameter(enabled_param);
                        setter.set_parameter(enabled_param, !enabled);
                        setter.end_set_parameter(enabled_param);
                    }
                },
            );
        });
    });

    let row_top = inner.top() + header_height;
    let row_height = (s(MODULE_GRID_HEIGHT) - cell_gap * 3.0) / 4.0;
    let row_rect = egui::Rect::from_min_size(
        egui::pos2(inner.left(), row_top),
        egui::vec2(inner.width(), row_height),
    );
    let cell_width = (row_rect.width() - cell_gap * 4.0) / 5.0;

    for index in 0..5 {
        let rect = egui::Rect::from_min_size(
            egui::pos2(
                row_rect.left() + index as f32 * (cell_width + cell_gap),
                row_rect.top(),
            ),
            egui::vec2(cell_width, row_rect.height()),
        );
        ui.painter().rect_filled(
            rect,
            s(1.5),
            ui.visuals().faint_bg_color,
        );
        ui.painter().rect_stroke(
            rect,
            s(1.5),
            egui::Stroke::new(s(0.5), ui.visuals().widgets.noninteractive.bg_stroke.color),
            egui::StrokeKind::Inside,
        );
        ui.allocate_ui_at_rect(rect.shrink(s(1.0)), |cell_ui| {
            cell_ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
            draw_control(cell_ui, index);
        });
    }

    let lower_top = row_rect.bottom() + s(6.0);
    let lower_height = s(
        MODULE_HEIGHT - 12.0 - MODULE_HEADER_HEIGHT - MODULE_GRID_HEIGHT - 6.0,
    );
    let lower_rect = egui::Rect::from_min_size(
        egui::pos2(inner.left(), lower_top),
        egui::vec2(inner.width(), lower_height),
    );
    let bay_width = (lower_rect.width() - cell_gap * 2.0) / 3.0;

    for (index, label) in ["ADSR 1", "ADSR 2", "RESERVED"].iter().enumerate() {
        let rect = egui::Rect::from_min_size(
            egui::pos2(
                lower_rect.left() + index as f32 * (bay_width + cell_gap),
                lower_rect.top(),
            ),
            egui::vec2(bay_width, lower_rect.height()),
        );
        ui.painter().rect_filled(
            rect,
            s(1.5),
            ui.visuals().faint_bg_color,
        );
        ui.painter().rect_stroke(
            rect,
            s(1.5),
            egui::Stroke::new(s(0.5), ui.visuals().widgets.noninteractive.bg_stroke.color),
            egui::StrokeKind::Inside,
        );
        if index == 2 {
            if let Some(eq) = eq_bay {
                four_band_eq_bay(ui, rect, eq, setter);
            } else {
                ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            *label,
                            skin_header_font_id(ui, s(8.0)),
                            ui.visuals().text_color(),
                        );
            }
        } else {
            ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        *label,
                        skin_header_font_id(ui, s(8.0)),
                        ui.visuals().text_color(),
                    );
        }
    }
}

fn compressor_section(
    ui: &mut egui::Ui,
    bounds: egui::Rect,
    params: &HybridSynthParams,
    setter: &ParamSetter,
    state: &mut EditorState,
) {
    compact_effect_module(
        ui, bounds, "COMPRESSOR", params.compressor_enabled.value(),
        &params.compressor_enabled, setter, None,
        |cell_ui, index| match index {
            0 => float_knob(cell_ui, &params.compressor_amount, setter, state, 28,
                "AMOUNT", 0.0, 100.0, 35.0, "%", "0  50  100", 1.0),
            1 => float_knob(cell_ui, &params.compressor_mix, setter, state, 29,
                "MIX", 0.0, 100.0, 100.0, "%", "0  50  100", 1.0),
            _ => {}
        },
    );
}

fn reverb_section(
    ui: &mut egui::Ui,
    bounds: egui::Rect,
    params: &HybridSynthParams,
    setter: &ParamSetter,
    state: &mut EditorState,
) {
    compact_effect_module(
        ui, bounds, "REVERB", params.reverb_enabled.value(),
        &params.reverb_enabled, setter,
        Some(EqBay { enabled: &params.reverb_wet_eq_enabled, bands: [&params.reverb_wet_eq_low, &params.reverb_wet_eq_low_mid, &params.reverb_wet_eq_high_mid, &params.reverb_wet_eq_high], id: "reverb-wet" }),
        |cell_ui, index| match index {
            0 => float_knob(cell_ui, &params.reverb_size, setter, state, 19,
                "SIZE", 0.0, 100.0, 50.0, "%", "0  50  100", 1.0),
            1 => float_knob(cell_ui, &params.reverb_decay, setter, state, 20,
                "DECAY", 0.1, 10.0, 2.5, "s", "0.1  5  10", 1.0),
            2 => float_knob(cell_ui, &params.reverb_damping, setter, state, 21,
                "DAMP", 0.0, 100.0, 50.0, "%", "0  50  100", 1.0),
            3 => float_knob(cell_ui, &params.reverb_mix, setter, state, 22,
                "MIX", 0.0, 100.0, 25.0, "%", "0  50  100", 1.0),
            _ => {}
        },
    );
}

fn delay_section(
    ui: &mut egui::Ui,
    bounds: egui::Rect,
    params: &HybridSynthParams,
    setter: &ParamSetter,
    state: &mut EditorState,
) {
    compact_effect_module(
        ui, bounds, "DELAY", params.delay_enabled.value(),
        &params.delay_enabled, setter,
        Some(EqBay { enabled: &params.delay_wet_eq_enabled, bands: [&params.delay_wet_eq_low, &params.delay_wet_eq_low_mid, &params.delay_wet_eq_high_mid, &params.delay_wet_eq_high], id: "delay-wet" }),
        |cell_ui, index| match index {
            0 => delay_time_control(cell_ui, &params.delay_time, setter),
            1 => float_knob(cell_ui, &params.delay_feedback, setter, state, 23,
                "FEEDBACK", 0.0, 95.0, 35.0, "%", "0  50  95", 1.0),
            2 => float_knob(cell_ui, &params.delay_stereo, setter, state, 24,
                "STEREO", 0.0, 100.0, 50.0, "%", "0  50  100", 1.0),
            3 => float_knob(cell_ui, &params.delay_mix, setter, state, 25,
                "MIX", 0.0, 100.0, 20.0, "%", "0  50  100", 1.0),
            _ => {}
        },
    );
}


fn master_out_section(ui: &mut egui::Ui, bounds: egui::Rect, params: &HybridSynthParams, setter: &ParamSetter, state: &mut EditorState) {
    // Empty module scaffold for future master output, expander and EQ work.
    // It intentionally has no live parameters or DSP connections yet.
    ui.painter().rect_filled(bounds, s(3.0), ui.visuals().widgets.noninteractive.bg_fill);
    ui.painter().rect_stroke(
        bounds,
        s(3.0),
        egui::Stroke::new(s(1.0), ui.visuals().widgets.noninteractive.bg_stroke.color),
        egui::StrokeKind::Inside,
    );

    let inner = bounds.shrink(s(6.0));
    let header_rect = egui::Rect::from_min_size(
        egui::pos2(inner.left() + s(2.0), inner.top() + s(1.0)),
        egui::vec2((inner.width() - s(4.0)).max(0.0), s(18.0)),
    );
    ui.allocate_ui_at_rect(header_rect, |header_ui| {
        header_ui.label(
            egui::RichText::new("MASTER OUT")
                .strong()
                .size(s(11.0))
                .font(skin_header_font_id(header_ui, s(11.0)))
                .color(header_ui.visuals().text_color()),
        );
    });

    let cell_gap = s(1.0);
    let row_top = inner.top() + s(MODULE_HEADER_HEIGHT);
    let row_height = (s(MODULE_GRID_HEIGHT) - cell_gap * 3.0) / 4.0;
    let row_rect = egui::Rect::from_min_size(
        egui::pos2(inner.left(), row_top),
        egui::vec2(inner.width(), row_height),
    );
    let cell_width = (row_rect.width() - cell_gap * 4.0) / 5.0;

    // Five deliberately empty upper cells, matching the other compact modules.
    for index in 0..5 {
        let rect = egui::Rect::from_min_size(
            egui::pos2(
                row_rect.left() + index as f32 * (cell_width + cell_gap),
                row_rect.top(),
            ),
            egui::vec2(cell_width, row_rect.height()),
        );
        ui.painter().rect_filled(rect, s(1.5), ui.visuals().faint_bg_color);
        ui.painter().rect_stroke(
            rect,
            s(1.5),
            egui::Stroke::new(s(0.5), ui.visuals().widgets.noninteractive.bg_stroke.color),
            egui::StrokeKind::Inside,
        );
    }

    let lower_top = row_rect.bottom() + s(6.0);
    let lower_height = s(
        MODULE_HEIGHT - 12.0 - MODULE_HEADER_HEIGHT - MODULE_GRID_HEIGHT - 6.0,
    );
    let lower_rect = egui::Rect::from_min_size(
        egui::pos2(inner.left(), lower_top),
        egui::vec2(inner.width(), lower_height),
    );
    let bay_width = (lower_rect.width() - cell_gap * 2.0) / 3.0;

    for (index, label) in ["OUTPUT", "EXPANDER", "EQ"].iter().enumerate() {
        let rect = egui::Rect::from_min_size(
            egui::pos2(
                lower_rect.left() + index as f32 * (bay_width + cell_gap),
                lower_rect.top(),
            ),
            egui::vec2(bay_width, lower_rect.height()),
        );
        ui.painter().rect_filled(rect, s(1.5), ui.visuals().faint_bg_color);
        ui.painter().rect_stroke(
            rect,
            s(1.5),
            egui::Stroke::new(s(0.5), ui.visuals().widgets.noninteractive.bg_stroke.color),
            egui::StrokeKind::Inside,
        );
        if index == 2 {
            four_band_eq_bay(ui, rect, EqBay {
                enabled: &params.master_out_eq_enabled,
                bands: [&params.master_out_eq_low, &params.master_out_eq_low_mid, &params.master_out_eq_high_mid, &params.master_out_eq_high],
                id: "master-out",
            }, setter);
        } else {
            ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        *label,
                        skin_header_font_id(ui, s(8.0)),
                        ui.visuals().text_color(),
                    );
        }
    }
}


fn explorer_module(
    ui: &mut egui::Ui,
    bounds: egui::Rect,
    skin: &crate::ui_theme::SkinPalette,
) {
    // Explorer is a visual scaffold only. Its future browser, folder library,
    // preview engine and file operations are intentionally not implemented.
    ui.painter().rect_filled(
        bounds,
        s(3.0),
        ui.visuals().widgets.noninteractive.bg_fill,
    );
    ui.painter().rect_stroke(
        bounds,
        s(3.0),
        egui::Stroke::new(s(1.0), ui.visuals().widgets.noninteractive.bg_stroke.color),
        egui::StrokeKind::Inside,
    );

    let inner = bounds.shrink(s(6.0));
    let header_rect = egui::Rect::from_min_size(
        egui::pos2(inner.left() + s(2.0), inner.top() + s(1.0)),
        egui::vec2((inner.width() - s(4.0)).max(0.0), s(18.0)),
    );
    ui.painter().text(
        header_rect.left_center(),
        egui::Align2::LEFT_CENTER,
        "XPLORER",
        skin_header_font_id(ui, s(11.0)),
        ui.visuals().text_color(),
    );

    let cell_gap = s(1.0);
    let row_gap = s(2.0);
    let display_gap = s(6.0);
    let lower_gap = s(6.0);
    let lower_height = s(
        MODULE_HEIGHT - 12.0 - MODULE_HEADER_HEIGHT - MODULE_GRID_HEIGHT - 6.0,
    );
    let original_row_height = (s(MODULE_GRID_HEIGHT) - cell_gap * 3.0) / 4.0;
    let display_height = original_row_height * 2.0 + row_gap;
    let display_top = inner.top() + s(MODULE_HEADER_HEIGHT);
    let screen_bounds = egui::Rect::from_min_size(
        egui::pos2(inner.left(), display_top),
        egui::vec2(inner.width(), display_height),
    );
    let rows_top = screen_bounds.bottom() + display_gap;
    let rows_bottom = inner.bottom() - lower_height - lower_gap;
    let row_height = ((rows_bottom - rows_top - row_gap) * 0.5).max(0.0);
    let row_width = (inner.width() - cell_gap * 4.0) / 5.0;
    let first_row = egui::Rect::from_min_size(
        egui::pos2(inner.left(), rows_top),
        egui::vec2(inner.width(), row_height),
    );
    let second_row = egui::Rect::from_min_size(
        egui::pos2(inner.left(), first_row.bottom() + row_gap),
        egui::vec2(inner.width(), row_height),
    );

    let draw_cell = |ui: &mut egui::Ui, rect: egui::Rect| {
        ui.painter().rect_filled(rect, s(1.5), ui.visuals().faint_bg_color);
        ui.painter().rect_stroke(
            rect,
            s(1.5),
            egui::Stroke::new(s(0.5), ui.visuals().widgets.noninteractive.bg_stroke.color),
            egui::StrokeKind::Inside,
        );
    };

    for row in [first_row, second_row] {
        for column in 0..5 {
            let rect = egui::Rect::from_min_size(
                egui::pos2(
                    row.left() + column as f32 * (row_width + cell_gap),
                    row.top(),
                ),
                egui::vec2(row_width, row.height()),
            );
            draw_cell(ui, rect);
        }
    }

    // Same recessed, skin-adaptive display footprint as the Sampler,
    // now positioned above the two five-cell control rows.
    let painter = ui.painter();
    painter.rect_filled(screen_bounds, s(3.0), skin.screen_bezel);
    painter.rect_stroke(
        screen_bounds,
        s(3.0),
        egui::Stroke::new(s(1.0), skin.knob_edge),
        egui::StrokeKind::Inside,
    );
    let screen = screen_bounds.shrink(s(4.0));
    painter.rect_filled(screen, s(1.5), skin.screen);
    painter.rect_stroke(
        screen,
        s(1.5),
        egui::Stroke::new(s(0.8), skin.screen_ink),
        egui::StrokeKind::Inside,
    );
    painter.line_segment(
        [screen.left_top(), screen.right_top()],
        egui::Stroke::new(s(1.0), skin.screen_ink),
    );
    painter.line_segment(
        [screen.left_top(), screen.left_bottom()],
        egui::Stroke::new(s(1.0), skin.screen_ink),
    );
    painter.line_segment(
        [screen.left_bottom(), screen.right_bottom()],
        egui::Stroke::new(s(1.0), skin.screen_highlight),
    );
    painter.line_segment(
        [screen.right_top(), screen.right_bottom()],
        egui::Stroke::new(s(1.0), skin.screen_highlight),
    );

    // Three lower bays remain empty until Explorer functions are designed.
    let lower = egui::Rect::from_min_size(
        egui::pos2(inner.left(), inner.bottom() - lower_height),
        egui::vec2(inner.width(), lower_height),
    );
    let bay_width = (lower.width() - cell_gap * 2.0) / 3.0;
    for index in 0..3 {
        let rect = egui::Rect::from_min_size(
            egui::pos2(
                lower.left() + index as f32 * (bay_width + cell_gap),
                lower.top(),
            ),
            egui::vec2(bay_width, lower.height()),
        );
        draw_cell(ui, rect);
    }
}

fn monitoring_module(ui: &mut egui::Ui, bounds: egui::Rect, title: &str) {
    // Monitoring scaffolds mirror the Master Out geometry, with every slot
    // reserved and empty until their meters/displays are designed.
    ui.painter().rect_filled(bounds, s(3.0), ui.visuals().widgets.noninteractive.bg_fill);
    ui.painter().rect_stroke(
        bounds,
        s(3.0),
        egui::Stroke::new(s(1.0), ui.visuals().widgets.noninteractive.bg_stroke.color),
        egui::StrokeKind::Inside,
    );

    let inner = bounds.shrink(s(6.0));
    let header = egui::Rect::from_min_size(
        egui::pos2(inner.left() + s(2.0), inner.top() + s(1.0)),
        egui::vec2((inner.width() - s(4.0)).max(0.0), s(18.0)),
    );
    ui.painter().text(
        header.left_center(),
        egui::Align2::LEFT_CENTER,
        title,
        skin_header_font_id(ui, s(11.0)),
        ui.visuals().text_color(),
    );

    let cell_gap = s(1.0);
    let row_top = inner.top() + s(MODULE_HEADER_HEIGHT);
    let row_height = (s(MODULE_GRID_HEIGHT) - cell_gap * 3.0) / 4.0;
    let row = egui::Rect::from_min_size(
        egui::pos2(inner.left(), row_top),
        egui::vec2(inner.width(), row_height),
    );
    let cell_width = (row.width() - cell_gap * 4.0) / 5.0;
    for index in 0..5 {
        let rect = egui::Rect::from_min_size(
            egui::pos2(row.left() + index as f32 * (cell_width + cell_gap), row.top()),
            egui::vec2(cell_width, row.height()),
        );
        ui.painter().rect_filled(rect, s(1.5), ui.visuals().faint_bg_color);
        ui.painter().rect_stroke(
            rect,
            s(1.5),
            egui::Stroke::new(s(0.5), ui.visuals().widgets.noninteractive.bg_stroke.color),
            egui::StrokeKind::Inside,
        );
    }

    let lower_top = row.bottom() + s(6.0);
    let lower_height = s(
        MODULE_HEIGHT - 12.0 - MODULE_HEADER_HEIGHT - MODULE_GRID_HEIGHT - 6.0,
    );
    let lower = egui::Rect::from_min_size(
        egui::pos2(inner.left(), lower_top),
        egui::vec2(inner.width(), lower_height),
    );
    let bay_width = (lower.width() - cell_gap * 2.0) / 3.0;
    for index in 0..3 {
        let rect = egui::Rect::from_min_size(
            egui::pos2(lower.left() + index as f32 * (bay_width + cell_gap), lower.top()),
            egui::vec2(bay_width, lower.height()),
        );
        ui.painter().rect_filled(rect, s(1.5), ui.visuals().faint_bg_color);
        ui.painter().rect_stroke(
            rect,
            s(1.5),
            egui::Stroke::new(s(0.5), ui.visuals().widgets.noninteractive.bg_stroke.color),
            egui::StrokeKind::Inside,
        );
    }
}

fn effect_frame<R>(
    ui: &mut egui::Ui,    title: &str,
    enabled: bool,
    setter: &ParamSetter,
    enabled_param: &BoolParam,
    content: impl FnOnce(&mut egui::Ui) -> R,
) {
    egui::Frame::group(ui.style())
        .fill(egui::Color32::from_rgb(165, 170, 169))
        .stroke(egui::Stroke::new(s(1.0), ui.visuals().widgets.noninteractive.bg_stroke.color))
        .inner_margin(egui::Margin::same(sm(4)))
        .show(ui, |ui| {
            ui.set_width(s(170.0));

            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(title)
                        .strong()
                        .size(s(8.0))
                        .color(ui.visuals().text_color()),
                );

                let button_text = if enabled { "ON" } else { "OFF" };
                if hardware_button(
                    ui, button_text, s(8.0), None,
                    egui::Vec2::ZERO, enabled, false, true, None,
                ) {
                    setter.begin_set_parameter(enabled_param);
                    setter.set_parameter(enabled_param, !enabled);
                    setter.end_set_parameter(enabled_param);
                }
            });

            ui.add_space(s(2.0));
            content(ui);
        });
}

fn reverb_panel(
    ui: &mut egui::Ui,
    params: &HybridSynthParams,
    setter: &ParamSetter,
    state: &mut EditorState,
) {
    effect_frame(
        ui,
        "REVERB",
        params.reverb_enabled.value(),
        setter,
        &params.reverb_enabled,
        |ui| {
            ui.columns(2, |columns| {
                float_knob(
                    &mut columns[0], &params.reverb_size, setter, state,
                    19, "SIZE", 0.0, 100.0, 50.0,
                    "%", "0  50  100", 1.0,
                );

                float_knob(
                    &mut columns[1], &params.reverb_decay, setter, state,
                    20, "DECAY", 0.1, 10.0, 2.5,
                    "s", "0.1  5  10", 1.0,
                );

                float_knob(
                    &mut columns[0], &params.reverb_damping, setter, state,
                    21, "DAMP", 0.0, 100.0, 50.0,
                    "%", "0  50  100", 1.0,
                );

                float_knob(
                    &mut columns[1], &params.reverb_mix, setter, state,
                    22, "MIX", 0.0, 100.0, 25.0,
                    "%", "0  50  100", 1.0,
                );
            });
        },
    );
}

fn delay_panel(
    ui: &mut egui::Ui,
    params: &HybridSynthParams,
    setter: &ParamSetter,
    state: &mut EditorState,
) {
    effect_frame(
        ui,
        "DELAY",
        params.delay_enabled.value(),
        setter,
        &params.delay_enabled,
        |ui| {
            delay_time_control(ui, &params.delay_time, setter);

            ui.columns(2, |columns| {
                float_knob(
                    &mut columns[0], &params.delay_feedback, setter, state,
                    23, "FEEDBACK", 0.0, 95.0, 35.0,
                    "%", "0  50  95", 1.0,
                );

                float_knob(
                    &mut columns[1], &params.delay_stereo, setter, state,
                    24, "STEREO", 0.0, 100.0, 50.0,
                    "%", "0  50  100", 1.0,
                );
            });

            ui.columns(2, |columns| {
                float_knob(
                    &mut columns[0], &params.delay_mix, setter, state,
                    25, "MIX", 0.0, 100.0, 20.0,
                    "%", "0  50  100", 1.0,
                );
            });
        },
    );
}

fn drive_panel(
    ui: &mut egui::Ui,
    params: &HybridSynthParams,
    setter: &ParamSetter,
    state: &mut EditorState,
) {
    effect_frame(
        ui,
        "DRIVE",
        params.drive_enabled.value(),
        setter,
        &params.drive_enabled,
        |ui| {
            ui.columns(2, |columns| {
                float_knob(
                    &mut columns[0], &params.drive_amount, setter, state,
                    26, "DRIVE", 0.0, 24.0, 6.0,
                    "dB", "0  12  24", 1.0,
                );

                float_knob(
                    &mut columns[1], &params.drive_mix, setter, state,
                    27, "MIX", 0.0, 100.0, 100.0,
                    "%", "0  50  100", 1.0,
                );
            });
        },    );
}

fn compressor_panel(    ui: &mut egui::Ui,
    params: &HybridSynthParams,
    setter: &ParamSetter,
    state: &mut EditorState,
) {
    effect_frame(
        ui,
        "COMPRESSOR",
        params.compressor_enabled.value(),
        setter,
        &params.compressor_enabled,
        |ui| {
            ui.columns(2, |columns| {
                float_knob(
                    &mut columns[0], &params.compressor_amount, setter, state,
                    28, "AMOUNT", 0.0, 100.0, 35.0,
                    "%", "0  50  100", 1.0,
                );

                float_knob(
                    &mut columns[1], &params.compressor_mix, setter, state,
                    29, "MIX", 0.0, 100.0, 100.0,
                    "%", "0  50  100", 1.0,
                );
            });
        },
    );
}

fn delay_time_control(
    ui: &mut egui::Ui,
    param: &FloatParam,
    setter: &ParamSetter,
) {
    const DIVISIONS: [&str; 8] = [
        "1/1",
        "1/2",
        "1/4",
        "1/8",
        "1/16",
        "1/8 D",
        "1/4 D",
        "1/8 T",
    ];

    let index = (param.value().round() as usize).min(7);

    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("TIME")
                .strong()
                .size(s(7.5))
                .color(ui.visuals().text_color()),
        );

        if hardware_button(
            ui, DIVISIONS[index], s(9.0), None,
            egui::Vec2::ZERO, false, true, true, None,
        ) {
            let next_index = (index + 1) % DIVISIONS.len();

            setter.begin_set_parameter(param);
            setter.set_parameter(param, next_index as f32);
            setter.end_set_parameter(param);
        }
    });

    ui.add_space(s(2.0));
}


/// Draws a compact, skin-aware hardware button while preserving the
/// caller's requested interaction footprint. Latched controls follow their
/// parameter; momentary controls illuminate only while pressed.
fn hardware_button(
    ui: &mut egui::Ui,
    label: &str,
    font_size: f32,
    fixed_size: Option<egui::Vec2>,
    body_inset: egui::Vec2,
    latched_active: bool,
    momentary: bool,
    enabled: bool,
    custom_colors: Option<(egui::Color32, egui::Color32, egui::Color32, egui::Color32)>,
) -> bool {
    let visuals = ui.visuals().clone();
    let font_id = egui::FontId::proportional(font_size);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font_id.clone(), visuals.text_color());
    let padding = ui.spacing().button_padding;
    let minimum = ui.spacing().interact_size;
    let natural = galley.size() + padding * 2.0;
    let size = fixed_size.unwrap_or(egui::vec2(
        natural.x.max(minimum.x),
        natural.y.max(minimum.y),
    ));
    let sense = if enabled { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let body = rect.shrink2(body_inset);
    let pressed = momentary && response.is_pointer_button_down_on();
    let visual_active = if momentary { pressed } else { latched_active };

    let default_inactive = visuals.widgets.inactive.bg_fill;
    let default_active = visuals.selection.bg_fill;
    let default_text = if visual_active { visuals.widgets.active.fg_stroke.color } else { visuals.text_color() };
    let default_stroke = visuals.widgets.noninteractive.bg_stroke.color;
    let (inactive_fill, active_fill, text_color, stroke_color) =
        custom_colors.unwrap_or((default_inactive, default_active, default_text, default_stroke));
    let fill = if visual_active { active_fill } else { inactive_fill };
    let painter = ui.painter();
    painter.rect_filled(body.translate(egui::vec2(0.0, s(1.0))), s(3.0), egui::Color32::from_black_alpha(75));
    painter.rect_filled(body, s(3.0), fill);
    painter.rect_stroke(body, s(3.0), egui::Stroke::new(s(0.8), stroke_color), egui::StrokeKind::Inside);
    painter.text(body.center(), egui::Align2::CENTER_CENTER, label, font_id, text_color);
    response.clicked()
}

/// Paints a hardware button at an explicitly positioned rectangle. Used by
/// controls whose layout is defined by the module's fixed coordinate grid.
fn hardware_button_at(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    label: &str,
    font_size: f32,
    body_inset: egui::Vec2,
    latched_active: bool,
    momentary: bool,
    enabled: bool,
    id: impl std::hash::Hash,
) -> bool {
    let response = ui.interact(
        rect,
        ui.make_persistent_id(id),
        if enabled { egui::Sense::click() } else { egui::Sense::hover() },
    );
    let visuals = ui.visuals().clone();
    let pressed = momentary && response.is_pointer_button_down_on();
    let visual_active = if momentary { pressed } else { latched_active };
    let body = rect.shrink2(body_inset);
    let fill = if visual_active { visuals.selection.bg_fill } else { visuals.widgets.inactive.bg_fill };
    let text_color = if visual_active { visuals.widgets.active.fg_stroke.color } else { visuals.text_color() };
    let painter = ui.painter();
    painter.rect_filled(body.translate(egui::vec2(0.0, s(1.0))), s(3.0), egui::Color32::from_black_alpha(75));
    painter.rect_filled(body, s(3.0), fill);
    painter.rect_stroke(body, s(3.0), egui::Stroke::new(s(0.8), visuals.widgets.noninteractive.bg_stroke.color), egui::StrokeKind::Inside);
    painter.text(body.center(), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(font_size), text_color);
    response.clicked()
}

/// Draws a centered two-state hardware switch inside its fixed sampler cell.
/// Returns true only for a user click; parameter changes remain the caller's job.
fn sampler_switch(ui: &mut egui::Ui, rect: egui::Rect, label: &str, enabled: bool) -> bool {
    let response = ui.interact(rect, ui.make_persistent_id(("sampler-switch", label)), egui::Sense::click());
    let painter = ui.painter();

    painter.text(
        egui::pos2(rect.center().x, rect.top() + s(8.0)),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(s(7.0)),
        ui.visuals().text_color(),
    );

    let switch_size = egui::vec2(s(39.0).min(rect.width() - s(8.0)), s(15.0));
    let switch_rect = egui::Rect::from_center_size(
        egui::pos2(rect.center().x, rect.center().y + s(6.0)),
        switch_size,
    );
    let fill = if enabled { ui.visuals().selection.bg_fill } else { ui.visuals().widgets.inactive.bg_fill };
    painter.rect_filled(
        switch_rect.translate(egui::vec2(0.0, s(1.0))),
        s(3.0),
        egui::Color32::from_black_alpha(75),
    );
    painter.rect_filled(switch_rect, s(3.0), fill);
    painter.rect_stroke(
        switch_rect,
        s(3.0),
        egui::Stroke::new(s(0.8), ui.visuals().widgets.noninteractive.bg_stroke.color),
        egui::StrokeKind::Inside,
    );
    painter.text(
        switch_rect.center(),
        egui::Align2::CENTER_CENTER,
        if enabled { "ON" } else { "OFF" },
        egui::FontId::monospace(s(7.0)),
        if enabled { ui.visuals().widgets.active.fg_stroke.color } else { ui.visuals().text_color() },
    );

    response.clicked()
}

fn contrasting_text_color(background: egui::Color32) -> egui::Color32 {
    // Use a neutral foreground when a skin's screen colours are too similar.
    // This keeps tiny labels readable across both light and dark palettes.
    let luminance = 0.299 * background.r() as f32
        + 0.587 * background.g() as f32
        + 0.114 * background.b() as f32;
    if luminance >= 145.0 {
        egui::Color32::BLACK
    } else {
        egui::Color32::WHITE
    }
}

fn midi_note_label(note: u8) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    format!("{}{}", NAMES[note as usize % 12], note as i32 / 12 - 1)
}

fn sampler_module(
    ui: &mut egui::Ui,
    bounds: egui::Rect,
    params: &HybridSynthParams,
    setter: &ParamSetter,
    state: &mut EditorState,
    async_executor: &AsyncExecutor<crate::HybridSynth>,
    sample: &Arc<ArcSwapOption<crate::sampler::SampleInstrument>>,
    sampler_monitor: &Arc<crate::sampler::SamplerMonitor>,
    skin: &crate::ui_theme::SkinPalette,
) {
    // The sampler now has the same outer footprint as an oscillator module.
    // Its two five-cell control rows, reserved waveform display and three
    // lower bays are fixed geometry; the Explorer will own sample browsing
    // and audition information later.
    ui.painter().rect_filled(
        bounds,
        s(3.0),
        ui.visuals().widgets.noninteractive.bg_fill,
    );
    ui.painter().rect_stroke(
        bounds,
        s(3.0),
        egui::Stroke::new(
            s(1.0),
            ui.visuals().widgets.noninteractive.bg_stroke.color,
        ),
        egui::StrokeKind::Inside,
    );

    let inner = bounds.shrink(s(6.0));
    let header_height = s(MODULE_HEADER_HEIGHT);
    let cell_gap = s(1.0);
    let row_gap = s(2.0);
    let header_rect = egui::Rect::from_min_size(
        egui::pos2(inner.left() + s(2.0), inner.top() + s(1.0)),
        egui::vec2((inner.width() - s(4.0)).max(0.0), s(18.0)),
    );

    // Keep one immutable instrument snapshot for this GUI frame. The audio
    // thread owns its own block snapshot; the editor only reads sample data.
    let instrument_guard = sample.load();
    let instrument = instrument_guard.as_deref();
    let sample_loaded = instrument.is_some();
    ui.allocate_ui_at_rect(header_rect, |header_ui| {
        header_ui.horizontal(|header_ui| {
            header_ui.label(
                egui::RichText::new("SAMPLER")
                    .strong()
                    .size(s(11.0))
                    .color(header_ui.visuals().text_color()),
            );

            header_ui.with_layout(
                egui::Layout::right_to_left(egui::Align::Center),
                |header_ui| {
                    let button_fill = header_ui.visuals().faint_bg_color;
                    let button_text = header_ui.visuals().text_color();
                    let button_active = header_ui.visuals().selection.bg_fill;
                    let button_stroke =
                        header_ui.visuals().widgets.noninteractive.bg_stroke.color;

                    if hardware_button(
                        header_ui, "REMOVE", s(7.0), None,
                        egui::Vec2::ZERO, false, true, sample_loaded,
                        Some((button_fill, button_active, button_text, button_stroke)),
                    ) {
                        sample.store(None);
                    }

                    if hardware_button(
                        header_ui, "LOAD", s(7.0), None,
                        egui::Vec2::ZERO, false, true, true,
                        Some((button_fill, button_active, button_text, button_stroke)),
                    ) {
                        let executor = async_executor.clone();

                        std::thread::spawn(move || {
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter("Supported audio", &["wav", "mp3", "ogg", "flac"])
                                .pick_file()
                            {
                                match SamplerTask::load_sample(&path) {
                                    Ok(task) => executor.execute_background(task),
                                    Err(error) => eprintln!("Dombre: {error}"),
                                }
                            }
                        });
                    }
                },
            );
        });
    });

    // The recessed display occupies the former two-row control area.
    // The two five-cell rows move below it; all three lower bays retain their
    // original bottom alignment and the module footprint remains unchanged.
    let original_row_height = (s(MODULE_GRID_HEIGHT) - cell_gap * 3.0) / 4.0;
    let display_height = original_row_height * 2.0 + row_gap;
    let display_gap = s(6.0);
    let lower_height = s(
        MODULE_HEIGHT - 12.0 - MODULE_HEADER_HEIGHT - MODULE_GRID_HEIGHT - 6.0,
    );
    let lower_gap = s(6.0);
    let display_top = inner.top() + header_height;
    let waveform_rect = egui::Rect::from_min_size(
        egui::pos2(inner.left(), display_top),
        egui::vec2(inner.width(), display_height),
    );
    let row_width = (inner.width() - cell_gap * 4.0) / 5.0;
    let rows_top = waveform_rect.bottom() + display_gap;
    let rows_bottom = inner.bottom() - lower_height - lower_gap;
    let row_height = ((rows_bottom - rows_top - row_gap) * 0.5).max(0.0);
    let first_row = egui::Rect::from_min_size(
        egui::pos2(inner.left(), rows_top),
        egui::vec2(inner.width(), row_height),
    );
    let second_row = egui::Rect::from_min_size(
        egui::pos2(inner.left(), first_row.bottom() + row_gap),
        egui::vec2(inner.width(), row_height),
    );

    let draw_cell = |ui: &mut egui::Ui, rect: egui::Rect| {
        ui.painter().rect_filled(
            rect,
            s(1.5),
            ui.visuals().faint_bg_color,
        );
        ui.painter().rect_stroke(
            rect,
            s(1.5),
            egui::Stroke::new(
                s(0.5),
                ui.visuals().widgets.noninteractive.bg_stroke.color,
            ),
            egui::StrokeKind::Inside,
        );
    };

    for column in 0..5 {
        let rect = egui::Rect::from_min_size(
            egui::pos2(
                first_row.left() + column as f32 * (row_width + cell_gap),
                first_row.top(),
            ),
            egui::vec2(row_width, first_row.height()),
        );
        draw_cell(ui, rect);

        match column {
            0 => {
                ui.allocate_ui_at_rect(rect.shrink(s(1.0)), |cell_ui| {
                    cell_ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                    float_knob(
                        cell_ui, &params.sampler_level, setter, state, 30,
                        "LEVEL", 0.0, 100.0, 100.0, "%",
                        "0  50  100", 1.0,
                    );
                });
            }
            1 => {
                ui.allocate_ui_at_rect(rect.shrink(s(1.0)), |cell_ui| {
                    cell_ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                    float_knob(
                        cell_ui, &params.sampler_start_offset, setter, state, 31,
                        "START", 0.0, 100.0, 0.0, "%",
                        "0  50  100", 1.0,
                    );
                });
            }
            2 => {
                ui.allocate_ui_at_rect(rect.shrink(s(1.0)), |cell_ui| {
                    cell_ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                    float_knob(
                        cell_ui, &params.sampler_transpose, setter, state, 32,
                        "TRANSPOSE", -12.0, 12.0, 0.0, " st",
                        "-12  0  +12", 1.0,
                    );
                });
            }
            3 => {
                ui.allocate_ui_at_rect(rect.shrink(s(1.0)), |cell_ui| {
                    cell_ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                    float_knob(
                        cell_ui, &params.sampler_octave, setter, state, 33,
                        "OCTAVE", -4.0, 4.0, 0.0, " oct",
                        "-4  0  +4", 1.0,
                    );
                });
            }
            4 => {
                // Stack the two independent sampler switches vertically, matching
                // the Filter ON/OFF and TYPE layout used by oscillator modules.
                let gap = s(0.5);
                let half_height = (rect.height() - gap) * 0.5;
                let phase_rect = egui::Rect::from_min_size(
                    rect.min,
                    egui::vec2(rect.width(), half_height),
                );
                let reverse_rect = egui::Rect::from_min_size(
                    egui::pos2(rect.left(), phase_rect.bottom() + gap),
                    egui::vec2(rect.width(), half_height),
                );

                if sampler_switch_value(
                    ui,
                    phase_rect,
                    "PHASE",
                    if params.sampler_phase_invert.value() { "ON" } else { "OFF" },
                    params.sampler_phase_invert.value(),
                    false,
                    "sampler-phase-invert",
                ) {
                    let enabled = !params.sampler_phase_invert.value();
                    setter.begin_set_parameter(&params.sampler_phase_invert);
                    setter.set_parameter(&params.sampler_phase_invert, enabled);
                    setter.end_set_parameter(&params.sampler_phase_invert);
                }

                if sampler_switch_value(
                    ui,
                    reverse_rect,
                    "REVERSE",
                    if params.sampler_reverse.value() { "ON" } else { "OFF" },
                    params.sampler_reverse.value(),
                    false,
                    "sampler-reverse",
                ) {
                    let enabled = !params.sampler_reverse.value();
                    setter.begin_set_parameter(&params.sampler_reverse);
                    setter.set_parameter(&params.sampler_reverse, enabled);
                    setter.end_set_parameter(&params.sampler_reverse);
                }
            }
            _ => {}
        }
    }

    for column in 0..5 {
        let rect = egui::Rect::from_min_size(
            egui::pos2(
                second_row.left() + column as f32 * (row_width + cell_gap),
                second_row.top(),
            ),
            egui::vec2(row_width, second_row.height()),
        );
        draw_cell(ui, rect);

        match column {
            0 => {
                ui.allocate_ui_at_rect(rect.shrink(s(1.0)), |cell_ui| {
                    cell_ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                    filter_controls_cell(
                        cell_ui,
                        &params.sampler_filter_enabled,
                        &params.sampler_filter_mode,
                        setter,
                        5,
                    );
                });
            }
            1 => {
                ui.allocate_ui_at_rect(rect.shrink(s(1.0)), |cell_ui| {
                    float_knob(cell_ui, &params.sampler_filter_cutoff, setter, state, 34,
                        "CUTOFF", 20.0, 20_000.0, 12_000.0, " Hz", "20  1k  20k", 1.0);
                });
            }
            2 => {
                ui.allocate_ui_at_rect(rect.shrink(s(1.0)), |cell_ui| {
                    float_knob(cell_ui, &params.sampler_filter_resonance, setter, state, 35,
                        "RESONANCE", 0.5, 12.0, 0.707, " Q", ".5  6  12", 1.0);
                });
            }
            3 => {
                ui.allocate_ui_at_rect(rect.shrink(s(1.0)), |cell_ui| {
                    float_knob(cell_ui, &params.sampler_filter_mix, setter, state, 36,
                        "WET / DRY", 0.0, 100.0, 100.0, " %", "0  50  100", 1.0);
                });
            }
            4 => {
                let gap = s(0.5);
                let half_height = (rect.height() - gap) * 0.5;
                let loop_rect = egui::Rect::from_min_size(
                    rect.min,
                    egui::vec2(rect.width(), half_height),
                );
                let mode_rect = egui::Rect::from_min_size(
                    egui::pos2(rect.left(), loop_rect.bottom() + gap),
                    egui::vec2(rect.width(), half_height),
                );
                if sampler_switch_value(
                    ui,
                    loop_rect,
                    "LOOP",
                    if params.sampler_loop_enabled.value() { "ON" } else { "OFF" },
                    params.sampler_loop_enabled.value(),
                    false,
                    "sampler-loop-enable",
                ) {
                    let enabled = !params.sampler_loop_enabled.value();
                    setter.begin_set_parameter(&params.sampler_loop_enabled);
                    setter.set_parameter(&params.sampler_loop_enabled, enabled);
                    setter.end_set_parameter(&params.sampler_loop_enabled);
                    if enabled {
                        state.pending_sampler_loop_start = None;
                    }
                }
                if sampler_switch_value(
                    ui,
                    mode_rect,
                    "MODE",
                    if params.sampler_loop_ping_pong.value() { "PING-PONG" } else { "FORWARD" },
                    params.sampler_loop_ping_pong.value(),
                    false,
                    "sampler-loop-mode",
                ) {
                    let enabled = !params.sampler_loop_ping_pong.value();
                    setter.begin_set_parameter(&params.sampler_loop_ping_pong);
                    setter.set_parameter(&params.sampler_loop_ping_pong, enabled);
                    setter.end_set_parameter(&params.sampler_loop_ping_pong);
                }
            }
            _ => {}
        }
    }

    // Recessed sampler screen: multisample keyboard zones above the selected
    // source waveform. Selecting a zone changes only the display, never playback.
    let painter = ui.painter();
    painter.rect_filled(waveform_rect, s(3.0), skin.screen_bezel);
    painter.rect_stroke(
        waveform_rect,
        s(3.0),
        egui::Stroke::new(s(1.0), skin.knob_edge),
        egui::StrokeKind::Inside,
    );
    let screen_rect = waveform_rect.shrink(s(4.0));
    painter.rect_filled(screen_rect, s(1.5), skin.screen);
    painter.rect_stroke(
        screen_rect,
        s(1.5),
        egui::Stroke::new(s(0.8), skin.screen_ink),
        egui::StrokeKind::Inside,
    );
    painter.line_segment(
        [screen_rect.left_top(), screen_rect.right_top()],
        egui::Stroke::new(s(1.0), skin.screen_ink),
    );
    painter.line_segment(
        [screen_rect.left_top(), screen_rect.left_bottom()],
        egui::Stroke::new(s(1.0), skin.screen_ink),
    );
    painter.line_segment(
        [screen_rect.left_bottom(), screen_rect.right_bottom()],
        egui::Stroke::new(s(1.0), skin.screen_highlight),
    );
    painter.line_segment(
        [screen_rect.right_top(), screen_rect.right_bottom()],
        egui::Stroke::new(s(1.0), skin.screen_highlight),
    );

    if let Some(instrument) = instrument {
        let zone_count = instrument.sample_count();
        if zone_count > 0 {
            state.selected_sampler_zone = state.selected_sampler_zone.min(zone_count - 1);
            let name_rect = egui::Rect::from_min_size(
                screen_rect.min + egui::vec2(s(5.0), s(2.0)),
                egui::vec2(screen_rect.width() - s(10.0), s(12.0)),
            );
            painter.text(
                name_rect.left_center(),
                egui::Align2::LEFT_CENTER,
                format!("{}  ·  {} SAMPLES", instrument.name, zone_count),
                egui::FontId::monospace(s(7.0)),
                skin.screen_ink,
            );

            let zone_top = name_rect.bottom() + s(2.0);
            let zone_height = s(13.0);
            let zone_rect = egui::Rect::from_min_size(
                egui::pos2(screen_rect.left() + s(5.0), zone_top),
                egui::vec2(screen_rect.width() - s(10.0), zone_height),
            );
            for index in 0..zone_count {
                if let (Some(zone), Some((low, high))) =
                    (instrument.zone(index), instrument.zone_range(index))
                {
                    let left = zone_rect.left() + zone_rect.width() * low as f32 / 128.0;
                    let right = zone_rect.left() + zone_rect.width() * (high as f32 + 1.0) / 128.0;
                    let rect = egui::Rect::from_min_max(
                        egui::pos2(left, zone_rect.top()),
                        egui::pos2(right.max(left + s(1.0)), zone_rect.bottom()),
                    );
                    let selected = index == state.selected_sampler_zone;
                    let active = (low..=high).any(|note| sampler_monitor.is_note_active(note));
                    // Active zones use a high-contrast fill against the screen,
                    // rather than a skin accent that may blend into the background.
                    let active_zone_color = contrasting_text_color(skin.screen);
                    let zone_fill = if selected {
                        skin.screen_highlight
                    } else if active {
                        active_zone_color
                    } else {
                        skin.screen_bezel
                    };
                    painter.rect_filled(rect, s(1.0), zone_fill);
                    let zone_outline = if active {
                        contrasting_text_color(zone_fill)
                    } else {
                        skin.screen_ink
                    };
                    painter.rect_stroke(
                        rect,
                        s(1.0),
                        egui::Stroke::new(if active { s(1.2) } else { s(0.5) }, zone_outline),
                        egui::StrokeKind::Inside,
                    );
                    painter.text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        midi_note_label(zone.root_note),
                        egui::FontId::monospace(s(6.0)),
                        contrasting_text_color(zone_fill),
                    );
                    let response = ui.interact(
                        rect,
                        ui.make_persistent_id(("sampler-zone", index)),
                        egui::Sense::click(),
                    );
                    if response.clicked() {
                        state.selected_sampler_zone = index;
                    }
                }
            }

            if let Some(zone) = instrument.zone(state.selected_sampler_zone) {
                let info_top = zone_rect.bottom() + s(2.0);
                let info_rect = egui::Rect::from_min_size(
                    egui::pos2(screen_rect.left() + s(5.0), info_top),
                    egui::vec2(screen_rect.width() - s(10.0), s(10.0)),
                );
                painter.text(
                    info_rect.left_center(),
                    egui::Align2::LEFT_CENTER,
                    format!("{}  ·  ROOT {}", zone.sample.name, midi_note_label(zone.root_note)),
                    egui::FontId::monospace(s(6.5)),
                    skin.screen_ink,
                );

                let wave_top = info_rect.bottom() + s(1.0);
                let wave_rect = egui::Rect::from_min_max(
                    egui::pos2(screen_rect.left() + s(5.0), wave_top),
                    egui::pos2(screen_rect.right() - s(5.0), screen_rect.bottom() - s(5.0)),
                );
                painter.line_segment(
                    [egui::pos2(wave_rect.left(), wave_rect.center().y),
                     egui::pos2(wave_rect.right(), wave_rect.center().y)],
                    egui::Stroke::new(s(0.4), skin.screen_ink),
                );
                let width = wave_rect.width().max(1.0) as usize;
                let data = &zone.sample.left;
                if !data.is_empty() && wave_rect.height() > 2.0 {
                    let stride = (data.len() / width).max(1);
                    for column in 0..width {
                        let start = column.saturating_mul(stride).min(data.len());
                        if start >= data.len() { break; }
                        let end = (start + stride).min(data.len());
                        let (mut minimum, mut maximum) = (1.0_f32, -1.0_f32);
                        for value in &data[start..end] {
                            minimum = minimum.min(*value);
                            maximum = maximum.max(*value);
                        }
                        let x = wave_rect.left() + column as f32;
                        let y1 = wave_rect.center().y - maximum * wave_rect.height() * 0.46;
                        let y2 = wave_rect.center().y - minimum * wave_rect.height() * 0.46;
                        painter.line_segment(
                            [egui::pos2(x, y1), egui::pos2(x, y2)],
                            egui::Stroke::new(s(0.8), skin.screen_ink),
                        );
                    }
                }
                // Shared loop markers are normalized to each sample's own length.
                let loop_enabled = params.sampler_loop_enabled.value();
                let loop_start = params.sampler_loop_start.value().clamp(0.0, 100.0);
                let loop_end = params.sampler_loop_end.value().clamp(0.0, 100.0);
                if loop_enabled {
                    let start_x = wave_rect.left() + wave_rect.width() * loop_start * 0.01;
                    let end_x = wave_rect.left() + wave_rect.width() * loop_end * 0.01;
                    let region = egui::Rect::from_min_max(
                        egui::pos2(start_x.min(end_x), wave_rect.top()),
                        egui::pos2(start_x.max(end_x), wave_rect.bottom()),
                    );
                    painter.rect_filled(region, 0.0, skin.screen_highlight.linear_multiply(0.12));
                    for x in [start_x, end_x] {
                        // Thick boundary rails plus a small central grip make
                        // each edge visually obvious without changing the loop.
                        painter.line_segment(
                            [egui::pos2(x, wave_rect.top()), egui::pos2(x, wave_rect.bottom())],
                            egui::Stroke::new(s(3.5), skin.screen_highlight),
                        );
                        let grip = egui::Rect::from_center_size(
                            egui::pos2(x, wave_rect.center().y),
                            egui::vec2(s(11.0), s(17.0)),
                        );
                        painter.rect_filled(grip, s(2.5), skin.screen_highlight);
                        painter.rect_stroke(
                            grip,
                            s(2.5),
                            egui::Stroke::new(s(0.8), skin.screen_ink),
                            egui::StrokeKind::Inside,
                        );
                    }
                } else if let Some(pending_start) = state.pending_sampler_loop_start {
                    let x = wave_rect.left() + wave_rect.width() * pending_start * 0.01;
                    painter.line_segment(
                        [egui::pos2(x, wave_rect.top()), egui::pos2(x, wave_rect.bottom())],
                        egui::Stroke::new(s(1.2), skin.screen_highlight),
                    );
                }

                // The START knob marks the point where sampler playback begins.
                // Keep this marker independent from the editable loop boundaries.
                let playback_start = params.sampler_start_offset.value().clamp(0.0, 100.0);
                let playback_start_x =
                    wave_rect.left() + wave_rect.width() * playback_start * 0.01;
                painter.line_segment(
                    [
                        egui::pos2(playback_start_x, wave_rect.top() + s(1.0)),
                        egui::pos2(playback_start_x, wave_rect.bottom() - s(1.0)),
                    ],
                    egui::Stroke::new(s(1.5), skin.screen_ink),
                );
                let start_cap = egui::Rect::from_center_size(
                    egui::pos2(playback_start_x, wave_rect.top() + s(3.0)),
                    egui::vec2(s(9.0), s(5.0)),
                );
                painter.rect_filled(start_cap, s(1.0), skin.screen_ink);
                painter.text(
                    egui::pos2(
                        (playback_start_x + s(3.0)).min(wave_rect.right() - s(2.0)),
                        wave_rect.top() + s(1.0),
                    ),
                    egui::Align2::LEFT_TOP,
                    "START",
                    egui::FontId::monospace(s(5.0)),
                    skin.screen_ink,
                );

                // Draw a cursor for each active MIDI note mapped to this zone.
                let selected_root = zone.root_note;
                for note in 0..=127u8 {
                    if sampler_monitor.is_note_active(note)
                        && instrument.sample_for_note(note).1 == selected_root
                    {
                        let position = sampler_monitor.position(note);
                        let x = wave_rect.left() + position * wave_rect.width();
                        painter.line_segment(
                            [egui::pos2(x, wave_rect.top()), egui::pos2(x, wave_rect.bottom())],
                            egui::Stroke::new(s(1.2), skin.screen_highlight),
                        );
                    }
                }

                let loop_status = if loop_enabled {
                    "DRAG REGION TO MOVE · DRAG EDGES TO EDIT"
                } else if state.pending_sampler_loop_start.is_some() {
                    "CLICK TO SET LOOP END"
                } else {
                    "CLICK TWICE TO CREATE LOOP"
                };
                painter.text(
                    wave_rect.left_bottom(),
                    egui::Align2::LEFT_BOTTOM,
                    loop_status,
                    egui::FontId::monospace(s(5.0)),
                    skin.screen_ink,
                );
                painter.text(
                    wave_rect.right_bottom(),
                    egui::Align2::RIGHT_BOTTOM,
                    format!("{:.2}s  ·  {:.1}kHz", zone.sample.duration_seconds, zone.sample.sample_rate / 1000.0),
                    egui::FontId::monospace(s(5.5)),
                    skin.screen_ink,
                );

                // The waveform itself handles creation and drag gestures. With an
                // active loop, the nearest boundary wins; dragging inside the
                // shaded region translates both markers without changing its size.
                let loop_response = ui.interact(
                    wave_rect,
                    ui.make_persistent_id("sampler-loop-waveform"),
                    egui::Sense::click_and_drag(),
                );

                if loop_response.drag_started_by(egui::PointerButton::Primary) && loop_enabled {
                    if let Some(pointer) = loop_response.interact_pointer_pos() {
                        let start_x = wave_rect.left() + wave_rect.width() * loop_start * 0.01;
                        let end_x = wave_rect.left() + wave_rect.width() * loop_end * 0.01;
                        let start_distance = (pointer.x - start_x).abs();
                        let end_distance = (pointer.x - end_x).abs();
                        // Generous hit area around each visible grip.
                        let handle_radius = s(13.0);
                        let in_region = pointer.x >= start_x.min(end_x)
                            && pointer.x <= start_x.max(end_x);
                        state.sampler_loop_drag_mode = if start_distance <= handle_radius
                            && start_distance <= end_distance
                        {
                            1 // start boundary
                        } else if end_distance <= handle_radius {
                            2 // end boundary
                        } else if in_region {
                            3 // move the complete region
                        } else {
                            0
                        };
                        if state.sampler_loop_drag_mode != 0 {
                            state.sampler_loop_drag_pointer_start = pointer.x;
                            state.sampler_loop_drag_start = loop_start;
                            state.sampler_loop_drag_end = loop_end;
                            setter.begin_set_parameter(&params.sampler_loop_start);
                            setter.begin_set_parameter(&params.sampler_loop_end);
                        }
                    }
                }

                if loop_response.dragged_by(egui::PointerButton::Primary)
                    && state.sampler_loop_drag_mode != 0
                {
                    if let Some(pointer) = loop_response.interact_pointer_pos() {
                        let delta = (pointer.x - state.sampler_loop_drag_pointer_start)
                            / wave_rect.width().max(1.0) * 100.0;
                        const MIN_LOOP_GAP_PERCENT: f32 = 0.01;
                        match state.sampler_loop_drag_mode {
                            1 => {
                                let new_start = (state.sampler_loop_drag_start + delta)
                                    .clamp(0.0, state.sampler_loop_drag_end - MIN_LOOP_GAP_PERCENT);
                                setter.set_parameter(&params.sampler_loop_start, new_start);
                            }
                            2 => {
                                let new_end = (state.sampler_loop_drag_end + delta)
                                    .clamp(state.sampler_loop_drag_start + MIN_LOOP_GAP_PERCENT, 100.0);
                                setter.set_parameter(&params.sampler_loop_end, new_end);
                            }
                            3 => {
                                let length = state.sampler_loop_drag_end - state.sampler_loop_drag_start;
                                let new_start = (state.sampler_loop_drag_start + delta)
                                    .clamp(0.0, 100.0 - length);
                                let new_end = new_start + length;
                                setter.set_parameter(&params.sampler_loop_start, new_start);
                                setter.set_parameter(&params.sampler_loop_end, new_end);
                            }
                            _ => {}
                        }
                    }
                }

                if loop_response.drag_stopped_by(egui::PointerButton::Primary)
                    && state.sampler_loop_drag_mode != 0
                {
                    setter.end_set_parameter(&params.sampler_loop_start);
                    setter.end_set_parameter(&params.sampler_loop_end);
                    state.sampler_loop_drag_mode = 0;
                }

                if loop_response.clicked() && !loop_enabled {
                    if let Some(pointer) = loop_response.interact_pointer_pos() {
                        let position = ((pointer.x - wave_rect.left()) / wave_rect.width().max(1.0))
                            .clamp(0.0, 1.0) * 100.0;

                        if let Some(first_click) = state.pending_sampler_loop_start.take() {
                            // The two creation clicks are sorted, so either order works.
                            let mut start = first_click.min(position);
                            let mut end = first_click.max(position);
                            const MIN_LOOP_GAP_PERCENT: f32 = 0.01;
                            if end - start < MIN_LOOP_GAP_PERCENT {
                                if start + MIN_LOOP_GAP_PERCENT <= 100.0 {
                                    end = start + MIN_LOOP_GAP_PERCENT;
                                } else {
                                    start = (end - MIN_LOOP_GAP_PERCENT).max(0.0);
                                }
                            }
                            setter.begin_set_parameter(&params.sampler_loop_start);
                            setter.set_parameter(&params.sampler_loop_start, start);
                            setter.end_set_parameter(&params.sampler_loop_start);
                            setter.begin_set_parameter(&params.sampler_loop_end);
                            setter.set_parameter(&params.sampler_loop_end, end);
                            setter.end_set_parameter(&params.sampler_loop_end);
                            setter.begin_set_parameter(&params.sampler_loop_enabled);
                            setter.set_parameter(&params.sampler_loop_enabled, true);
                            setter.end_set_parameter(&params.sampler_loop_enabled);
                        } else {
                            state.pending_sampler_loop_start = Some(position);
                        }
                    }
                }

                // Reset is an explicit action, separate from loop creation and
                // editing. It restores the full-sample range and disables looping.
                let reset_rect = egui::Rect::from_min_size(
                    egui::pos2(wave_rect.right() - s(34.0), wave_rect.top() + s(1.0)),
                    egui::vec2(s(32.0), s(9.0)),
                );
                let reset_response = ui.interact(
                    reset_rect,
                    ui.make_persistent_id("sampler-loop-reset"),
                    egui::Sense::click(),
                );
                painter.rect_filled(
                    reset_rect,
                    s(1.5),
                    if reset_response.is_pointer_button_down_on() {
                        skin.screen_highlight
                    } else {
                        skin.screen_bezel
                    },
                );
                painter.text(
                    reset_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "RESET",
                    egui::FontId::monospace(s(5.5)),
                    contrasting_text_color(if reset_response.is_pointer_button_down_on() {
                        skin.screen_highlight
                    } else {
                        skin.screen_bezel
                    }),
                );
                if reset_response.clicked() {
                    state.pending_sampler_loop_start = None;
                    state.sampler_loop_drag_mode = 0;
                    setter.begin_set_parameter(&params.sampler_loop_enabled);
                    setter.set_parameter(&params.sampler_loop_enabled, false);
                    setter.end_set_parameter(&params.sampler_loop_enabled);
                    setter.begin_set_parameter(&params.sampler_loop_start);
                    setter.set_parameter(&params.sampler_loop_start, 0.0);
                    setter.end_set_parameter(&params.sampler_loop_start);
                    setter.begin_set_parameter(&params.sampler_loop_end);
                    setter.set_parameter(&params.sampler_loop_end, 100.0);
                    setter.end_set_parameter(&params.sampler_loop_end);
                }
                reset_response.on_hover_text("Reset loop points and disable looping.");
                loop_response.on_hover_text(
                    "Create: click twice. Edit: drag either boundary, or drag inside the shaded region to move it.",
                );
            }
        }
    } else {
        painter.text(
            screen_rect.center(),
            egui::Align2::CENTER_CENTER,
            "NO SAMPLE LOADED",
            egui::FontId::monospace(s(9.0)),
            skin.screen_ink,
        );
    }

    // Lower bays keep the same height and proportions as the oscillator,
    // Global and compact effect modules.
    let lower_rect = egui::Rect::from_min_size(
        egui::pos2(inner.left(), inner.bottom() - lower_height),
        egui::vec2(inner.width(), lower_height),
    );
    let bay_width = (lower_rect.width() - cell_gap * 2.0) / 3.0;
    for (index, label) in ["ADSR 1", "FILTER ADSR", "4-BAND EQ"].iter().enumerate() {
        let rect = egui::Rect::from_min_size(
            egui::pos2(
                lower_rect.left() + index as f32 * (bay_width + cell_gap),
                lower_rect.top(),
            ),
            egui::vec2(bay_width, lower_rect.height()),
        );
        draw_cell(ui, rect);
        if index == 0 {
            amplitude_adsr_bay(ui, rect, AmplitudeAdsrBay {
                enabled: Some(&params.sampler_amp_env_enabled),
                attack: &params.sampler_amp_env_attack,
                decay: &params.sampler_amp_env_decay,
                sustain: &params.sampler_amp_env_sustain,
                release: &params.sampler_amp_env_release,
                id: "sampler",
            }, setter);
        } else if index == 1 {
            filter_adsr_bay(ui, rect, FilterAdsrBay {
                enabled: &params.sampler_filter_env_enabled,
                target_cutoff: &params.sampler_filter_env_target_cutoff,
                attack: &params.sampler_filter_env_attack,
                decay: &params.sampler_filter_env_decay,
                sustain: &params.sampler_filter_env_sustain,
                release: &params.sampler_filter_env_release,
                id: "sampler",
            }, setter);
        } else if index == 2 {
            four_band_eq_bay(ui, rect, EqBay {
                enabled: &params.sampler_eq_enabled,
                bands: [&params.sampler_eq_low, &params.sampler_eq_low_mid, &params.sampler_eq_high_mid, &params.sampler_eq_high],
                id: "sampler",
            }, setter);
        } else {
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                *label,
                skin_header_font_id(ui, s(8.0)),
                ui.visuals().text_color(),
            );
        }
    }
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
    display_multiplier: f32,
) {
    let current = param.value();

    ui.vertical_centered(|ui| {
        ui.label(
            egui::RichText::new(label)
                .strong()
                .size(s(7.5))
                .color(ui.visuals().text_color()),
        );

        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(s(44.0), s(39.0)),
            egui::Sense::click_and_drag(),
        );

        let center = rect.center();
        let painter = ui.painter();

        let normalized =
            ((current - min) / (max - min)).clamp(0.0, 1.0);

        // Rotate the same 270-degree sweep so the midpoint points straight up.
        let start_angle = -225.0_f32.to_radians();
        let end_angle = 45.0_f32.to_radians();

        for tick in 0..=10 {
            let fraction = tick as f32 / 10.0;
            let angle =
                start_angle + fraction * (end_angle - start_angle);

            let direction = egui::vec2(angle.cos(), angle.sin());

            let outer = center + direction * s(18.0);
            let inner = center + direction
                * s(if tick % 5 == 0 { 14.0 } else { 16.0 });

            painter.line_segment(
                [inner, outer],
                egui::Stroke::new(
                    s(if tick % 5 == 0 { 1.5 } else { 0.8 }),
                    ui.visuals().text_color(),
                ),
            );
        }

        painter.circle_filled(
            center + egui::vec2(s(1.0), s(1.5)),
            s(12.5),            egui::Color32::from_gray(95),
        );

        painter.circle_filled(center, s(12.5), ui.visuals().widgets.inactive.bg_fill);

        painter.circle_stroke(            center,
            s(12.5),
            egui::Stroke::new(s(1.0), ui.visuals().widgets.noninteractive.bg_stroke.color),
        );

        painter.circle_stroke(
            center - egui::vec2(0.0, s(0.5)),
            s(10.0),
            egui::Stroke::new(
                s(0.7),
                egui::Color32::from_rgb(245, 245, 238),
            ),
        );

        let angle =
            start_angle + normalized * (end_angle - start_angle);

        let direction = egui::vec2(angle.cos(), angle.sin());

        painter.line_segment(
            [
                center,
                center + direction * s(9.0),
            ],
            egui::Stroke::new(s(1.5), ui.visuals().text_color()),
        );

        painter.circle_filled(center, s(1.5), ui.visuals().text_color());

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

                    let sensitivity = (max - min) / s(150.0);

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

        let value_text = if suffix == "s" {
            format!("{:.1}{}", current * display_multiplier, suffix)
        } else {
            format!("{:.0}{}", current * display_multiplier, suffix)
        };

        ui.label(
            egui::RichText::new(value_text)
                .strong()
                .size(s(8.0))
                .color(ui.visuals().text_color()),
        );

        ui.label(
            egui::RichText::new(scale_hint)
                .size(s(6.0))
                .color(ui.visuals().text_color()),
        );
    });
}


fn oscillator_waveform_screen(
    ui: &mut egui::Ui,
    bounds: egui::Rect,
    oscillator_index: usize,
    waveform: &EnumParam<Waveform>,
    pulse_width: &FloatParam,
    phase: &FloatParam,
    octave: &FloatParam,
    detune: &FloatParam,
    mod_source: &FloatParam,
    mod_rate: &FloatParam,
    mod_amount: &FloatParam,
    mod_destination: &EnumParam<ModDestination>,
    setter: &ParamSetter,
    skin: &crate::ui_theme::SkinPalette,
) {
    // Dedicated side buttons sit outside the display and span its full height.
    // Their palette follows the Sampler's Phase Invert switch styling.
    let painter = ui.painter().clone();
    let button_size = egui::vec2(s(16.0), bounds.height());
    let button_y = bounds.center().y;

    let previous_rect = egui::Rect::from_center_size(
        egui::pos2(bounds.left() + s(10.0), button_y),
        button_size,
    );
    let next_rect = egui::Rect::from_center_size(
        egui::pos2(bounds.right() - s(10.0), button_y),
        button_size,
    );

    let screen_bounds = egui::Rect::from_min_max(
        egui::pos2(bounds.left() + s(22.0), bounds.top()),
        egui::pos2(bounds.right() - s(22.0), bounds.bottom()),
    );
    painter.rect_filled(screen_bounds, s(3.0), skin.screen_bezel);
    painter.rect_stroke(
        screen_bounds,
        s(3.0),
        egui::Stroke::new(s(1.0), skin.knob_edge),
        egui::StrokeKind::Inside,
    );

    let screen = screen_bounds.shrink(s(4.0));
    painter.rect_filled(screen, s(1.5), skin.screen);
    painter.rect_stroke(
        screen,
        s(1.5),
        egui::Stroke::new(s(0.8), skin.screen_ink),
        egui::StrokeKind::Inside,
    );
    painter.line_segment(
        [screen.left_top(), screen.right_top()],
        egui::Stroke::new(s(1.0), skin.screen_ink),
    );
    painter.line_segment(
        [screen.left_top(), screen.left_bottom()],
        egui::Stroke::new(s(1.0), skin.screen_ink),
    );
    painter.line_segment(
        [screen.left_bottom(), screen.right_bottom()],
        egui::Stroke::new(s(1.0), skin.screen_highlight),
    );
    painter.line_segment(
        [screen.right_top(), screen.right_bottom()],
        egui::Stroke::new(s(1.0), skin.screen_highlight),
    );

    let current = waveform.value();
    let title_rect = egui::Rect::from_min_size(
        egui::pos2(screen.left() + s(3.0), screen.top() + s(1.0)),
        egui::vec2((screen.width() - s(6.0)).max(0.0), s(10.0)),
    );
    painter.text(
        title_rect.center(),
        egui::Align2::CENTER_CENTER,
        current.label().to_ascii_uppercase(),
        egui::FontId::monospace(s(7.0)),
        skin.screen_ink,
    );

    let visuals = ui.visuals().clone();
    let previous = ui.interact(
        previous_rect,
        ui.make_persistent_id(("osc-waveform-previous", oscillator_index)),
        egui::Sense::click(),
    );
    let next = ui.interact(
        next_rect,
        ui.make_persistent_id(("osc-waveform-next", oscillator_index)),
        egui::Sense::click(),
    );

    let draw_side_button = |rect: egui::Rect, response: &egui::Response, label: &str| {
        let pressed = response.is_pointer_button_down_on();
        // Hover alone never changes the button appearance; only a held click does.
        let fill = if pressed {
            visuals.selection.bg_fill
        } else {
            visuals.widgets.inactive.bg_fill
        };
        painter.rect_filled(
            rect.translate(egui::vec2(0.0, s(1.0))),
            s(3.0),
            egui::Color32::from_black_alpha(75),
        );
        painter.rect_filled(rect, s(3.0), fill);
        painter.rect_stroke(
            rect,
            s(3.0),
            egui::Stroke::new(s(0.8), visuals.widgets.noninteractive.bg_stroke.color),
            egui::StrokeKind::Inside,
        );
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::monospace(s(11.0)),
            if pressed {
                visuals.widgets.active.fg_stroke.color
            } else {
                visuals.text_color()
            },
        );
    };

    draw_side_button(previous_rect, &previous, "-");
    draw_side_button(next_rect, &next, "+");

    if previous.clicked() {
        let next_index = (current.to_index() + WAVEFORM_COUNT - 1) % WAVEFORM_COUNT;
        setter.begin_set_parameter(waveform);
        setter.set_parameter(waveform, Waveform::from_index(next_index));
        setter.end_set_parameter(waveform);
    }
    previous.on_hover_text("Previous waveform");

    if next.clicked() {
        let next_index = (current.to_index() + 1) % WAVEFORM_COUNT;
        setter.begin_set_parameter(waveform);
        setter.set_parameter(waveform, Waveform::from_index(next_index));
        setter.end_set_parameter(waveform);
    }
    next.on_hover_text("Next waveform");

    // A deterministic 250 ms modulation snapshot keeps this display static.
    // The same DSP equations are used as the audio renderer for the selected
    // modulation destination, without querying or touching the audio thread.
    let modulation_phase = (mod_rate.value().clamp(0.05, 20.0) * 0.25).rem_euclid(1.0);
    let modulation = crate::modulator::signal(modulation_phase, mod_source.value());
    let amount = mod_amount.value().clamp(0.0, 1.0);
    let destination = mod_destination.value();

    let frequency_modulation = if destination == ModDestination::Frequency {
        2.0_f32.powf(modulation * amount * 2.0)
    } else {
        1.0
    };
    let reference_frequency = 261.625565_f32
        * 2.0_f32.powf(detune.value() / 1200.0)
        * 2.0_f32.powf(octave.value())
        * frequency_modulation;
    let sample_rate = 48_000.0_f32;
    let knee = sample_rate * 0.30;
    let ceiling = sample_rate * 0.45;
    let limited_frequency = if reference_frequency <= knee {
        reference_frequency.max(0.0)
    } else {
        knee + (ceiling - knee)
            * ((reference_frequency - knee) / (ceiling - knee)).tanh()
    };
    let phase_increment = limited_frequency / sample_rate;

    let phase_modulation = if destination == ModDestination::Phase {
        modulation * amount * 0.5
    } else {
        0.0
    };
    let amplitude_modulation = if destination == ModDestination::Amplitude {
        (1.0 + modulation * amount).clamp(0.0, 2.0)
    } else {
        1.0
    };

    let plot = egui::Rect::from_min_max(
        egui::pos2(screen.left() + s(3.0), screen.top() + s(14.0)),
        egui::pos2(screen.right() - s(3.0), screen.bottom() - s(5.0)),
    );

    painter.line_segment(
        [egui::pos2(plot.left(), plot.center().y), egui::pos2(plot.right(), plot.center().y)],
        egui::Stroke::new(s(0.45), skin.screen_ink.linear_multiply(0.45)),
    );
    for fraction in [0.25_f32, 0.5, 0.75] {
        let x = egui::lerp(plot.left()..=plot.right(), fraction);
        painter.line_segment(
            [egui::pos2(x, plot.top()), egui::pos2(x, plot.bottom())],
            egui::Stroke::new(s(0.35), skin.screen_ink.linear_multiply(0.25)),
        );
    }

    let mut points = Vec::with_capacity(97);
    for sample_index in 0..=96 {
        let cycle_phase = sample_index as f32 / 96.0;
        let playback_phase = (
            cycle_phase
                + phase.value() / 360.0
                + phase_modulation
        ).rem_euclid(1.0);
        let mut value = current.sample(
            playback_phase,
            phase_increment,
            (pulse_width.value() / 100.0).clamp(0.05, 0.95),
        );

        if destination == ModDestination::WaveShape {
            value = (
                value + modulation * amount * (1.0 - value.abs())
            )
            .clamp(-1.0, 1.0);
        }

        value *= amplitude_modulation;
        let x = egui::lerp(plot.left()..=plot.right(), cycle_phase);
        let y = egui::lerp(plot.bottom()..=plot.top(), (value.clamp(-1.0, 1.0) + 1.0) * 0.5);
        points.push(egui::pos2(x, y));
    }

    painter.add(egui::Shape::line(
        points,
        egui::Stroke::new(s(1.25), skin.screen_highlight),
    ));
}


/// Draws the filter controls using the same recessed hardware-switch design
/// as the Sampler's Phase Invert control, scaled to fit two stacked switches.
fn filter_controls_cell(
    ui: &mut egui::Ui,
    enabled_param: &BoolParam,
    mode_param: &EnumParam<FilterMode>,
    setter: &ParamSetter,
    oscillator_index: usize,
) {
    let bounds = ui.available_rect_before_wrap();
    let enabled = enabled_param.value();
    let mode = mode_param.value();

    let gap = s(0.5);
    let half_height = (bounds.height() - gap) * 0.5;
    let enabled_rect = egui::Rect::from_min_size(
        bounds.min,
        egui::vec2(bounds.width(), half_height),
    );
    let type_rect = egui::Rect::from_min_size(
        egui::pos2(bounds.left(), enabled_rect.bottom() + gap),
        egui::vec2(bounds.width(), half_height),
    );

    if sampler_switch_value(
        ui,
        enabled_rect,
        "FILTER",
        if enabled { "ON" } else { "OFF" },
        enabled,
        false,
        ("osc-filter-enable", oscillator_index),
    ) {
        setter.begin_set_parameter(enabled_param);
        setter.set_parameter(enabled_param, !enabled);
        setter.end_set_parameter(enabled_param);
    }

    if sampler_switch_value(
        ui,
        type_rect,
        "TYPE",
        mode.label(),
        false,
        true,
        ("osc-filter-type", oscillator_index),
    ) {
        let next = (mode.to_index() + 1) % FILTER_MODE_COUNT;
        setter.begin_set_parameter(mode_param);
        setter.set_parameter(mode_param, FilterMode::from_index(next));
        setter.end_set_parameter(mode_param);
    }
}

/// Value-bearing version of the Sampler's hardware switch. The sampler uses
/// the same drawing helper with ON/OFF as its value.
fn sampler_switch_value(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    label: &str,
    value: &str,
    latched_active: bool,
    momentary: bool,
    id: impl std::hash::Hash,
) -> bool {
    let response = ui.interact(
        rect,
        ui.make_persistent_id(id),
        egui::Sense::click(),
    );
    let painter = ui.painter();
    // FILTER is latched and must follow the parameter only. TYPE is momentary
    // and lights while pressed; keeping these states separate avoids a one-frame
    // OFF flash on release while the parameter update is being applied.
    let visual_active = if momentary {
        response.is_pointer_button_down_on()
    } else {
        latched_active
    };

    painter.text(
        egui::pos2(rect.center().x, rect.top() + s(8.0)),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(s(7.0)),
        ui.visuals().text_color(),
    );

    // Match the Sampler Phase Invert hardware switch dimensions and placement.
    let switch_size = egui::vec2(
        s(39.0).min(rect.width() - s(8.0)),
        s(15.0),
    );
    let switch_rect = egui::Rect::from_center_size(
        egui::pos2(rect.center().x, rect.center().y + s(6.0)),
        switch_size,
    );
    let fill = if visual_active {
        ui.visuals().selection.bg_fill
    } else {
        ui.visuals().widgets.inactive.bg_fill
    };

    painter.rect_filled(
        switch_rect.translate(egui::vec2(0.0, s(1.0))),
        s(3.0),
        egui::Color32::from_black_alpha(75),
    );
    painter.rect_filled(switch_rect, s(3.0), fill);
    painter.rect_stroke(
        switch_rect,
        s(3.0),
        egui::Stroke::new(
            s(0.8),
            ui.visuals().widgets.noninteractive.bg_stroke.color,
        ),
        egui::StrokeKind::Inside,
    );
    painter.text(
        switch_rect.center(),
        egui::Align2::CENTER_CENTER,
        value,
        egui::FontId::monospace(s(7.0)),
        if visual_active {
            ui.visuals().widgets.active.fg_stroke.color
        } else {
            ui.visuals().text_color()
        },
    );

    response.clicked()
}

fn waveform_cycle_selector(
    ui: &mut egui::Ui,
    param: &EnumParam<Waveform>,
    setter: &ParamSetter,
) {
    let current_index = param.value().to_index();
    let button_size = egui::vec2(s(14.0), s(20.0));

    ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;

        if hardware_button(
            ui, "‹", s(11.0), Some(button_size), egui::Vec2::ZERO,
            false, true, true, None,
        ) {
            let previous = (current_index + WAVEFORM_COUNT - 1) % WAVEFORM_COUNT;
            setter.begin_set_parameter(param);
            setter.set_parameter(param, Waveform::from_index(previous));
            setter.end_set_parameter(param);
        }

        ui.add_sized(
            egui::vec2(s(34.0), s(20.0)),
            egui::Label::new(
                egui::RichText::new(param.value().label())
                    .strong()
                    .size(s(6.0))
                    .color(ui.visuals().text_color()),
            ),
        );

        if hardware_button(
            ui, "›", s(11.0), Some(button_size), egui::Vec2::ZERO,
            false, true, true, None,
        ) {
            let next = (current_index + 1) % WAVEFORM_COUNT;
            setter.begin_set_parameter(param);
            setter.set_parameter(param, Waveform::from_index(next));
            setter.end_set_parameter(param);
        }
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
    let sweep = std::f32::consts::PI * 1.5;
    let start_angle = -135.0_f32.to_radians();
    let step_angle = sweep / (WAVEFORM_COUNT - 1) as f32;
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(s(36.0), s(36.0)),
        egui::Sense::click_and_drag(),
    );
    let center = rect.center();
    let radius = s(10.5);
    let painter = ui.painter();
    for index in 0..WAVEFORM_COUNT {
        let angle = start_angle + index as f32 * step_angle;
        let direction = egui::vec2(angle.cos(), angle.sin());
        painter.line_segment(
            [center + direction * s(13.0), center + direction * s(16.0)],
            egui::Stroke::new(
                s(1.1),
                if index == current_index { ui.visuals().selection.bg_fill } else { ui.visuals().text_color() },
            ),
        );
    }
    painter.circle_filled(center + egui::vec2(s(1.0), s(1.0)), radius, egui::Color32::from_gray(95));
    painter.circle_filled(center, radius, ui.visuals().widgets.inactive.bg_fill);
    painter.circle_stroke(center, radius, egui::Stroke::new(s(1.0), ui.visuals().widgets.noninteractive.bg_stroke.color));
    let angle = start_angle + current_index as f32 * step_angle;
    let direction = egui::vec2(angle.cos(), angle.sin());
    painter.line_segment([center, center + direction * s(8.0)], egui::Stroke::new(s(1.5), ui.visuals().text_color()));

    if response.drag_started_by(egui::PointerButton::Primary) {
        if let Some(pointer) = response.interact_pointer_pos() {
            let offset = pointer - center;
            state.drag_start_index[oscillator_index] = current_index;
            state.drag_start_pointer[oscillator_index] = pointer;
            state.drag_start_angle[oscillator_index] = offset.y.atan2(offset.x);
            state.drag_mode[oscillator_index] = if offset.length() >= s(12.0) { 1 } else { 0 };
            state.drag_active[oscillator_index] = true;
            setter.begin_set_parameter(param);
        }
    }
    if response.dragged_by(egui::PointerButton::Primary) {
        if let Some(pointer) = response.interact_pointer_pos() {
            let start_index = state.drag_start_index[oscillator_index];
            let start_pointer = state.drag_start_pointer[oscillator_index];
            let delta = pointer - start_pointer;
            if state.drag_mode[oscillator_index] == 0 && delta.length() >= s(2.0) {
                state.drag_mode[oscillator_index] = if delta.x.abs() > delta.y.abs() { 2 } else { 3 };
            }
            let steps = match state.drag_mode[oscillator_index] {
                1 => {
                    let offset = pointer - center;
                    let current_angle = offset.y.atan2(offset.x);
                    let mut angle_delta = current_angle - state.drag_start_angle[oscillator_index];
                    while angle_delta > std::f32::consts::PI { angle_delta -= std::f32::consts::TAU; }
                    while angle_delta < -std::f32::consts::PI { angle_delta += std::f32::consts::TAU; }
                    (angle_delta / step_angle).round() as i32
                }
                2 => (delta.x / s(15.0)).round() as i32,
                3 => (-delta.y / s(15.0)).round() as i32,
                _ => 0,
            };
            let index = (start_index as i32 + steps).clamp(0, WAVEFORM_COUNT as i32 - 1) as usize;
            let new_waveform = Waveform::from_index(index);
            if param.value() != new_waveform { setter.set_parameter(param, new_waveform); }
        }
    }
    if response.drag_stopped_by(egui::PointerButton::Primary) && state.drag_active[oscillator_index] {
        setter.end_set_parameter(param);
        state.drag_active[oscillator_index] = false;
        state.drag_mode[oscillator_index] = 0;
    }
    if response.hovered() {
        let scroll = ui.input(|input| input.raw_scroll_delta.y);
        if scroll.abs() > 0.0 {
            let next_index = if scroll > 0.0 { (current_index + 1).min(WAVEFORM_COUNT - 1) } else { current_index.saturating_sub(1) };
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
    response.on_hover_text("Drag or use the wheel to change waveform. Double-click resets to Saw.");
}