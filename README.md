# Hybrid Synth v0.0.1

A minimal polyphonic MIDI-to-audio CLAP instrument intended as the first integration test in Lemon Studio.

## Included

- Windows x64 CLAP target
- MIDI Note On / Note Off input
- 16-voice polyphony with simple voice stealing
- Band-limited saw oscillator (PolyBLEP)
- Velocity response
- Basic attack and release envelope
- Output gain parameter
- Stereo output (same mono synth signal on L/R)

## Not included yet

No sample engine, filters, additive/granular engines, arpeggiator, randomizer, preset browser, or custom graphical editor. Those belong to later versions. The host should expose the three parameters (Output, Attack, Release) through its parameter controls.

## Build on Windows x64

Prerequisites:

- Rust stable (1.89 or newer, per Lemon Studio's current build guide)
- Visual Studio Build Tools with the Desktop development with C++ workload

From this folder:

```powershell
rustup target add x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
Copy-Item .\target\x86_64-pc-windows-msvc\release\hybrid_synth.dll .\HybridSynth.clap
```

The resulting `HybridSynth.clap` is the plugin binary. Copy it into:

```text
%LOCALAPPDATA%\Programs\Common\CLAP
```

Or create another folder and add it in Lemon Studio under Settings > Plugins > Add folder…, then scan for new plugins.

## Important build status

This source package has **not been compiled or tested** in the authoring environment. The environment used to prepare it has no Rust toolchain and cannot reach the Rust package servers. The included GitHub Actions workflow can build a Windows x64 binary on a GitHub-hosted Windows runner after this folder is pushed to a GitHub repository.

## Framework

This prototype uses NIH-plug's CLAP export. NIH-plug's upstream repository is in maintenance mode; review its current status and dependency revision before making this a long-lived production codebase.

For convenience, after installing Rust and the Microsoft C++ build tools, you can instead run:

```powershell
.\build-windows.ps1
```

## Quick test in Lemon Studio

1. Copy `HybridSynth.clap` to `%LOCALAPPDATA%\Programs\Common\CLAP`, or add the folder containing it in Settings > Plugins.
2. Open Settings > Plugins and scan for new plugins.
3. Press F8 and search for `Hybrid Synth`.
4. Add it as an instrument, draw a few piano-roll notes, and start playback.
5. Try chords to check polyphony; adjust Output, Attack and Release if the host exposes the parameter controls.
