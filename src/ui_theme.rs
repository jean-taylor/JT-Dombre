use nih_plug_egui::egui::Color32;

/// Appearance-only palettes. This module deliberately contains no layout,
/// widget, parameter, or audio-processing logic.
#[derive(Clone, Copy)]
pub(crate) struct SkinPalette {
    pub panel: Color32,
    pub module: Color32,
    pub knob: Color32,
    pub knob_edge: Color32,
    pub cell: Color32,
    pub cell_edge: Color32,
    pub ink: Color32,
    pub accent: Color32,
}

pub(crate) const SKIN_NAMES: [&str; 7] = [
    "Default",
    "Jungle",
    "Copper",
    "Vintage",
    "Graphite",
    "Cyberpunk",
    "Cyan & Anthracite",
];

pub(crate) const SKINS: [SkinPalette; 7] = [
    SkinPalette {
        panel: Color32::from_rgb(145, 151, 153),
        module: Color32::from_rgb(185, 189, 188),
        knob: Color32::from_rgb(218, 219, 213),
        knob_edge: Color32::from_rgb(95, 99, 99),
        cell: Color32::from_rgb(170, 175, 174),
        cell_edge: Color32::from_rgb(125, 131, 130),
        ink: Color32::from_rgb(35, 38, 38),
        accent: Color32::from_rgb(45, 105, 100),
    },
    SkinPalette {
        panel: Color32::from_rgb(39, 61, 48),
        module: Color32::from_rgb(65, 91, 67),
        knob: Color32::from_rgb(193, 205, 166),
        knob_edge: Color32::from_rgb(35, 54, 42),
        cell: Color32::from_rgb(47, 68, 53),
        cell_edge: Color32::from_rgb(35, 54, 42),
        ink: Color32::from_rgb(232, 237, 215),
        accent: Color32::from_rgb(153, 183, 91),
    },
    SkinPalette {
        panel: Color32::from_rgb(65, 48, 40),
        module: Color32::from_rgb(104, 73, 55),
        knob: Color32::from_rgb(222, 187, 145),
        knob_edge: Color32::from_rgb(69, 43, 32),
        cell: Color32::from_rgb(79, 54, 42),
        cell_edge: Color32::from_rgb(69, 43, 32),
        ink: Color32::from_rgb(245, 229, 207),
        accent: Color32::from_rgb(205, 119, 65),
    },
    SkinPalette {
        panel: Color32::from_rgb(69, 65, 57),
        module: Color32::from_rgb(112, 103, 85),
        knob: Color32::from_rgb(218, 204, 172),
        knob_edge: Color32::from_rgb(65, 58, 47),
        cell: Color32::from_rgb(84, 77, 64),
        cell_edge: Color32::from_rgb(65, 58, 47),
        ink: Color32::from_rgb(245, 235, 211),
        accent: Color32::from_rgb(174, 143, 88),
    },
    SkinPalette {
        panel: Color32::from_rgb(35, 38, 44),
        module: Color32::from_rgb(58, 63, 72),
        knob: Color32::from_rgb(177, 185, 194),
        knob_edge: Color32::from_rgb(24, 27, 32),
        cell: Color32::from_rgb(43, 48, 57),
        cell_edge: Color32::from_rgb(24, 27, 32),
        ink: Color32::from_rgb(226, 231, 238),
        accent: Color32::from_rgb(105, 155, 194),
    },
    // Cyberpunk: near-black surfaces with neon magenta and electric violet.
    SkinPalette {
        panel: Color32::from_rgb(19, 17, 31),
        module: Color32::from_rgb(38, 31, 57),
        knob: Color32::from_rgb(224, 211, 241),
        knob_edge: Color32::from_rgb(12, 10, 23),
        cell: Color32::from_rgb(27, 21, 43),
        cell_edge: Color32::from_rgb(12, 10, 23),
        ink: Color32::from_rgb(244, 235, 255),
        accent: Color32::from_rgb(239, 63, 190),
    },
    // Cyan & Anthracite: restrained charcoal with a bright cyan accent.
    SkinPalette {
        panel: Color32::from_rgb(36, 43, 48),
        module: Color32::from_rgb(57, 68, 74),
        knob: Color32::from_rgb(194, 210, 211),
        knob_edge: Color32::from_rgb(22, 29, 33),
        cell: Color32::from_rgb(43, 54, 60),
        cell_edge: Color32::from_rgb(22, 29, 33),
        ink: Color32::from_rgb(230, 242, 243),
        accent: Color32::from_rgb(44, 205, 220),
    },
];

pub(crate) fn palette(index: usize) -> &'static SkinPalette {
    &SKINS[index % SKINS.len()]
}

/// Uses egui's built-in font families so skins can change typography without
/// bundling external font files. Cyberpunk and the technical cyan theme use
/// monospace; the other skins keep the proportional family.
pub(crate) fn font_family(index: usize) -> nih_plug_egui::egui::FontFamily {
    match index % SKINS.len() {
        4 | 5 | 6 => nih_plug_egui::egui::FontFamily::Monospace,
        _ => nih_plug_egui::egui::FontFamily::Proportional,
    }
}
