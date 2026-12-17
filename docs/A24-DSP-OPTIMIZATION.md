# A24 — DSP optimization

A24 starts from A23 without changing the sound design or reducing the polyphony ceiling.

## Goals

- Establish repeatable CPU baselines before making broad DSP changes.
- Skip work that cannot affect the current output.
- Preserve musical state when audio generation is muted (oscillator phase, modulation clock, envelopes, and sampler playback position where relevant).
- Make bypass transitions deterministic and click-safe.
- Keep the audio thread allocation-free and lock-free.
- Compare 16, 32, and 64 active voices before choosing a default polyphony limit.

## First-pass smart-disable rules

### Oscillators

- A zero-level oscillator does not generate a waveform or run its filter audio path.
- A disabled oscillator does not generate audio or run its filter audio path.
- Its oscillator phase and modulation clock continue advancing. Pitch modulation must still be evaluated when needed to preserve phase progression.
- Its filter envelope continues advancing, so enabling the oscillator during a held note does not restart the envelope.
- A level that is still moving through its smoother is not treated as zero until the smoothed value reaches zero.

### Sampler

- At zero sampler level, skip sample reads, interpolation, and gain work.
- Continue advancing each active voice's sample cursor. Unmuting therefore resumes at the current playback position instead of jumping back to a stale position.
- Do not decode or allocate sample data on the audio thread.

### Effects and EQ

- A bypassed stateless stage (such as drive) should skip its nonlinear processing.
- A bypassed stateful stage (compressor, reverb, delay, EQ) must define what happens to its history. Do not keep doing full DSP just to maintain inaudible state without a deliberate reason.
- On entering true bypass, clear state once (not on every sample); on re-enable, start from a clean state. Any transition that could create a discontinuity must be smoothed or otherwise made click-safe.
- A wet mix of zero is not automatically equivalent to bypass: preserving the hidden tail may be musically useful if the mix is raised again.

## Benchmark matrix

Record release-build results on the same machine and plugin host, with the same project and buffer settings.

| Dimension | Cases |
|---|---|
| Voice count | 0, 1, 4, 16, 32, 64 |
| Sample rate | 44.1, 48, 96 kHz |
| Buffer size | 32, 64, 128, 256 samples |
| Oscillators | 1 active; 4 active; zero-level; disabled |
| Sampler | absent; active; level zero |
| Filters / modulation | bypassed; active; envelope modulation |
| Effects | all bypassed; each stage soloed; full chain |
| Stress patch | 32/64 sustained voices, four oscillators, filters, modulation, sampler and effects |

Capture average CPU, peak CPU, audio dropouts, and any audible artefacts. Run at least three repetitions and report the median. CI verifies builds/tests; real-time performance must also be measured on the target Windows PC.

## Polyphony decision

Do not lower the 64-voice ceiling until measurements and musical tests compare 16/32/64 voices. Consider sustained releases, layered chords, sampler playback, voice stealing, and dense arrangements—not only short note bursts. A configurable limit can be considered after the engine has reliable measurements.

## Current implementation notes

- Initial A24 change: skip oscillator waveform/filter rendering for zero-level or disabled oscillators while preserving oscillator phase, modulation clock, and filter-envelope progression.
- Initial A24 change: skip sampler interpolation at zero sampler level while preserving sample playback cursor progression.
- No performance figures have been recorded yet. Do not treat the first changes as proven CPU wins until benchmarked.
