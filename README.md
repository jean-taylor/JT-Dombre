# Dombré

**A free, experimental polyphonic synthesizer by JT.**

Dombré (also known in the source package as `hybrid-synth`) is a MIDI instrument built in Rust and exported as a CLAP plugin. It is being developed and tested primarily in Lemon Studio, with a focus on hands-on sound design, modular thinking, and playful experimentation.

The project is currently experimental and under active development. Controls, sound, compatibility, and the interface may change.

## The idea behind Dombré

Dombré is meant to be an instrument to explore, not a preset machine that hides its workings.

Its design philosophy is deliberately open and practical:

- **Sound first.** A feature should earn its place by creating useful sounds or opening an interesting creative possibility.
- **Experimentation over strict textbook behaviour.** Modulation and signal interaction are allowed to become unusual, unpredictable, or downright chaotic when that is musically interesting.
- **Understandable building blocks.** Oscillators, sampling, modulation, and effects should remain visible enough to inspect, learn from, and reuse.
- **Room to make it your own.** The source is available so other people can study it, modify it, fork it, or use ideas and components in their own instruments and audio tools.
- **No claim of perfection.** This is an evolving personal project. Expect rough edges, unfinished areas, and changes as it develops.

Dombré is not intended to imitate one specific commercial synthesizer. It is a personal creative instrument shaped by curiosity and practical sound-design experiments.

### A small bit of Dombré philosophy

**“It's not a bug, it's a feature.”** Unexpected interactions and happy accidents can be part of the instrument's character, even when the result is strange or chaotic. That said, this is an invitation to experiment, not an excuse for broken code: genuine crashes, instability, and defects are still bugs and should be fixed.

## Current features

The A23 development branch builds on the A21 filter engine, A20 oscillator engine, and the A15/A16 editor work. Current implemented features include:

- Four independently configurable oscillators.
- Twelve oscillator waveforms: Sine, Triangle, Square, Saw, Pulse, Reverse Saw, Half Sine, Rectified Sine, Folded Sine, Double Sine, Trapezoid, and Organ.
- Per-oscillator level, pulse width, pan, detune, phase, and octave controls. Pulse Width is active for the Pulse waveform and defaults to 50%.
- Four independent per-oscillator TPT state-variable filters, each with low-pass, high-pass, band-pass, and notch modes, cutoff, resonance, wet/dry, and bypass controls. Filter state is independent for every polyphonic voice.
- Four independent per-oscillator filter ADSR envelopes with Attack, Decay, Sustain, and Release controls. Each envelope can target filter Wet/Dry or Cutoff; cutoff modulation sweeps exponentially from 20 Hz to the Frequency knob's setting.
- A per-oscillator modulation engine with four combined nonlinear periodic curves.
- Independent modulation rate, source, amount, and destination for each oscillator.
- Modulation destinations: amplitude, frequency, phase, and wave shape.
- A polyphonic WAV sampler with mono/stereo support.
- Sampler start offset, reverse playback, phase inversion, level, semitone transpose, and octave controls.
- Global attack and release envelope.
- Global output control.
- Reverb, delay, drive/saturation, and compressor effects, each with its own enable/bypass control.
- A custom editor built with egui through NIH-plug.
- Twenty-six ready-to-use editor colour skins, including Martinique, Toxic, and Iron Man.
- A fixed two-column rack layout with four oscillator modules, an Explorer module, a Sampler module, Pre-FX, Pre-FX Monitoring, Saturation, Compressor, Delay, Reverb, Master Out, and Master Out Monitoring.

The A17 rack establishes consistent module footprints and reserved spaces for future controls. The Explorer and monitoring modules are currently layout scaffolds; their browser and monitoring functions are not implemented. The Sampler includes a fixed-size screen placeholder, not a live waveform display. Four-band EQ controls are present in their dedicated bays.

The sampler currently plays one-shot samples; it does not have loop mode. Filter ADSR envelopes are independent per oscillator and polyphonic. Their default shape is a gated box envelope (instant attack, zero decay, full sustain, instant release); envelope modulation is bypassed by default.

## Editor skins

The 22 bundled skins include the original collection plus Martinique (red/green/black), Toxic (transparent dark grid cells with neon cyan outlines), and Iron Man (armour-inspired red, gold, and arc-reactor cyan). Each skin has its own global palette and 14 complete module palettes.

The global `[Skin]` section also selects a font. The font choices are `Proportional`, `Monospace`, `Roboto`, `Oswald`, `Orbitron`, `Rajdhani`, `IBM Plex Mono`, `Audiowide`, `Chakra Petch`, `Exo 2`, `Share Tech Mono`, `Barlow Condensed`, and `Silkscreen`. Font files are bundled with the plugin, so users do not need to install them. `nil`, missing, or unrecognised values fall back to `Proportional`.

Dombré loads editor skins from the user's Documents folder:

```text
Documents/
└── Dombre/
    └── skins/
        ├── Default/
        │   └── skin_default.ini
        ├── Jungle/
        │   ├── skin_jungle.ini
        │   └── alternate.ini
        ├── Vintage/
        │   └── skin_vintage.ini
        └── ...
```

On first editor creation, Dombré creates the folder structure and installs any missing default INI files using descriptive names such as `skin_default.ini`, `skin_jungle.ini`, and `skin_vintage.ini`. Files are created without overwriting existing files. When upgrading an earlier A19 installation, an existing default `skin.ini` is renamed to the corresponding descriptive filename if that target does not already exist; its contents and any user edits are preserved. Other INI files are left untouched. The default palettes are supplied as starter INI templates; after installation, the editor reads its active palettes from disk. Every skin has a global `[Palette]` section and matching per-module sections (`[OSC1]`, `[OSC2]`, `[OSC3]`, `[OSC4]`, `[Explorer]`, `[Sampler]`, `[PreFX]`, `[PreFXMonitoring]`, `[Saturation]`, `[Compressor]`, `[Delay]`, `[Reverb]`, `[MasterOut]`, and `[MasterOutMonitoring]`). Each module section exposes the same twelve colour keys. A module value can be a colour to override that one property, or `nil` to inherit that property from `[Palette]`; omitted or invalid values also safely inherit. The supplied skins initialize all module values to `nil`.

The 26 bundled skins include the original collection, Analog Cream, Icebound, Pastel Arcade, Sakura, and four new themes: **Windombre** (Windows XP-inspired blue Luna styling), **Windombre Modern** (Windows 7 Aero-inspired glass and cool blues), **Dombrecraft** (Minecraft-inspired blocky greens), and **Audombre S1** (Audi Quattro S1 rally colours in white, red, yellow, and black). The **Industrial Gold** skin adds a hardware-inspired look: dark graphite and black plastic across the instrument, gold accents, MPC-inspired oscillator bays, modern cool-toned Explorer and Sampler modules, a metallic DJ-hardware-inspired Saturation module, and a red modern-studio-inspired Compressor module. Each module has its own complete palette, so the intended visual differences appear immediately without editing INI files.

Retired bundled skins are no longer installed or shown in the selector. On existing installations, only the old canonical INI file for each retired built-in skin is ignored; other custom INI files in those folders remain available. No user files are deleted.

Each subfolder is a skin folder. Every `.ini` file directly inside that folder is treated as a separate selectable skin, so a folder can contain multiple variants. The display name comes from `[Skin] Name`; if omitted, the folder and INI filename identify it. Invalid or unreadable files are skipped independently and cannot prevent other INIs from loading.

Palette colours use hexadecimal values: `#RRGGBB` (opaque) or `#RRGGBBAA` (with alpha). Supported `[Palette]` keys are `Panel`, `Module`, `Cell`, `CellEdge`, `Knob`, `KnobEdge`, `Ink`, `Accent`, `ScreenBezel`, `Screen`, `ScreenHighlight`, and `ScreenInk`. The optional global `[Skin] Font` value accepts `nil`, `Proportional`, `Monospace`, `Roboto`, `Oswald`, `Orbitron`, `Rajdhani`, or `IBMPlexMono`. Each skin INI includes a commented list of valid values. `nil`, a missing field, or an unrecognized value falls back to the default proportional font. All eleven bundled font families are included in the plugin at build time, so users do not need to install them or keep font files in their skin folders. The six new families (Audiowide, Chakra Petch, Exo 2, Share Tech Mono, Barlow Condensed, and Silkscreen) are distributed under the SIL Open Font License 1.1; their full licence notices are included in `assets/fonts/`.

### Skin-maker starter kit

On editor creation, Dombré installs a reserved authoring kit in `Documents/Dombre/skins/template/`. This folder is excluded from the skin selector and contains a full rack SVG reference, individual SVG layout templates for all 14 module types, reusable full-size and compact module guides, transparent RGBA PNG sprite-sheet canvases, a frame-coordinate manifest, and a starter skin INI. The rack reference is 566 × 1362 logical pixels; full modules are 280 × 270 and compact modules are 280 × 129. Sprite atlases include a 64-frame knob sheet, 8-state switch sheet, 4-state indicator sheet, and 2× full/compact module backgrounds. Files are created only when missing, so edits are preserved.

These are authoring templates only. PNG skin artwork is not yet loaded by the editor; runtime PNG rendering is a separate next step.

The library is scanned when the editor is created. Changes made while an editor is open are picked up the next time its editor is opened.

Skin changes affect appearance only; they do not alter module geometry, parameter behaviour, or audio processing.

## First-launch PDF manual

On first editor creation, Dombré generates a versioned PDF user manual in `Documents/Dombre/manual/`. The A23 file is `Dombre_User_Manual_A23.pdf`. The manual is created with exclusive file creation and is never overwritten if it already exists, so users can annotate or replace their copy without the plugin silently erasing it. The manual is generated locally and does not require an internet connection.

## AI-assisted development disclosure

AI tools have been used as assistants during development of Dombré. Their role has included helping with code drafting, refactoring, technical research, debugging, and explaining implementation options.

The project's creative direction, feature choices, parameter behaviour, listening decisions, and acceptance of changes are directed by the human author, JT. AI assistance does not mean that the instrument's sounds, presets, or musical compositions were generated by AI. No claim is made that every line of code was typed manually by the author.

This disclosure is intended to be straightforward: the project is human-directed and AI-assisted, and the assistance is not being presented as fully manual programming.

## Author and credits

Created by **JT**, also known as **Jean Taylor** and **Y.Ninstar**. These names refer to the same author/creator.

Dombré is built with:

- [Rust](https://www.rust-lang.org/)
- [NIH-plug](https://github.com/robbert-vdh/nih-plug) for the CLAP plugin framework
- [nih_plug_egui](https://github.com/robbert-vdh/nih-plug) for the editor integration
- [egui](https://github.com/emilk/egui) for the immediate-mode GUI
- [hound](https://github.com/ruuda/hound) for WAV decoding
- [rfd](https://github.com/PolyMeilex/rfd) for the native file picker
- [arc-swap](https://github.com/vorner/arc-swap) for safe publication of loaded sample data
- [Google Fonts](https://github.com/google/fonts) for the bundled OFL-licensed Roboto, Oswald, Orbitron, Rajdhani, IBM Plex Mono, Audiowide, Chakra Petch, Exo 2, Share Tech Mono, Barlow Condensed, and Silkscreen typefaces

The project is currently configured as MIT-licensed in `Cargo.toml`. See [LICENSE](LICENSE) for the applicable license text.

## Building

The current project targets Windows x64 and uses Rust with the MSVC toolchain.

Prerequisites:

- Rust stable
- Visual Studio Build Tools with the Desktop development with C++ workload
- Git

Build the plugin:

```powershell
rustup target add x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
```

The exact output filename and installation location depend on the plugin configuration and host. Install the resulting CLAP binary in a folder scanned by your DAW, then rescan plugins.

GitHub Actions is also configured to build the Windows target for the development branches that are enabled in the workflow. A successful Actions run is the build verification for that commit; an unverified local source change should not be assumed to have produced a working binary.

## Project status

Dombré is an experimental work in progress, not a finished commercial product. The A17 branch established the current two-column rack arrangement. Explorer browsing, live waveform display, monitoring functions, and final navigation/presentation remain future work.

There is no promise of ongoing support, compatibility guarantees, or a fixed release schedule. You're welcome to explore the code and make your own version.

## Changelog

See [CHANGELOG.md](CHANGELOG.md) for the development history.
