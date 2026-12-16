use std::fs::{self, OpenOptions};
use std::io::Write;

const PAGES: &[&[&str]] = &[
    &[
        "# Getting started",
        "Dombre is a free, experimental polyphonic synthesizer by JT, delivered as a CLAP instrument.",
        "It is designed for sound exploration. Unexpected interactions can be creative features,",
        "but crashes, instability, and broken controls are still bugs.",
        "## Loading the instrument",
        "1. Install Dombre.clap in a CLAP folder scanned by your DAW.",
        "2. Rescan plugins if Dombre does not appear immediately.",
        "3. Create an instrument track and load Dombre.",
        "4. Send MIDI notes from a keyboard, piano roll, or sequencer.",
        "The editor is resizable and uses a fixed two-column module rack. Scroll to reach",
        "modules below the oscillators and sampler.",
        "## First launch",
        "Dombre creates its skin library and skin-maker templates in Documents/Dombre/skins.",
        "It also creates this manual in Documents/Dombre/manual. Existing files are never",
        "overwritten. If a folder cannot be created, the instrument can still run normally.",
        "## Basic signal flow",
        "Four oscillator voices and the sampler feed their source EQs, then the global Pre-FX",
        "stage, shared effects, and Master Out. Each oscillator has its own filter and envelope.",
    ],
    &[
        "# Oscillators and modulation",
        "Dombre has four independent oscillators: OSC1, OSC2, OSC3, and OSC4.",
        "## Waveforms",
        "Available shapes: Sine, Triangle, Square, Saw, Pulse, Reverse Saw, Half Sine,",
        "Rectified Sine, Folded Sine, Double Sine, Trapezoid, and Organ.",
        "Use the waveform screen arrows to choose a shape. Pulse Width changes the Pulse",
        "waveform and is available as a dedicated control on every oscillator.",
        "Square, Saw, Pulse, and Reverse Saw use the project's intentional level compensation.",
        "Other waveforms are not automatically loudness-normalized.",
        "## Oscillator controls",
        "Level sets oscillator volume. Pan positions it left or right. Detune offsets pitch,",
        "Octave shifts by octaves, and Phase sets the oscillator's starting phase.",
        "The oscillator ON/OFF switch mutes its output while its internal phase and modulation",
        "continue advancing.",
        "## Modulation",
        "Each oscillator has a modulation Source, Rate, Amount, and Destination.",
        "Destinations include amplitude, frequency, phase, and waveshaping.",
        "Phase interaction and cancellation are intentional sound-design possibilities.",
        "Dombre does not automatically phase-align or normalize oscillators.",
    ],
    &[
        "# Filters and filter ADSR",
        "Each oscillator has an independent TPT state-variable filter, with state per voice.",
        "## Filter controls",
        "FILTER ON/OFF enables or bypasses that oscillator's filter.",
        "TYPE selects Low Pass (LP), High Pass (HP), Band Pass (BP), or Notch.",
        "FREQUENCY sets the cutoff, RESONANCE sets Q, and WET/DRY blends filtered and dry",
        "signals. The filter remains warm while bypassed.",
        "## Filter ADSR",
        "The center lower bay contains a dedicated filter envelope for each oscillator.",
        "A, D, S, and R mean Attack, Decay, Sustain, and Release.",
        "The envelope has its own ON/OFF switch, independent of the filter bypass.",
        "The target switch selects D/W (filter Wet/Dry) or CUT (cutoff frequency).",
        "In D/W mode, the envelope scales the Wet/Dry control as its maximum wet amount.",
        "In CUT mode, the Frequency knob sets the maximum cutoff. The envelope sweeps",
        "exponentially from 20 Hz to that Frequency setting.",
        "The default shape is a gated box: instant attack, zero decay, full sustain,",
        "and instant release. Envelope modulation is bypassed by default.",
    ],
    &[
        "# Sampler, EQ, and effects",
        "## Sampler",
        "Use LOAD to select a WAV file. The sampler supports mono and stereo WAV audio.",
        "REMOVE unloads the current sample. The sampler is polyphonic and chromatic, with C4",
        "as its reference pitch. It currently plays one-shot samples; loop mode is not included.",
        "Sampler controls include Level, Phase Invert, Start Offset, Reverse, Transpose,",
        "and Octave. Transpose is in semitones; Octave shifts in full octaves.",
        "## Four-band EQ",
        "Each oscillator, the sampler, Pre-FX, Delay wet signal, Reverb wet signal, and",
        "Master Out have dedicated four-band EQ controls where provided.",
        "The four bands are low shelf (100 Hz), low-mid bell (500 Hz), high-mid bell (2 kHz),",
        "and high shelf (8 kHz), with up to +/-12 dB gain.",
        "Delay and Reverb EQs process the wet signal only; the dry path remains unchanged.",
        "## Shared effects",
        "The shared chain includes Saturation/Drive, Compressor, Delay, and Reverb.",
        "Each effect has an independent bypass switch. Delay can synchronize to host tempo.",
        "The host controls transport and tempo. Use the DAW mixer for track routing and levels.",
    ],
    &[
        "# Skins, presets, and help",
        "## Skins",
        "Use the SKIN selector to cycle through the installed themes.",
        "Skins are loaded from Documents/Dombre/skins. Each skin has its own folder and",
        "one or more INI files. Each INI is an independently selectable skin.",
        "The [Skin] section contains Name and Font. The [Palette] section defines the global",
        "colours. Module sections such as [OSC1], [Sampler], and [MasterOut] can override",
        "individual colours. Use nil to inherit the matching global Palette value.",
        "Supported font choices include Proportional, Monospace, and the bundled OFL fonts.",
        "Changes are picked up when the editor is opened again. Do not edit files while",
        "the plugin is actively reading them.",
        "## Presets and compatibility",
        "Save and load presets through your DAW's preset system. Parameter IDs are intended",
        "to remain stable, but this is an experimental project and compatibility may evolve.",
        "## Troubleshooting",
        "If the plugin is missing, rescan the DAW's CLAP locations.",
        "If a skin is missing, check its INI syntax and confirm it is inside a skin subfolder.",
        "If a WAV file fails to load, try a standard PCM WAV file.",
        "For crashes or audio dropouts, bypass effects and test with fewer active voices.",
        "## Credits",
        "Dombre by JT is built with Rust, NIH-plug, egui, hound, rfd, and arc-swap.",
        "Bundled fonts are distributed under their respective SIL Open Font License 1.1 notices.",
        "This manual describes the A23 development build. Features may change.",
    ],
];

fn pdf_escape(input: &str) -> String {
    let mut out = String::new();
    for ch in input.chars() {
        match ch {
            '(' | ')' | '\\' => { out.push('\\'); out.push(ch); }
            c if c.is_ascii() && !c.is_control() => out.push(c),
            _ => out.push('?'),
        }
    }
    out
}

fn wrap_line(line: &str, width: usize) -> Vec<String> {
    let mut result = Vec::new();
    let mut current = String::new();
    for word in line.split_whitespace() {
        if current.is_empty() {
            current.push_str(word);
        } else if current.len() + 1 + word.len() <= width {
            current.push(' ');
            current.push_str(word);
        } else {
            result.push(current);
            current = word.to_string();
        }
    }
    if !current.is_empty() { result.push(current); }
    if result.is_empty() { result.push(String::new()); }
    result
}

fn page_stream(page: usize, lines: &[&str]) -> Vec<u8> {
    let mut stream = String::new();
    stream.push_str("BT /F2 19 Tf 48 800 Td (Dombre by JT) Tj ET\n");
    stream.push_str(&format!(
        "BT /F1 9 Tf 48 783 Td (USER MANUAL  |  A23  |  PAGE {}) Tj ET\n",
        page
    ));
    stream.push_str("0.7 w 48 770 m 547 770 l S\n");
    let mut y = 748.0f32;
    for raw in lines {
        let (heading, text) = if let Some(value) = raw.strip_prefix("# ") {
            (2, value)
        } else if let Some(value) = raw.strip_prefix("## ") {
            (1, value)
        } else {
            (0, *raw)
        };
        let wrapped = wrap_line(text, if heading == 0 { 94 } else { 78 });
        for (index, line) in wrapped.iter().enumerate() {
            if heading > 0 && index == 0 {
                let (font, size) = if heading == 2 { ("F2", 15) } else { ("F2", 11) };
                stream.push_str(&format!(
                    "BT /{} {} Tf 48 {:.1} Td ({}) Tj ET\n",
                    font, size, y, pdf_escape(line)
                ));
            } else {
                stream.push_str(&format!(
                    "BT /F1 9 Tf 52 {:.1} Td ({}) Tj ET\n",
                    y, pdf_escape(line)
                ));
            }
            y -= if heading == 2 { 22.0 } else if heading == 1 { 17.0 } else { 13.0 };
        }
        if heading == 2 { y -= 1.0; }
    }
    stream.push_str("0.5 w 48 42 m 547 42 l S\n");
    stream.push_str(&format!(
        "BT /F1 8 Tf 48 27 Td (Dombre is an experimental instrument. Keep backups of important presets.) Tj ET\n"
    ));
    stream.into_bytes()
}

fn build_pdf() -> Vec<u8> {
    let page_count = PAGES.len();
    let mut objects: Vec<Vec<u8>> = Vec::new();
    objects.push(Vec::new());
    objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    let kids = (0..page_count)
        .map(|index| format!("{} 0 R", 5 + index * 2))
        .collect::<Vec<_>>()
        .join(" ");
    objects.push(format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids, page_count).into_bytes());
    objects.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_vec());
    objects.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>".to_vec());

    for (index, lines) in PAGES.iter().enumerate() {
        let page_number = 5 + index * 2;
        let stream_number = page_number + 1;
        let page = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {} 0 R >>",
            stream_number
        );
        objects.push(page.into_bytes());
        let stream = page_stream(index + 1, lines);
        let mut stream_object = format!("<< /Length {} >>\nstream\n", stream.len()).into_bytes();
        stream_object.extend_from_slice(&stream);
        stream_object.extend_from_slice(b"\nendstream");
        objects.push(stream_object);
    }

    let mut pdf = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = vec![0usize; objects.len()];
    for number in 1..objects.len() {
        offsets[number] = pdf.len();
        pdf.extend_from_slice(format!("{} 0 obj\n", number).as_bytes());
        pdf.extend_from_slice(&objects[number]);
        pdf.extend_from_slice(b"\nendobj\n");
    }
    let xref_offset = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n", objects.len()).as_bytes());
    pdf.extend_from_slice(b"0000000000 65535 f \n");
    for offset in offsets.iter().skip(1) {
        pdf.extend_from_slice(format!("{:010} 00000 n \n", offset).as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
            objects.len(),
            xref_offset
        ).as_bytes(),
    );
    pdf
}

pub(crate) fn install_user_manual() {
    let Some(documents) = dirs::document_dir() else { return; };
    let folder = documents.join("Dombre").join("manual");
    if fs::create_dir_all(&folder).is_err() { return; }

    let manual_path = folder.join("Dombre_User_Manual_A23.pdf");
    if let Ok(mut file) = OpenOptions::new().write(true).create_new(true).open(&manual_path) {
        let _ = file.write_all(&build_pdf());
    }

    let readme_path = folder.join("README.txt");
    if let Ok(mut file) = OpenOptions::new().write(true).create_new(true).open(&readme_path) {
        let _ = file.write_all(
            b"Dombre user manuals are installed here. Existing files are never overwritten.\r\n",
        );
    }
}
