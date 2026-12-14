use nih_plug_egui::egui::Color32;

/// Appearance-only palettes. This module deliberately contains no layout,
/// widget, parameter, or audio-processing logic.
#[derive(Clone, Copy)]
pub(crate) struct SkinPalette {
    pub panel: Color32,
    pub module: Color32,
    pub knob: Color32,
    pub knob_edge: Color32,
    pub ink: Color32,
    pub accent: Color32,
}

pub(crate) const SKIN_NAMES: [&str; 5] = [
    "Default",
    "Jungle",
    "Copper",
    "Vintage",
    "Graphite",
];

pub(crate) const SKINS: [SkinPalette; 5] = [
    SkinPalette {
        panel: Color32::from_rgb(145, 151, 153),
        module: Color32::from_rgb(185, 189, 188),
        knob: Color32::from_rgb(218, 219, 213),
        knob_edge: Color32::from_rgb(95, 99, 99),
        ink: Color32::from_rgb(35, 38, 38),
        accent: Color32::from_rgb(45, 105, 100),
    },
    SkinPalette {
        panel: Color32::from_rgb(39, 61, 48),
        module: Color32::from_rgb(65, 91, 67),
        knob: Color32::from_rgb(193, 205, 166),
        knob_edge: Color32::from_rgb(35, 54, 42),
        ink: Color32::from_rgb(232, 237, 215),
        accent: Color32::from_rgb(153, 183, 91),
    },
    SkinPalette {
        panel: Color32::from_rgb(65, 48, 40),
        module: Color32::from_rgb(104, 73, 55),
        knob: Color32::from_rgb(222, 187, 145),
        knob_edge: Color32::from_rgb(69, 43, 32),
        ink: Color32::from_rgb(245, 229, 207),
        accent: Color32::from_rgb(205, 119, 65),
    },
    SkinPalette {
        panel: Color32::from_rgb(69, 65, 57),
        module: Color32::from_rgb(112, 103, 85),
        knob: Color32::from_rgb(218, 204, 172),
        knob_edge: Color32::from_rgb(65, 58, 47),
        ink: Color32::from_rgb(245, 235, 211),
        accent: Color32::from_rgb(174, 143, 88),
    },
    SkinPalette {
        panel: Color32::from_rgb(35, 38, 44),
        module: Color32::from_rgb(58, 63, 72),
        knob: Color32::from_rgb(177, 185, 194),
        knob_edge: Color32::from_rgb(24, 27, 32),
        ink: Color32::from_rgb(226, 231, 238),
        accent: Color32::from_rgb(105, 155, 194),
    },
];

pub(crate) fn palette(index: usize) -> &'static SkinPalette {
    &SKINS[index % SKINS.len()]
}
