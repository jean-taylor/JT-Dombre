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
    pub screen_bezel: Color32,
    pub screen: Color32,
    pub screen_highlight: Color32,
    pub screen_ink: Color32,
}

pub(crate) const SKIN_NAMES: [&str; 14] = [
    "Default",
    "Jungle",
    "Copper",
    "Vintage",
    "Graphite",
    "Cyberpunk",
    "Cyan & Anthracite",
    "Biscuit & Chocolate",
    "Nebula",
    "Signal Pop",
    "Studio Hardware",
    "Arctic Glass",
    "Royal Plum",
    "Desert Dusk",
];

pub(crate) const SKINS: [SkinPalette; 14] = [
    // 0 — Default: neutral light hardware panel.
    SkinPalette {
        panel: Color32::from_rgb(145, 151, 153),
        module: Color32::from_rgb(185, 189, 188),
        knob: Color32::from_rgb(218, 219, 213),
        knob_edge: Color32::from_rgb(95, 99, 99),
        cell: Color32::from_rgb(170, 175, 174),
        cell_edge: Color32::from_rgb(125, 131, 130),
        ink: Color32::from_rgb(35, 38, 38),
        accent: Color32::from_rgb(45, 105, 100),
        screen_bezel: Color32::from_rgb(55, 66, 57),
        screen: Color32::from_rgb(142, 166, 105),
        screen_highlight: Color32::from_rgb(190, 211, 145),
        screen_ink: Color32::from_rgb(48, 69, 45),
    },
    // 1 — Jungle: deep foliage and muted lime.
    SkinPalette {
        panel: Color32::from_rgb(39, 61, 48),
        module: Color32::from_rgb(65, 91, 67),
        knob: Color32::from_rgb(193, 205, 166),
        knob_edge: Color32::from_rgb(35, 54, 42),
        cell: Color32::from_rgb(47, 68, 53),
        cell_edge: Color32::from_rgb(35, 54, 42),
        ink: Color32::from_rgb(232, 237, 215),
        accent: Color32::from_rgb(153, 183, 91),
        screen_bezel: Color32::from_rgb(27, 43, 33),
        screen: Color32::from_rgb(105, 139, 75),
        screen_highlight: Color32::from_rgb(157, 188, 111),
        screen_ink: Color32::from_rgb(25, 48, 31),
    },
    // 2 — Copper: warm metal, dark umber and copper accent.
    SkinPalette {
        panel: Color32::from_rgb(65, 48, 40),
        module: Color32::from_rgb(104, 73, 55),
        knob: Color32::from_rgb(222, 187, 145),
        knob_edge: Color32::from_rgb(69, 43, 32),
        cell: Color32::from_rgb(79, 54, 42),
        cell_edge: Color32::from_rgb(69, 43, 32),
        ink: Color32::from_rgb(245, 229, 207),
        accent: Color32::from_rgb(205, 119, 65),
        screen_bezel: Color32::from_rgb(49, 31, 25),
        screen: Color32::from_rgb(156, 111, 75),
        screen_highlight: Color32::from_rgb(207, 159, 111),
        screen_ink: Color32::from_rgb(62, 39, 27),
    },
    // 3 — Vintage: olive-grey and aged brass.
    SkinPalette {
        panel: Color32::from_rgb(69, 65, 57),
        module: Color32::from_rgb(112, 103, 85),
        knob: Color32::from_rgb(218, 204, 172),
        knob_edge: Color32::from_rgb(65, 58, 47),
        cell: Color32::from_rgb(84, 77, 64),
        cell_edge: Color32::from_rgb(65, 58, 47),
        ink: Color32::from_rgb(245, 235, 211),
        accent: Color32::from_rgb(174, 143, 88),
        screen_bezel: Color32::from_rgb(43, 40, 32),
        screen: Color32::from_rgb(145, 137, 91),
        screen_highlight: Color32::from_rgb(190, 180, 126),
        screen_ink: Color32::from_rgb(54, 51, 34),
    },
    // 4 — Graphite: industrial charcoal with cool steel.
    SkinPalette {
        panel: Color32::from_rgb(35, 38, 44),
        module: Color32::from_rgb(58, 63, 72),
        knob: Color32::from_rgb(177, 185, 194),
        knob_edge: Color32::from_rgb(24, 27, 32),
        cell: Color32::from_rgb(43, 48, 57),
        cell_edge: Color32::from_rgb(24, 27, 32),
        ink: Color32::from_rgb(226, 231, 238),
        accent: Color32::from_rgb(105, 155, 194),
        screen_bezel: Color32::from_rgb(12, 16, 22),
        screen: Color32::from_rgb(80, 104, 119),
        screen_highlight: Color32::from_rgb(143, 174, 189),
        screen_ink: Color32::from_rgb(14, 25, 33),
    },
    // 5 — Cyberpunk: near-black surfaces with neon magenta and violet.
    SkinPalette {
        panel: Color32::from_rgb(19, 17, 31),
        module: Color32::from_rgb(38, 31, 57),
        knob: Color32::from_rgb(224, 211, 241),
        knob_edge: Color32::from_rgb(12, 10, 23),
        cell: Color32::from_rgb(27, 21, 43),
        cell_edge: Color32::from_rgb(12, 10, 23),
        ink: Color32::from_rgb(244, 235, 255),
        accent: Color32::from_rgb(239, 63, 190),
        screen_bezel: Color32::from_rgb(9, 7, 19),
        screen: Color32::from_rgb(75, 49, 103),
        screen_highlight: Color32::from_rgb(149, 91, 190),
        screen_ink: Color32::from_rgb(239, 218, 255),
    },
    // 6 — Cyan & Anthracite: charcoal with a bright cyan accent.
    SkinPalette {
        panel: Color32::from_rgb(36, 43, 48),
        module: Color32::from_rgb(57, 68, 74),
        knob: Color32::from_rgb(194, 210, 211),
        knob_edge: Color32::from_rgb(22, 29, 33),
        cell: Color32::from_rgb(43, 54, 60),
        cell_edge: Color32::from_rgb(22, 29, 33),
        ink: Color32::from_rgb(230, 242, 243),
        accent: Color32::from_rgb(44, 205, 220),
        screen_bezel: Color32::from_rgb(12, 21, 25),
        screen: Color32::from_rgb(47, 105, 112),
        screen_highlight: Color32::from_rgb(93, 193, 201),
        screen_ink: Color32::from_rgb(221, 250, 250),
    },
    // 7 — Biscuit & Chocolate: warm beige surfaces and deep brown lettering.
    SkinPalette {
        panel: Color32::from_rgb(207, 190, 163),
        module: Color32::from_rgb(232, 218, 193),
        knob: Color32::from_rgb(246, 237, 218),
        knob_edge: Color32::from_rgb(91, 61, 43),
        cell: Color32::from_rgb(216, 198, 169),
        cell_edge: Color32::from_rgb(153, 125, 94),
        ink: Color32::from_rgb(66, 43, 31),
        accent: Color32::from_rgb(133, 78, 49),
        screen_bezel: Color32::from_rgb(73, 49, 34),
        screen: Color32::from_rgb(190, 158, 119),
        screen_highlight: Color32::from_rgb(229, 204, 163),
        screen_ink: Color32::from_rgb(77, 48, 32),
    },
    // 8 — Nebula: deep space blue, lavender controls and plasma violet.
    SkinPalette {
        panel: Color32::from_rgb(18, 27, 54),
        module: Color32::from_rgb(35, 47, 82),
        knob: Color32::from_rgb(195, 190, 232),
        knob_edge: Color32::from_rgb(9, 15, 35),
        cell: Color32::from_rgb(25, 36, 69),
        cell_edge: Color32::from_rgb(9, 15, 35),
        ink: Color32::from_rgb(235, 234, 255),
        accent: Color32::from_rgb(133, 104, 238),
        screen_bezel: Color32::from_rgb(9, 13, 33),
        screen: Color32::from_rgb(67, 75, 128),
        screen_highlight: Color32::from_rgb(131, 135, 205),
        screen_ink: Color32::from_rgb(239, 231, 255),
    },
    // 9 — Signal Pop: deliberately high-contrast navy, white and hot pink.
    SkinPalette {
        panel: Color32::from_rgb(13, 23, 48),
        module: Color32::from_rgb(27, 42, 75),
        knob: Color32::from_rgb(250, 244, 250),
        knob_edge: Color32::from_rgb(5, 10, 25),
        cell: Color32::from_rgb(18, 32, 62),
        cell_edge: Color32::from_rgb(5, 10, 25),
        ink: Color32::from_rgb(255, 255, 255),
        accent: Color32::from_rgb(255, 54, 137),
        screen_bezel: Color32::from_rgb(5, 10, 25),
        screen: Color32::from_rgb(43, 69, 111),
        screen_highlight: Color32::from_rgb(92, 139, 190),
        screen_ink: Color32::from_rgb(255, 255, 255),
    },
    // 10 — Studio Hardware: generic rack gear, dark steel and amber LEDs.
    SkinPalette {
        panel: Color32::from_rgb(47, 51, 54),
        module: Color32::from_rgb(79, 84, 87),
        knob: Color32::from_rgb(190, 194, 190),
        knob_edge: Color32::from_rgb(27, 30, 32),
        cell: Color32::from_rgb(57, 62, 65),
        cell_edge: Color32::from_rgb(27, 30, 32),
        ink: Color32::from_rgb(244, 241, 229),
        accent: Color32::from_rgb(238, 164, 54),
        screen_bezel: Color32::from_rgb(24, 27, 28),
        screen: Color32::from_rgb(91, 112, 93),
        screen_highlight: Color32::from_rgb(160, 183, 139),
        screen_ink: Color32::from_rgb(25, 42, 30),
    },
    // 11 — Arctic Glass: pale blue-grey surfaces and deep navy text.
    SkinPalette {
        panel: Color32::from_rgb(166, 190, 205),
        module: Color32::from_rgb(211, 226, 234),
        knob: Color32::from_rgb(242, 249, 250),
        knob_edge: Color32::from_rgb(67, 94, 112),
        cell: Color32::from_rgb(187, 207, 218),
        cell_edge: Color32::from_rgb(112, 143, 160),
        ink: Color32::from_rgb(27, 48, 63),
        accent: Color32::from_rgb(49, 133, 171),
        screen_bezel: Color32::from_rgb(54, 76, 91),
        screen: Color32::from_rgb(151, 190, 207),
        screen_highlight: Color32::from_rgb(211, 235, 243),
        screen_ink: Color32::from_rgb(31, 60, 78),
    },
    // 12 — Royal Plum: aubergine and soft rose-gold.
    SkinPalette {
        panel: Color32::from_rgb(54, 32, 56),
        module: Color32::from_rgb(83, 52, 83),
        knob: Color32::from_rgb(224, 194, 207),
        knob_edge: Color32::from_rgb(31, 17, 34),
        cell: Color32::from_rgb(65, 40, 68),
        cell_edge: Color32::from_rgb(31, 17, 34),
        ink: Color32::from_rgb(249, 231, 240),
        accent: Color32::from_rgb(204, 119, 160),
        screen_bezel: Color32::from_rgb(34, 18, 38),
        screen: Color32::from_rgb(137, 83, 125),
        screen_highlight: Color32::from_rgb(204, 142, 174),
        screen_ink: Color32::from_rgb(255, 229, 242),
    },
    // 13 — Desert Dusk: sand, terracotta and deep blue-grey.
    SkinPalette {
        panel: Color32::from_rgb(93, 75, 67),
        module: Color32::from_rgb(133, 104, 86),
        knob: Color32::from_rgb(225, 203, 169),
        knob_edge: Color32::from_rgb(56, 45, 42),
        cell: Color32::from_rgb(107, 83, 72),
        cell_edge: Color32::from_rgb(56, 45, 42),
        ink: Color32::from_rgb(250, 237, 213),
        accent: Color32::from_rgb(213, 126, 85),
        screen_bezel: Color32::from_rgb(48, 39, 36),
        screen: Color32::from_rgb(167, 130, 95),
        screen_highlight: Color32::from_rgb(219, 180, 137),
        screen_ink: Color32::from_rgb(59, 47, 42),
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
        4 | 5 | 6 | 8 | 9 | 10 => nih_plug_egui::egui::FontFamily::Monospace,
        _ => nih_plug_egui::egui::FontFamily::Proportional,
    }
}
