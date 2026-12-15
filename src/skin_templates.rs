use std::{fs::{self, OpenOptions}, io::Write};

const MODULES: &[(&str, &str, bool)] = &[
    ("OSC1","osc1",true),("OSC2","osc2",true),("OSC3","osc3",true),("OSC4","osc4",true),
    ("Explorer","explorer",true),("Sampler","sampler",true),("PreFX","pre_fx",false),
    ("PreFXMonitoring","pre_fx_monitoring",false),("Saturation","saturation",false),
    ("Compressor","compressor",false),("Delay","delay",false),("Reverb","reverb",false),
    ("MasterOut","master_out",false),("MasterOutMonitoring","master_out_monitoring",false),
];

fn write_text(path: &std::path::Path, contents: &str) {
    if path.exists() { return; }
    if let Some(parent)=path.parent(){ if fs::create_dir_all(parent).is_err(){return;} }
    if let Ok(mut file)=OpenOptions::new().write(true).create_new(true).open(path) {
        let _=file.write_all(contents.as_bytes());
    }
}
fn write_png(path:&std::path::Path,width:u32,height:u32){
    if path.exists(){return;}
    if let Some(parent)=path.parent(){if fs::create_dir_all(parent).is_err(){return;}}
    let Ok(file)=OpenOptions::new().write(true).create_new(true).open(path) else{return;};
    let mut encoder=png::Encoder::new(file,width,height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    if let Ok(mut writer)=encoder.write_header(){
        let pixels=vec![0u8;width as usize*height as usize*4];
        let _=writer.write_image_data(&pixels);
    }
}
fn full_template(name:&str)->String{
    format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="280" height="270" viewBox="0 0 280 270">
<title>{name} full module · 280 × 270</title>
<rect x=".5" y=".5" width="279" height="269" rx="3" fill="#94a3b8" fill-opacity=".08" stroke="#64748b"/>
<text x="8" y="14" font-family="sans-serif" font-size="9" fill="#64748b">{name} · FULL · 280 × 270</text>
<rect x="4.5" y="21" width="271" height="187.5" fill="#94a3b8" fill-opacity=".06" stroke="#94a3b8" stroke-dasharray="3 2"/>
<g stroke="#94a3b8" stroke-width=".7" fill="none"><path d="M58.6 21V208.5 M113.2 21V208.5 M167.8 21V208.5 M222.4 21V208.5 M4.5 67.3H275.5 M4.5 113.6H275.5 M4.5 159.9H275.5"/></g>
<text x="140" y="118" text-anchor="middle" font-family="sans-serif" font-size="8" fill="#64748b">UPPER CONTROL GRID · 5 × 4</text>
<g fill="#94a3b8" fill-opacity=".06" stroke="#94a3b8" stroke-dasharray="3 2"><rect x="4.5" y="213" width="89" height="52.5"/><rect x="95.5" y="213" width="89" height="52.5"/><rect x="186.5" y="213" width="89" height="52.5"/></g>
<g font-family="sans-serif" font-size="7" fill="#64748b" text-anchor="middle"><text x="49" y="241">LOWER BAY 1</text><text x="140" y="241">LOWER BAY 2</text><text x="231" y="241">LOWER BAY 3</text></g></svg>"##)
}
fn compact_template(name:&str)->String{
    format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="280" height="129" viewBox="0 0 280 129">
<title>{name} compact module · 280 × 129</title>
<rect x=".5" y=".5" width="279" height="128" rx="3" fill="#94a3b8" fill-opacity=".08" stroke="#64748b"/>
<text x="8" y="14" font-family="sans-serif" font-size="9" fill="#64748b">{name} · COMPACT · 280 × 129</text>
<rect x="4.5" y="21" width="271" height="46.3" fill="#94a3b8" fill-opacity=".06" stroke="#94a3b8" stroke-dasharray="3 2"/>
<g stroke="#94a3b8" stroke-width=".7" fill="none"><path d="M58.6 21V67.3 M113.2 21V67.3 M167.8 21V67.3 M222.4 21V67.3"/></g>
<text x="140" y="47" text-anchor="middle" font-family="sans-serif" font-size="7" fill="#64748b">UPPER CONTROL ROW · 5 CELLS</text>
<g fill="#94a3b8" fill-opacity=".06" stroke="#94a3b8" stroke-dasharray="3 2"><rect x="4.5" y="72" width="89" height="52.5"/><rect x="95.5" y="72" width="89" height="52.5"/><rect x="186.5" y="72" width="89" height="52.5"/></g>
<g font-family="sans-serif" font-size="7" fill="#64748b" text-anchor="middle"><text x="49" y="101">LOWER BAY 1</text><text x="140" y="101">LOWER BAY 2</text><text x="231" y="101">LOWER BAY 3</text></g></svg>"##)
}
fn rack_template()->String{
 let mut svg=String::from(r##"<svg xmlns="http://www.w3.org/2000/svg" width="566" height="1362" viewBox="0 0 566 1362"><title>Dombré rack layout · 566 × 1362</title><rect width="566" height="1362" fill="#e2e8f0"/><style>.m{fill:#94a3b8;fill-opacity:.16;stroke:#475569}.t{font:bold 12px sans-serif;fill:#1e293b}.d{font:10px sans-serif;fill:#475569}</style>"##);
 for (i,(name,_,full)) in MODULES.iter().enumerate(){
  let compact=!*full;
  let y=if i<6 {(i/2) as i32*276} else {828+(i as i32-6)*135};
  let x=if i%2==0 {0}else{286};
  let h=if compact {129}else{270};
  svg.push_str(&format!(r##"<rect class="m" x="{x}" y="{y}" width="280" height="{h}" rx="3"/><text class="t" x="{}" y="{}">{name}</text><text class="d" x="{}" y="{}">280 × {h}</text>"##,x+10,y+20,x+10,y+37));
 }
 svg.push_str("</svg>");svg
}
fn starter_ini()->String{
 let mut out=String::from("; Dombré skin-maker starter INI. PNG fields are reserved for the upcoming loader.\n[Skin]\nName=My Skin\nFont=nil\n\n[Palette]\nPanel=nil\nModule=nil\nKnob=nil\nKnobEdge=nil\nCell=nil\nCellEdge=nil\nInk=nil\nAccent=nil\nScreenBezel=nil\nScreen=nil\nScreenHighlight=nil\nScreenInk=nil\n\n[Textures]\n; PanelBackground=assets/panel.png\n; RackOverlay=assets/rack.png\n\n");
 for (name,slug,_) in MODULES {
  out.push_str(&format!("[{name}]\n; Background=assets/{slug}.png\n"));
  for key in ["Panel","Module","Knob","KnobEdge","Cell","CellEdge","Ink","Accent","ScreenBezel","Screen","ScreenHighlight","ScreenInk"] {out.push_str(&format!("{key}=nil\n"));}
  out.push('\n');
 }
 out
}
fn manifest()-> &'static str{
"; Transparent RGBA PNG atlases; zero-based frames.\n[Knobs]\nFile=knobs_64_frame_atlas.png\nCanvasWidth=1024\nCanvasHeight=1024\nFrameWidth=128\nFrameHeight=128\nColumns=8\nRows=8\nFrames=64\n\n[Switches]\nFile=switches_8_state_atlas.png\nCanvasWidth=512\nCanvasHeight=256\nFrameWidth=128\nFrameHeight=128\nColumns=4\nRows=2\nFrames=8\n\n[Indicators]\nFile=indicators_4_state_atlas.png\nCanvasWidth=512\nCanvasHeight=128\nFrameWidth=128\nFrameHeight=128\nColumns=4\nRows=1\nFrames=4\n\n[ModuleBackgrounds]\nFullFile=module_full_background_2x.png\nFullWidth=560\nFullHeight=540\nCompactFile=module_compact_background_2x.png\nCompactWidth=560\nCompactHeight=258\n"
}
pub(crate) fn install_template_kit(){
 let Some(documents)=dirs::document_dir() else{return;};
 let root=documents.join("Dombre").join("skins").join("template");
 if fs::create_dir_all(&root).is_err(){return;}
 write_text(&root.join("README.md"),"Dombré skin-maker starter kit\n\nThis folder is excluded from the skin selector. SVG files are editable guides. PNGs are transparent RGBA canvases and intentionally blank. Files are created only when missing; your edits are preserved.\n\nRack: 566 × 1362. Two columns, 280 px module width, 6 px horizontal gap. Full modules: 280 × 270. Compact modules: 280 × 129. Vertical gaps: 6 px.\n\nSprite atlases: knobs 1024², 8×8, 64 frames at 128²; switches 512×256, 4×2, 8 frames; indicators 512×128, 4×1, 4 frames. Background canvases: full 560×540 and compact 560×258 (2× scale).\n\nPNG skin rendering is not implemented yet; this is the authoring kit only.\n");
 write_text(&root.join("rack_layout.svg"),&rack_template());
 let modules=root.join("module_templates");
 write_text(&modules.join("module_full.svg"),&full_template("Generic"));
 write_text(&modules.join("module_compact.svg"),&compact_template("Generic"));
 for (name,slug,full) in MODULES {let svg=if *full{full_template(name)}else{compact_template(name)};write_text(&modules.join(format!("{slug}.svg")),&svg);}
 write_text(&root.join("skin_template.ini"),&starter_ini());
 let sprites=root.join("sprite_sheets");
 write_text(&sprites.join("sprite_sheet_manifest.ini"),manifest());
 write_text(&sprites.join("README.md"),"Transparent RGBA canvases. Use the INI manifest for frame coordinates. The SVG layout guide is separate so grid lines are not baked into your artwork.\n");
 let mut guide=String::from(r##"<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 1024 1024"><rect width="1024" height="1024" fill="#f8fafc"/><g stroke="#94a3b8" fill="none">"##);
 for i in 0..=8 { let p=i*128; guide.push_str(&format!(r##"<path d="M{p} 0V1024 M0 {p}H1024"/>"##)); }
 guide.push_str("</g><g font-family=\"sans-serif\" font-size=\"22\" fill=\"#475569\" text-anchor=\"middle\">");
 for i in 0..64 { let x=(i%8)*128+64; let y=(i/8)*128+72; guide.push_str(&format!(r##"<text x="{x}" y="{y}">{i}</text>"##)); }
 guide.push_str("</g></svg>");
 write_text(&sprites.join("sprite_sheet_guide.svg"),&guide);
 write_png(&sprites.join("knobs_64_frame_atlas.png"),1024,1024);
 write_png(&sprites.join("switches_8_state_atlas.png"),512,256);
 write_png(&sprites.join("indicators_4_state_atlas.png"),512,128);
 write_png(&sprites.join("module_full_background_2x.png"),560,540);
 write_png(&sprites.join("module_compact_background_2x.png"),560,258);
}
