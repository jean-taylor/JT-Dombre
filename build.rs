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
        ("audiowide", "assets/fonts/audiowide.ttf.b64"),
        ("chakra-petch", "assets/fonts/chakra-petch.ttf.b64"),
        ("exo2", "assets/fonts/exo2.ttf.b64"),
        ("share-tech-mono", "assets/fonts/share-tech-mono.ttf.b64"),
        ("barlow-condensed", "assets/fonts/barlow-condensed.ttf.b64"),
        ("silkscreen", "assets/fonts/silkscreen.ttf.b64"),
    ];
    for (name, path) in fonts {
        println!("cargo:rerun-if-changed={path}");
        let encoded = fs::read_to_string(path).expect("Bundled font source is missing");
        let compact: String = encoded.chars().filter(|ch| !ch.is_whitespace()).collect();
        let bytes = STANDARD.decode(compact).expect("Invalid bundled font encoding");
        fs::write(out.join(format!("{name}.ttf")), bytes).expect("Could not write bundled font");
    }
}
