# Changelog

## A17 — Sampler module and rack layout

- Refactored the Sampler into an oscillator-sized module with two fixed rows of control cells, a fixed-size screen placeholder, and reserved lower bays for ADSR and EQ controls.
- Kept the sampler's existing playback functions and one-shot behaviour; no new sampler DSP was introduced by the layout refactor.
- Added an Explorer module scaffold using the same full-size module footprint, with reserved control cells, a recessed screen area, and lower bays. File browsing, folder-library management, and preview playback are not implemented yet.
- Established the fixed two-column, seven-row rack: OSC1/OSC2, OSC3/OSC4, Explorer/Sampler, Pre-FX/Pre-FX Monitoring, Saturation/Compressor, Delay/Reverb, and Master Out/Master Out Monitoring.
- Added compact Pre-FX Monitoring and Master Out Monitoring module scaffolds with reserved spaces; monitoring functionality is not implemented yet.
- Kept the module geometry and empty reserved spaces fixed rather than automatically rearranging controls.
- Documented the A17 editor and rack state. The sampler screen is currently a visual placeholder, and the reserved EQ bays do not yet contain EQ processing.

## A16 — Editor skin system

- Added a session-only skin selector to the editor.
- Introduced fourteen built-in palettes: Default, Jungle, Copper, Vintage, Graphite, Cyberpunk, Cyan & Anthracite, Biscuit & Chocolate, Nebula, Signal Pop, Studio Hardware, Arctic Glass, Royal Plum, and Desert Dusk.
- Added skin-dependent use of egui's built-in proportional and monospace font families.
- Kept skin selection appearance-only; no audio processing or parameter behaviour is changed by the selected palette.
- Documented the available skins and current limitations. Persistent preferences, preset-linked palettes, custom font files, and user-provided texture packs remain future work.

## A15 — Module layout foundation

- Began rebuilding the editor around reusable, fixed-footprint module layouts.
- Added a five-column by four-row upper control grid, with cell positions determined by fixed coordinates rather than automatic control packing.
- Reserved three permanent lower bays for reusable envelopes, EQ, or other module controls.
- Gave the four oscillator modules a shared footprint and arranged them in a two-column rack.
- Reserved a consistent utility row for the global controls and WAV sampler.
- Kept intentionally empty grid cells in place so adding controls later does not silently rearrange the module.
- Updated the project documentation and package version for the A15 milestone.

All notable development milestones are recorded here. This project is currently pre-1.0; entries describe the evolving development history rather than a promise that every intermediate build was released publicly.

## A14 — Oscillator and modulation development

- Added independent octave controls for all four oscillators.
- Added a 50% linear-amplitude reduction for saw and square waveforms as a deliberate level-balancing choice.
- Added an independent modulation engine to each oscillator.
- Each modulation engine combines four distinct nonlinear periodic curves, shaped by its Source control.
- Added independent modulation Rate and Amount controls.
- Added modulation destinations: Amplitude, Frequency, Phase, and Wave Shape.
- Reworked the modulation curves to produce more distinct timbral movement while remaining periodic and continuous across their cycle boundaries.
- Added smooth, Nyquist-aware limiting to oscillator frequency modulation to avoid the abrupt ceiling caused by hard clamping.

## A13 — Sampler controls

- Added sampler level control.
- Added sampler phase inversion.
- Added sample start offset.
- Added reverse playback.
- Added semitone transpose and octave controls, using C4 (MIDI note 60) as the fixed reference pitch.
- Kept sampler playback one-shot; loop mode is not part of this branch's intended feature set.

## A12 — Editor scaling

- Added a UI scale adjustment to make the development editor easier to fit and use.

## A11 — Sampler usability

- Added the loaded sample filename to the editor.
- Added a Remove Sample control.

## A10 — Initial WAV sampler

- Added native file selection and background sample loading.
- Added mono and stereo WAV decoding.
- Added polyphonic chromatic sample playback, with C4 as the reference note.
- Added one-shot playback with linear interpolation.
- Used asynchronous sample publication so loading does not require decoding on the audio thread.

## A08 — Global effects

- Added reverb, delay, drive/saturation, and compressor.
- Added independent enable/bypass controls.
- Added tempo-synchronised delay timing.

## A07 — Hardware-inspired editor

- Began shaping the editor around a compact, hardware-inspired control surface.

## A06 — Oscillator controls

- Added oscillator pan, detune, and phase controls.

## A05 — Source refactor

- Split the synth into separate source modules for parameters, UI, oscillators, voices, and audio processing.

## A04 — Four-oscillator stack

- Expanded the instrument to four oscillators.

## A03 — Waveform selection

- Added selectable oscillator waveforms.

## A02 — Initial editor

- Added the first custom graphical editor.

## A01 — Initial instrument

- Established the first polyphonic MIDI-to-audio CLAP instrument.
- Added basic oscillator playback, note handling, and envelope/output controls.
