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
    pub name: String, pub palette: SkinPalette, pub font_family: FontFamily,
}
const NEUTRAL: SkinPalette = SkinPalette {
    panel: Color32::from_rgb(145,151,153), module: Color32::from_rgb(185,189,188),
    knob: Color32::from_rgb(218,219,213), knob_edge: Color32::from_rgb(95,99,99),
    cell: Color32::from_rgb(170,175,174), cell_edge: Color32::from_rgb(125,131,130),
    ink: Color32::from_rgb(35,38,38), accent: Color32::from_rgb(45,105,100),
    screen_bezel: Color32::from_rgb(55,66,57), screen: Color32::from_rgb(142,166,105),
    screen_highlight: Color32::from_rgb(190,211,145), screen_ink: Color32::from_rgb(48,69,45),
};

// Embedded only as first-run templates. Runtime palette selection comes from INI files.
const DEFAULT_SKIN_FILES: &[(&str,&str)] = &[
    ("Default", include_str!("../default_skins/Default/skin.ini")),
    ("Jungle", include_str!("../default_skins/Jungle/skin.ini")),
    ("Copper", include_str!("../default_skins/Copper/skin.ini")),
    ("Vintage", include_str!("../default_skins/Vintage/skin.ini")),
    ("Graphite", include_str!("../default_skins/Graphite/skin.ini")),
    ("Cyberpunk", include_str!("../default_skins/Cyberpunk/skin.ini")),
    ("Cyan & Anthracite", include_str!("../default_skins/Cyan & Anthracite/skin.ini")),
    ("Biscuit & Chocolate", include_str!("../default_skins/Biscuit & Chocolate/skin.ini")),
    ("Nebula", include_str!("../default_skins/Nebula/skin.ini")),
    ("Signal Pop", include_str!("../default_skins/Signal Pop/skin.ini")),
    ("Studio Hardware", include_str!("../default_skins/Studio Hardware/skin.ini")),
    ("Arctic Glass", include_str!("../default_skins/Arctic Glass/skin.ini")),
    ("Royal Plum", include_str!("../default_skins/Royal Plum/skin.ini")),
    ("Desert Dusk", include_str!("../default_skins/Desert Dusk/skin.ini")),
];
fn skins_root() -> Option<PathBuf> {
    dirs::document_dir().map(|p| p.join("Dombre").join("skins"))
}
fn skin_ini_filename(folder: &str) -> String {
    let slug = folder.to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect::<String>()
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_");
    format!("skin_{slug}.ini")
}

fn install_missing_defaults(root: &Path) {
    for (folder, contents) in DEFAULT_SKIN_FILES {
        let dir = root.join(folder);
        if fs::create_dir_all(&dir).is_err() {
            continue;
        }

        let target = dir.join(skin_ini_filename(folder));
        if target.exists() {
            continue;
        }

        // Preserve existing A19 installs by renaming the old default filename.
        // This keeps any user edits and avoids loading a duplicate default skin.
        let legacy = dir.join("skin.ini");
        if legacy.exists() {
            let _ = fs::rename(&legacy, &target);
            continue;
        }

        match OpenOptions::new().write(true).create_new(true).open(&target) {
            Ok(mut file) => {
                let _ = file.write_all(contents.as_bytes());
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(_) => {}
        }
    }
}
fn parse_ini(source:&str)->HashMap<(String,String),String>{
    let mut map=HashMap::new(); let mut section=String::new();
    for raw in source.trim_start_matches('\u{feff}').lines(){
        let line=raw.trim();
        if line.is_empty()||line.starts_with(';')||line.starts_with('#'){continue;}
        if line.starts_with('[')&&line.ends_with(']')&&line.len()>2{
            section=line[1..line.len()-1].trim().to_ascii_lowercase(); continue;
        }
        if let Some((k,v))=line.split_once('='){
            let key=k.trim().to_ascii_lowercase();
            if !key.is_empty(){map.insert((section.clone(),key),v.trim().to_string());}
        }
    } map
}
fn value<'a>(m:&'a HashMap<(String,String),String>,s:&str,k:&str)->Option<&'a str>{
    m.get(&(s.to_ascii_lowercase(),k.to_ascii_lowercase())).map(String::as_str)
}
fn parse_colour(raw:&str)->Option<Color32>{
    let h=raw.trim().strip_prefix('#')?;
    let pair=|start:usize| -> Option<u8> {
        u8::from_str_radix(h.get(start..start+2)?,16).ok()
    };
    let (r,g,b,a)=match h.len(){
        6=>(pair(0)?,pair(2)?,pair(4)?,255),
        8=>(pair(0)?,pair(2)?,pair(4)?,pair(6)?),
        _=>return None,
    }; Some(Color32::from_rgba_unmultiplied(r,g,b,a))
}
fn colour(m:&HashMap<(String,String),String>,k:&str,fallback:Color32)->Color32{
    value(m,"Palette",k).and_then(parse_colour).unwrap_or(fallback)
}
fn parse_skin(path:&Path,folder:&str,source:&str)->Option<LoadedSkin>{
    let m=parse_ini(source);
    if !m.keys().any(|(s,_)|s=="palette")&&!value(&m,"Skin","Name").is_some(){return None;}
    let stem=path.file_stem().and_then(|s|s.to_str()).unwrap_or("Skin");
    let name=value(&m,"Skin","Name").filter(|s|!s.trim().is_empty())
        .map(str::to_string).unwrap_or_else(||format!("{folder} / {stem}"));
    let palette=SkinPalette{
        panel:colour(&m,"Panel",NEUTRAL.panel), module:colour(&m,"Module",NEUTRAL.module),
        knob:colour(&m,"Knob",NEUTRAL.knob), knob_edge:colour(&m,"KnobEdge",NEUTRAL.knob_edge),
        cell:colour(&m,"Cell",NEUTRAL.cell), cell_edge:colour(&m,"CellEdge",NEUTRAL.cell_edge),
        ink:colour(&m,"Ink",NEUTRAL.ink), accent:colour(&m,"Accent",NEUTRAL.accent),
        screen_bezel:colour(&m,"ScreenBezel",NEUTRAL.screen_bezel), screen:colour(&m,"Screen",NEUTRAL.screen),
        screen_highlight:colour(&m,"ScreenHighlight",NEUTRAL.screen_highlight),
        screen_ink:colour(&m,"ScreenInk",NEUTRAL.screen_ink),
    };
    let font_family=match value(&m,"Skin","Font").unwrap_or("Proportional").to_ascii_lowercase().as_str(){
        "monospace"=>FontFamily::Monospace,_=>FontFamily::Proportional,
    };
    Some(LoadedSkin{name,palette,font_family})
}
/// Loads every INI in each immediate skin subfolder. One malformed file never
/// prevents sibling INIs or other folders from being loaded.
pub(crate) fn load_external_skins()->Vec<LoadedSkin>{
    let Some(root)=skins_root() else{return vec![LoadedSkin{name:"Default (Documents unavailable)".into(),palette:NEUTRAL,font_family:FontFamily::Proportional}];};
    if fs::create_dir_all(&root).is_ok(){install_missing_defaults(&root);}
    let Ok(entries)=fs::read_dir(&root) else{return vec![LoadedSkin{name:"Default (skin folder unavailable)".into(),palette:NEUTRAL,font_family:FontFamily::Proportional}];};
    let mut folders:Vec<PathBuf>=entries.filter_map(Result::ok).filter_map(|e|{
        e.file_type().ok().filter(|t|t.is_dir()).map(|_|e.path())
    }).collect();
    folders.sort_by(|a, b| {
        let a_name = a.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let b_name = b.file_name().and_then(|n| n.to_str()).unwrap_or("");
        match (a_name.eq_ignore_ascii_case("Default"), b_name.eq_ignore_ascii_case("Default")) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a_name.cmp(b_name),
        }
    });
    let mut loaded=Vec::new();
    for folder in folders{
        let folder_name=folder.file_name().and_then(|s|s.to_str()).unwrap_or("Skin");
        let Ok(entries)=fs::read_dir(&folder) else{continue;};
        let mut files:Vec<PathBuf>=entries.filter_map(Result::ok).map(|e|e.path()).filter(|p|{
            p.extension().and_then(|s|s.to_str()).map(|s|s.eq_ignore_ascii_case("ini")).unwrap_or(false)
        }).collect();
        files.sort();
        for path in files{
            let Ok(contents)=fs::read_to_string(&path) else{continue;};
            if let Some(skin)=parse_skin(&path,folder_name,&contents){loaded.push(skin);}
        }
    }
    if loaded.is_empty(){loaded.push(LoadedSkin{name:"Default (no valid INI found)".into(),palette:NEUTRAL,font_family:FontFamily::Proportional});}
    let mut counts:HashMap<String,usize>=HashMap::new();
    for s in &loaded{*counts.entry(s.name.clone()).or_default()+=1;}
    let mut seen:HashMap<String,usize>=HashMap::new();
    for s in &mut loaded{if counts.get(&s.name).copied().unwrap_or(0)>1{
        let n=seen.entry(s.name.clone()).or_default();*n+=1;s.name=format!("{} ({})",s.name,n);
    }}
    loaded
}
