use std::{env, fs, path::PathBuf};
use base64::{engine::general_purpose::STANDARD, Engine};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    let fonts = [
        ("roboto", "assets/fonts/roboto.ttf.b64"),
        ("oswald", "assets/fonts/oswald.ttf.b64"),
        ("orbitron", "assets/fonts/orbitron.ttf.b64"),
        ("rajdhani", "assets/fonts/rajdhani.ttf.b64"),
        ("ibm-plex-mono", "assets/fonts/ibm-plex-mono.ttf.b64"),
    ];
    for (name, path) in fonts {
        println!("cargo:rerun-if-changed={path}");
        let encoded = fs::read_to_string(path).expect("Bundled font source is missing");
        let compact: String = encoded.chars().filter(|ch| !ch.is_whitespace()).collect();
        let bytes = STANDARD.decode(compact).expect("Invalid bundled font encoding");
        fs::write(out.join(format!("{name}.ttf")), bytes).expect("Could not write bundled font");
    }
}
