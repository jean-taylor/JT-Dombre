use nih_plug_egui::egui::{Color32, FontFamily};
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy)]
pub(crate) struct SkinPalette {
    pub panel: Color32, pub module: Color32, pub knob: Color32,
    pub knob_edge: Color32, pub cell: Color32, pub cell_edge: Color32,
    pub ink: Color32, pub accent: Color32, pub screen_bezel: Color32,
    pub screen: Color32, pub screen_highlight: Color32, pub screen_ink: Color32,
}
pub(crate) struct LoadedSkin {
    pub name: String,
    pub palette: SkinPalette,
    pub font_family: FontFamily,
    module_palettes: HashMap<String, SkinPalette>,
}
impl LoadedSkin {
    pub(crate) fn palette_for(&self, module: &str) -> SkinPalette {
        self.module_palettes.get(&module.to_ascii_lowercase()).copied().unwrap_or(self.palette)
    }
}
const NEUTRAL: SkinPalette = SkinPalette {
    panel: Color32::from_rgb(145,151,153), module: Color32::from_rgb(185,189,188),
    knob: Color32::from_rgb(218,219,213), knob_edge: Color32::from_rgb(95,99,99),
    cell: Color32::from_rgb(170,175,174), cell_edge: Color32::from_rgb(125,131,130),
    ink: Color32::from_rgb(35,38,38), accent: Color32::from_rgb(45,105,100),
    screen_bezel: Color32::from_rgb(55,66,57), screen: Color32::from_rgb(142,166,105),
    screen_highlight: Color32::from_rgb(190,211,145), screen_ink: Color32::from_rgb(48,69,45),
};
const COLOUR_KEYS: &[&str] = &[
    "Panel", "Module", "Knob", "KnobEdge", "Cell", "CellEdge", "Ink", "Accent",
    "ScreenBezel", "Screen", "ScreenHighlight", "ScreenInk",
];
const MODULE_SECTIONS: &[&str] = &[
    "OSC1", "OSC2", "OSC3", "OSC4", "Explorer", "Sampler", "PreFX",
    "PreFXMonitoring", "Saturation", "Compressor", "Delay", "Reverb",
    "MasterOut", "MasterOutMonitoring",
];

// Embedded templates are used only to populate the user's Documents folder on first launch.
const DEFAULT_SKIN_FILES: &[(&str,&str)] = &[
    ("Default", include_str!("../default_skins/Default/skin_default.ini")),
    ("Jungle", include_str!("../default_skins/Jungle/skin_jungle.ini")),
    ("Copper", include_str!("../default_skins/Copper/skin_copper.ini")),
    ("Vintage", include_str!("../default_skins/Vintage/skin_vintage.ini")),
    ("Graphite", include_str!("../default_skins/Graphite/skin_graphite.ini")),
    ("Cyberpunk", include_str!("../default_skins/Cyberpunk/skin_cyberpunk.ini")),
    ("Cyan & Anthracite", include_str!("../default_skins/Cyan & Anthracite/skin_cyan_anthracite.ini")),
    ("Biscuit & Chocolate", include_str!("../default_skins/Biscuit & Chocolate/skin_biscuit_chocolate.ini")),
    ("Nebula", include_str!("../default_skins/Nebula/skin_nebula.ini")),
    ("Signal Pop", include_str!("../default_skins/Signal Pop/skin_signal_pop.ini")),
    ("Studio Hardware", include_str!("../default_skins/Studio Hardware/skin_studio_hardware.ini")),
    ("Arctic Glass", include_str!("../default_skins/Arctic Glass/skin_arctic_glass.ini")),
    ("Royal Plum", include_str!("../default_skins/Royal Plum/skin_royal_plum.ini")),
    ("Desert Dusk", include_str!("../default_skins/Desert Dusk/skin_desert_dusk.ini")),
    ("Analog Cream", include_str!("../default_skins/Analog Cream/skin_analog_cream.ini")),
    ("Icebound", include_str!("../default_skins/Icebound/skin_icebound.ini")),
    ("Pastel Arcade", include_str!("../default_skins/Pastel Arcade/skin_pastel_arcade.ini")),
    ("Sakura", include_str!("../default_skins/Sakura/skin_sakura.ini")),
    ("Industrial Gold", include_str!("../default_skins/Industrial Gold/skin_industrial_gold.ini")),
    ("Martinique", include_str!("../default_skins/Martinique/skin_martinique.ini")),
    ("Toxic", include_str!("../default_skins/Toxic/skin_toxic.ini")),
    ("Iron Man", include_str!("../default_skins/Iron Man/skin_iron_man.ini")),
    ("Windombre", include_str!("../default_skins/Windombre/skin_windombre.ini")),
    ("Windombre Modern", include_str!("../default_skins/Windombre Modern/skin_windombre_modern.ini")),
    ("Dombrecraft", include_str!("../default_skins/Dombrecraft/skin_dombrecraft.ini")),
    ("Audombre S1", include_str!("../default_skins/Audombre S1/skin_audombre_s1.ini")),
];

const RETIRED_BUILTIN_SKINS: &[(&str,&str)] = &[
    ("Debug Random", "skin_debug_random.ini"),
    ("Midnight Circuit", "skin_midnight_circuit.ini"),
    ("Oceanic", "skin_oceanic.ini"),
    ("Ember Forge", "skin_ember_forge.ini"),
    ("Forest Canopy", "skin_forest_canopy.ini"),
    ("Ultraviolet", "skin_ultraviolet.ini"),
    ("Mono Studio", "skin_mono_studio.ini"),
    ("Brass & Walnut", "skin_brass_walnut.ini"),
    ("Solar Flare", "skin_solar_flare.ini"),
    ("Deep Sea", "skin_deep_sea.ini"),
    ("Toxic Lime", "skin_toxic_lime.ini"),
    ("Rose Quartz", "skin_rose_quartz.ini"),
    ("Concrete", "skin_concrete.ini"),
    ("Royal Azure", "skin_royal_azure.ini"),
    ("Volcanic Glass", "skin_volcanic_glass.ini"),
    ("Caribbean Night", "skin_caribbean_night.ini"),
    ("Copper Patina", "skin_copper_patina.ini"),
];
fn skins_root() -> Option<PathBuf> {
    dirs::document_dir().map(|p| p.join("Dombre").join("skins"))
}
fn skin_ini_filename(folder: &str) -> String {
    let slug = folder.to_ascii_lowercase().chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect::<String>().split('_').filter(|p| !p.is_empty())
        .collect::<Vec<_>>().join("_");
    format!("skin_{slug}.ini")
}
fn install_missing_defaults(root: &Path) {
    for (folder, contents) in DEFAULT_SKIN_FILES {
        let dir = root.join(folder);
        if fs::create_dir_all(&dir).is_err() { continue; }
        let target = dir.join(skin_ini_filename(folder));
        if target.exists() { continue; }
        let legacy = dir.join("skin.ini");
        if legacy.exists() {
            let _ = fs::rename(&legacy, &target);
            continue;
        }
        match OpenOptions::new().write(true).create_new(true).open(&target) {
            Ok(mut file) => { let _ = file.write_all(contents.as_bytes()); }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(_) => {}
        }
    }
}
fn parse_ini(source: &str) -> HashMap<(String,String),String> {
    let mut map=HashMap::new(); let mut section=String::new();
    for raw in source.trim_start_matches('\u{feff}').lines() {
        let line=raw.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') { continue; }
        if line.starts_with('[') && line.ends_with(']') && line.len()>2 {
            section=line[1..line.len()-1].trim().to_ascii_lowercase(); continue;
        }
        if let Some((k,v))=line.split_once('=') {
            let key=k.trim().to_ascii_lowercase();
            if !key.is_empty() { map.insert((section.clone(),key),v.trim().to_string()); }
        }
    }
    map
}
fn value<'a>(m:&'a HashMap<(String,String),String>,s:&str,k:&str)->Option<&'a str>{
    m.get(&(s.to_ascii_lowercase(),k.to_ascii_lowercase())).map(String::as_str)
}
fn parse_colour(raw:&str)->Option<Color32>{
    let h=raw.trim().strip_prefix('#')?;
    let pair=|start:usize| -> Option<u8> { u8::from_str_radix(h.get(start..start+2)?,16).ok() };
    let (r,g,b,a)=match h.len(){
        6=>(pair(0)?,pair(2)?,pair(4)?,255),
        8=>(pair(0)?,pair(2)?,pair(4)?,pair(6)?),
        _=>return None,
    };
    Some(Color32::from_rgba_unmultiplied(r,g,b,a))
}
fn palette_from_section(m:&HashMap<(String,String),String>, section:&str, fallback:SkinPalette)->SkinPalette {
    let get=|key:&str, base:Color32| -> Color32 {
        match value(m,section,key) {
            Some(raw) if raw.eq_ignore_ascii_case("nil") => base,
            Some(raw) => parse_colour(raw).unwrap_or(base),
            None => base,
        }
    };
    SkinPalette {
        panel:get("Panel",fallback.panel), module:get("Module",fallback.module),
        knob:get("Knob",fallback.knob), knob_edge:get("KnobEdge",fallback.knob_edge),
        cell:get("Cell",fallback.cell), cell_edge:get("CellEdge",fallback.cell_edge),
        ink:get("Ink",fallback.ink), accent:get("Accent",fallback.accent),
        screen_bezel:get("ScreenBezel",fallback.screen_bezel), screen:get("Screen",fallback.screen),
        screen_highlight:get("ScreenHighlight",fallback.screen_highlight),
        screen_ink:get("ScreenInk",fallback.screen_ink),
    }
}
fn parse_skin(path:&Path,folder:&str,source:&str)->Option<LoadedSkin>{
    let m=parse_ini(source);
    if !m.keys().any(|(s,_)|s=="palette") && value(&m,"Skin","Name").is_none(){return None;}
    let stem=path.file_stem().and_then(|s|s.to_str()).unwrap_or("Skin");
    let name=value(&m,"Skin","Name").filter(|s|!s.trim().is_empty())
        .map(str::to_string).unwrap_or_else(||format!("{folder} / {stem}"));
    let palette=palette_from_section(&m,"Palette",NEUTRAL);
    let mut module_palettes=HashMap::new();
    for section in MODULE_SECTIONS {
        module_palettes.insert(section.to_ascii_lowercase(),palette_from_section(&m,section,palette));
    }
    // Font is a global skin property. nil, missing, or unknown values use Proportional.
    let font_family=match value(&m,"Skin","Font").unwrap_or("nil").trim().to_ascii_lowercase().as_str(){
        "monospace"=>FontFamily::Monospace,
        "roboto"=>FontFamily::Name(std::sync::Arc::from("Roboto")),
        "oswald"=>FontFamily::Name(std::sync::Arc::from("Oswald")),
        "orbitron"=>FontFamily::Name(std::sync::Arc::from("Orbitron")),
        "rajdhani"=>FontFamily::Name(std::sync::Arc::from("Rajdhani")),
        "ibmplexmono" | "ibm plex mono"=>FontFamily::Name(std::sync::Arc::from("IBM Plex Mono")),
        "audiowide"=>FontFamily::Name(std::sync::Arc::from("Audiowide")),
        "chakrapetch" | "chakra petch"=>FontFamily::Name(std::sync::Arc::from("Chakra Petch")),
        "exo2" | "exo 2"=>FontFamily::Name(std::sync::Arc::from("Exo 2")),
        "sharetechmono" | "share tech mono"=>FontFamily::Name(std::sync::Arc::from("Share Tech Mono")),
        "barlowcondensed" | "barlow condensed"=>FontFamily::Name(std::sync::Arc::from("Barlow Condensed")),
        "silkscreen"=>FontFamily::Name(std::sync::Arc::from("Silkscreen")),
        _=>FontFamily::Proportional,
    };
    Some(LoadedSkin{name,palette,font_family,module_palettes})
}
/// Loads each INI independently. Missing, malformed, or invalid values safely inherit.
pub(crate) fn load_external_skins()->Vec<LoadedSkin>{
    let fallback=||vec![LoadedSkin{name:"Default (skin folder unavailable)".into(),palette:NEUTRAL,
        font_family:FontFamily::Proportional,module_palettes:HashMap::new()}];
    let Some(root)=skins_root() else{return fallback();};
    if fs::create_dir_all(&root).is_ok(){install_missing_defaults(&root);}
    let Ok(entries)=fs::read_dir(&root) else{return fallback();};
    let mut folders:Vec<PathBuf>=entries.filter_map(Result::ok).filter_map(|e|
        e.file_type().ok().filter(|t|t.is_dir()).map(|_|e.path())).collect();
    folders.sort_by(|a,b|{
        let an=a.file_name().and_then(|n|n.to_str()).unwrap_or("");
        let bn=b.file_name().and_then(|n|n.to_str()).unwrap_or("");
        match (an.eq_ignore_ascii_case("Default"),bn.eq_ignore_ascii_case("Default")){
            (true,false)=>std::cmp::Ordering::Less,(false,true)=>std::cmp::Ordering::Greater,_=>an.cmp(bn)
        }
    });
    let mut loaded=Vec::new();
    for folder in folders {
        let folder_name=folder.file_name().and_then(|s|s.to_str()).unwrap_or("Skin");
        // Reserved authoring kit is not a selectable skin.
        if folder_name.eq_ignore_ascii_case("template") { continue; }
        let Ok(entries)=fs::read_dir(&folder) else{continue;};
        let mut files:Vec<PathBuf>=entries.filter_map(Result::ok).map(|e|e.path()).filter(|p|
            p.extension().and_then(|s|s.to_str()).map(|s|s.eq_ignore_ascii_case("ini")).unwrap_or(false)
        ).collect();
        files.sort();
        for path in files {
            let filename = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if RETIRED_BUILTIN_SKINS.iter().any(|(folder, file)|
                folder.eq_ignore_ascii_case(folder_name) && file.eq_ignore_ascii_case(filename)
            ) { continue; }
            let Ok(contents)=fs::read_to_string(&path) else{continue;};
            if let Some(skin)=parse_skin(&path,folder_name,&contents){loaded.push(skin);}
        }
    }
    if loaded.is_empty(){loaded.push(LoadedSkin{name:"Default (no valid INI found)".into(),palette:NEUTRAL,
        font_family:FontFamily::Proportional,module_palettes:HashMap::new()});}
    let mut counts:HashMap<String,usize>=HashMap::new();
    for s in &loaded{*counts.entry(s.name.clone()).or_default()+=1;}
    let mut seen:HashMap<String,usize>=HashMap::new();
    for s in &mut loaded{if counts.get(&s.name).copied().unwrap_or(0)>1{
        let n=seen.entry(s.name.clone()).or_default();*n+=1;s.name=format!("{} ({})",s.name,n);
    }}
    loaded
}
