use crate::filter::{FilterMode, SvfCoefficients};
use crate::modulator::{self, ModDestination};
use crate::oscillator::Waveform;
use crate::sampler::SampleData;
use crate::voice::Voice;
use crate::OSCILLATOR_COUNT;

// Keep oscillator pitch below Nyquist without a hard clipping corner.
// Frequencies below 30% of the sample rate are untouched. Above that,
// a tanh knee smoothly approaches a 45% sample-rate ceiling.
fn soft_limit_frequency(frequency: f32, sample_rate: f32) -> f32 {
    let sample_rate = sample_rate.max(1.0);
    let frequency = frequency.max(0.0);
    let knee = sample_rate * 0.30;
    let ceiling = sample_rate * 0.45;

    if frequency <= knee {
        frequency
    } else {
        let range = ceiling - knee;
        knee + range * ((frequency - knee) / range).tanh()
    }
}

fn envelope_cutoff(maximum_hz: f32, envelope: f32) -> f32 {
    let maximum = maximum_hz.max(20.0);
    20.0 * (maximum / 20.0).powf(envelope.clamp(0.0, 1.0))
}

// Velocity can attenuate the configured cutoff by up to two octaves, but
// never raises it above the user's cutoff setting.
fn velocity_cutoff(base_hz: f32, velocity_position: f32, amount: f32) -> f32 {
    let base = base_hz.clamp(20.0, 20_000.0);
    let depth = amount.abs().clamp(0.0, 1.0);
    let velocity = ((velocity_position + 1.0) * 0.5).clamp(0.0, 1.0);
    let lower_cutoff_position = if amount >= 0.0 { 1.0 - velocity } else { velocity };
    let octaves_down = 2.0 * depth * lower_cutoff_position;
    (base * 2.0_f32.powf(-octaves_down)).clamp(20.0, base)
}


/// Convert the shared normalized loop points into source-frame positions.
fn sampler_loop_bounds(sample_length: usize, loop_start: f32, loop_end: f32) -> (f64, f64) {
    let (start, end) = if loop_start <= loop_end { (loop_start, loop_end) } else { (loop_end, loop_start) };
    let last = sample_length.saturating_sub(1) as f64;
    (start.clamp(0.0, 100.0) as f64 * 0.01 * last,
     end.clamp(0.0, 100.0) as f64 * 0.01 * last)
}

/// Returns an alternate read head and linear blend amount for a wrap crossfade.
/// The 5 ms fade is calculated in source frames by the caller.
fn sampler_loop_crossfade(
    position: f64,
    reverse: bool,
    start: f64,
    end: f64,
    fade_frames: f64,
) -> Option<(f64, f32)> {
    let fade = fade_frames.min((end - start) * 0.5);
    if fade < 1.0 { return None; }
    if !reverse && position >= end - fade && position <= end {
        let progress = ((position - (end - fade)) / fade).clamp(0.0, 1.0);
        let alternate = start + (position - (end - fade));
        Some((alternate, progress as f32))
    } else if reverse && position <= start + fade && position >= start {
        let progress = (((start + fade) - position) / fade).clamp(0.0, 1.0);
        let alternate = end - ((start + fade) - position);
        Some((alternate, progress as f32))
    } else {
        None
    }
}

/// Crossfade the read head across a ping-pong turning point. The alternate
/// head follows the reflected path during the final 5 ms before the turn.
fn sampler_ping_pong_crossfade(
    position: f64,
    reverse: bool,
    start: f64,
    end: f64,
    fade_frames: f64,
    increment: f64,
) -> Option<(f64, f32)> {
    let fade = fade_frames.min((end - start) * 0.5);
    if fade < 1.0 { return None; }

    // Include one playback step so the final rendered frame reaches the
    // alternate head exactly where the post-turn playback resumes.
    if !reverse && position >= end - fade && position <= end {
        let progress = ((position - (end - fade) + increment) / fade).clamp(0.0, 1.0);
        let alternate = end - (position - (end - fade) + increment);
        Some((alternate, progress as f32))
    } else if reverse && position <= start + fade && position >= start {
        let progress = ((start + fade - position + increment) / fade).clamp(0.0, 1.0);
        let alternate = start + (start + fade - position + increment);
        Some((alternate, progress as f32))
    } else {
        None
    }
}

/// Advance one voice through the loop. Forward mode wraps with a fade-length
/// offset so the alternate crossfade head continues seamlessly after the seam.
/// Ping-pong mode uses the same overlap principle at both turning points.
fn advance_sampler_loop(
    position: f64,
    increment: f64,
    reverse: &mut bool,
    sample_length: usize,
    enabled: bool,
    loop_start: f32,
    loop_end: f32,
    ping_pong: bool,
    fade_frames: f64,
) -> f64 {
    if sample_length < 2 { return position + if *reverse { -increment } else { increment }; }
    if !enabled { return position + if *reverse { -increment } else { increment }; }
    let (start, end) = sampler_loop_bounds(sample_length, loop_start, loop_end);
    let span = end - start;
    if span < 1.0 { return position + if *reverse { -increment } else { increment }; }

    if ping_pong {
        let fade = fade_frames.min(span * 0.5);

        // Preserve the sample's intro or tail before entering the loop region.
        if !*reverse && position < start {
            let next = position + increment;
            if next < start { return next; }
            return next;
        }
        if *reverse && position > end {
            let next = position - increment;
            if next > end { return next; }
            return next;
        }

        // The upper-turn crossfade ends on the reflected read head at end-fade.
        if !*reverse {
            let next = position + increment;
            if next > end {
                let overshoot = next - end;
                *reverse = true;
                return (end - fade - overshoot).max(start);
            }
            next
        } else {
            // The lower-turn crossfade ends on the reflected read head at start+fade.
            let next = position - increment;
            if next < start {
                let overshoot = start - next;
                *reverse = false;
                return (start + fade + overshoot).min(end);
            }
            next
        }
    } else {
        let fade = fade_frames.min(span * 0.5);
        let loop_period = (span - fade).max(1.0);
        if *reverse {
            let next = position - increment;
            if next < start {
                end - fade - (start - next).rem_euclid(loop_period)
            } else { next }
        } else {
            let next = position + increment;
            if next > end {
                start + fade + (next - end).rem_euclid(loop_period)
            } else { next }
        }
    }
}

/// Read one mono/stereo sample with the same linked normalization gain.
fn read_sampler_frame(sample: &SampleData, position: f64) -> (f32, f32) {
    let index = position.floor().max(0.0) as usize;
    let fraction = (position - index as f64) as f32;
    let index = index.min(sample.len().saturating_sub(1));
    let next_index = (index + 1).min(sample.len().saturating_sub(1));
    let gain = sample.normalization_gain;
    let left_a = sample.left[index] * gain;
    let left_b = sample.left[next_index] * gain;
    let left = left_a + (left_b - left_a) * fraction;
    let right = if sample.is_stereo() {
        let right_a = sample.right[index] * gain;
        let right_b = sample.right[next_index] * gain;
        right_a + (right_b - right_a) * fraction
    } else { left };
    (left, right)
}

pub(crate) struct VoiceSources {
    pub(crate) oscillators: [(f32, f32); OSCILLATOR_COUNT],
    pub(crate) sampler: (f32, f32),
}

pub(crate) fn next_voice_sample(
    voice: &mut Voice,
    sample_rate: f32,
    waveforms: [Waveform; OSCILLATOR_COUNT],
    enabled: [bool; OSCILLATOR_COUNT],
    pulse_widths: [f32; OSCILLATOR_COUNT],
    filter_enabled: [bool; OSCILLATOR_COUNT],
    filter_modes: [FilterMode; OSCILLATOR_COUNT],
    filter_coefficients: [SvfCoefficients; OSCILLATOR_COUNT],
    filter_cutoffs: [f32; OSCILLATOR_COUNT],
    filter_resonances: [f32; OSCILLATOR_COUNT],
    filter_mixes: [f32; OSCILLATOR_COUNT],
    filter_env_enabled: [bool; OSCILLATOR_COUNT],
    filter_env_target_cutoff: [bool; OSCILLATOR_COUNT],
    filter_env_attacks: [f32; OSCILLATOR_COUNT],
    filter_env_decays: [f32; OSCILLATOR_COUNT],
    filter_env_sustains: [f32; OSCILLATOR_COUNT],
    amplitude_env_enabled: [bool; 5],
    amplitude_env_attacks: [f32; 5],
    amplitude_env_decays: [f32; 5],
    amplitude_env_sustains: [f32; 5],
    global_amplitude_env_attack: f32,
    global_amplitude_env_decay: f32,
    global_amplitude_env_sustain: f32,
    levels: [f32; OSCILLATOR_COUNT],
    pans: [f32; OSCILLATOR_COUNT],
    detunes: [f32; OSCILLATOR_COUNT],
    octaves: [f32; OSCILLATOR_COUNT],
    phases: [f32; OSCILLATOR_COUNT],
    mod_sources: [f32; OSCILLATOR_COUNT],
    mod_rates: [f32; OSCILLATOR_COUNT],
    mod_amounts: [f32; OSCILLATOR_COUNT],
    mod_destinations: [ModDestination; OSCILLATOR_COUNT],
    sample: Option<(&SampleData, u8)>,
    sampler_level: f32,
    sampler_loop_enabled: bool,
    sampler_loop_start: f32,
    sampler_loop_end: f32,
    sampler_loop_ping_pong: bool,
    sampler_phase_invert: bool,
    sampler_filter_enabled: bool,
    sampler_filter_mode: FilterMode,
    sampler_filter_coefficients: SvfCoefficients,
    sampler_filter_cutoff: f32,
    sampler_filter_resonance: f32,
    sampler_filter_mix: f32,
    sampler_filter_env_enabled: bool,
    sampler_filter_env_target_cutoff: bool,
    sampler_filter_env_attack: f32,
    sampler_filter_env_decay: f32,
    sampler_filter_env_sustain: f32,
) -> VoiceSources {
    if !voice.active {
        return VoiceSources { oscillators: [(0.0, 0.0); OSCILLATOR_COUNT], sampler: (0.0, 0.0) };
    }

    let midi_pitch = voice.advance_pitch();
    let base_frequency = 440.0_f32 * 2.0_f32.powf((midi_pitch - 69.0) / 12.0);

    // Velocity modulation amounts and time scales are captured per note.
    // The configured filter cutoff remains the strict upper limit for each filter.
    let velocity_filter_amount = voice.velocity_filter_amount;
    let amplitude_attack_scale = voice.velocity_amp_attack_scale;
    let filter_attack_scale = voice.velocity_filter_attack_scale;
    let filter_decay_scale = voice.velocity_filter_decay_scale;

    let mut oscillators = [(0.0, 0.0); OSCILLATOR_COUNT];
    let mut sampler = (0.0, 0.0);
    let mut amplitude_gains = [1.0; 5];
    for index in 0..5 {
        let effective_attack = (amplitude_env_attacks[index] * amplitude_attack_scale)
            .clamp(2.0, 5000.0);
        let level = voice.amplitude_envelopes[index].process(
            sample_rate, effective_attack, amplitude_env_decays[index], amplitude_env_sustains[index],
        );
        if amplitude_env_enabled[index] { amplitude_gains[index] = level; }
    }
    let effective_global_attack = (global_amplitude_env_attack * amplitude_attack_scale)
        .clamp(2.0, 5000.0);
    let global_amplitude_level = voice.global_amplitude_envelope.process(
        sample_rate, effective_global_attack, global_amplitude_env_decay, global_amplitude_env_sustain,
    );
    let global_amplitude_gain = global_amplitude_level;
    let sampler_filter_envelope = voice.sampler_filter_envelope.process(
        sample_rate,
        (sampler_filter_env_attack * filter_attack_scale).clamp(0.0, 5000.0),
        (sampler_filter_env_decay * filter_decay_scale).clamp(0.0, 5000.0),
        sampler_filter_env_sustain,
    );

    // --------------------------------------------------
    // FOUR OSCILLATORS
    // --------------------------------------------------

    for index in 0..OSCILLATOR_COUNT {
        // Advance the filter envelope even while this oscillator's level is
        // zero, so it remains in sync if the oscillator is brought back in.
        let filter_envelope = voice.filter_envelopes[index].process(
            sample_rate,
            (filter_env_attacks[index] * filter_attack_scale).clamp(0.0, 5000.0),
            (filter_env_decays[index] * filter_decay_scale).clamp(0.0, 5000.0),
            filter_env_sustains[index],
        );

        // Skip oscillator DSP when its output level is zero.
        if levels[index] <= 0.0 {
            continue;
        }

        let amount = mod_amounts[index].clamp(0.0, 1.0);
        let needs_pitch_modulation =
            amount > 0.0 && mod_destinations[index] == ModDestination::Frequency;
        let should_render = enabled[index] && levels[index] > 0.0;

        // A silent/disabled oscillator still advances its phase clock. Only
        // evaluate the modulation curve when it changes pitch; other
        // modulation destinations cannot affect an inaudible oscillator.
        let modulation = if should_render || needs_pitch_modulation {
            modulator::signal(voice.modulation_phases[index], mod_sources[index])
        } else {
            0.0
        };

        // Detune is measured in cents. Frequency modulation spans up to +/- 2 octaves.
        let detune_ratio = 2.0_f32.powf(detunes[index] / 1200.0);
        let octave_ratio = 2.0_f32.powf(octaves[index]);
        let modulation_frequency = if needs_pitch_modulation {
            2.0_f32.powf(modulation * amount * 2.0)
        } else {
            1.0
        };
        let raw_frequency =
            base_frequency * detune_ratio * octave_ratio * modulation_frequency;
        let frequency = soft_limit_frequency(raw_frequency, sample_rate);
        let phase_increment = frequency / sample_rate.max(1.0);

        if !should_render {
            // Do not resume a stale filter tail when this oscillator becomes audible again.
            voice.filter_states[index].reset();
            voice.phases[index] += phase_increment;
            voice.modulation_phases[index] +=
                mod_rates[index].clamp(0.05, 20.0) / sample_rate.max(1.0);
            voice.modulation_phases[index] =
                voice.modulation_phases[index].rem_euclid(1.0);
            if voice.phases[index] >= 1.0 {
                voice.phases[index] -= 1.0;
            }
            continue;
        }

        // Phase destination offsets the oscillator position by up to half a cycle.
        let phase_offset = (phases[index] / 360.0).rem_euclid(1.0);
        let modulation_phase_offset = if mod_destinations[index] == ModDestination::Phase {
            modulation * amount * 0.5
        } else {
            0.0
        };
        let playback_phase = (
            voice.phases[index] + phase_offset + modulation_phase_offset
        ).rem_euclid(1.0);

        let mut oscillator = waveforms[index].sample(playback_phase, phase_increment, pulse_widths[index]);

        // Wave Shape adds a moving, polarity-sensitive contour to the raw waveform.
        if mod_destinations[index] == ModDestination::WaveShape {
            oscillator = (
                oscillator + modulation * amount * (1.0 - oscillator.abs())
            ).clamp(-1.0, 1.0);
        }

        // Every oscillator has an independent per-voice filter envelope.
        // It continues running while modulation is bypassed so enabling it
        // during a held note does not restart the envelope.
        let envelope_targets_cutoff =
            filter_env_enabled[index] && filter_env_target_cutoff[index];
        let cutoff = velocity_cutoff(
            filter_cutoffs[index],
            voice.velocity_filter_position,
            velocity_filter_amount,
        );
        let cutoff = if envelope_targets_cutoff {
            envelope_cutoff(cutoff, filter_envelope)
        } else {
            cutoff
        };
        let coefficients = if envelope_targets_cutoff || velocity_filter_amount.abs() > 0.0001 {
            SvfCoefficients::new(sample_rate, cutoff, filter_resonances[index])
        } else {
            filter_coefficients[index]
        };

        // Keep the filter state running even when bypassed. In Dry/Wet mode,
        // the envelope scales the wet amount up to the Wet/Dry knob's setting.
        let filtered = voice.filter_states[index].process(
            oscillator,
            coefficients,
            filter_modes[index],
        );
        let envelope_mix = if filter_env_enabled[index] && !filter_env_target_cutoff[index] {
            filter_mixes[index] * filter_envelope
        } else {
            filter_mixes[index]
        };
        let filter_mix = if filter_enabled[index] {
            envelope_mix.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let oscillator = oscillator + (filtered - oscillator) * filter_mix;

        let amplitude_gain = if mod_destinations[index] == ModDestination::Amplitude {
            (1.0 + modulation * amount).clamp(0.0, 2.0)
        } else {
            1.0
        };
        let signal = oscillator * levels[index] * amplitude_gain * amplitude_gains[index]
            * if enabled[index] { 1.0 } else { 0.0 };

        // Linear panning.
        let pan = (pans[index] / 100.0).clamp(-1.0, 1.0);

        let left_gain = if pan > 0.0 { 1.0 - pan } else { 1.0 };
        let right_gain = if pan < 0.0 { 1.0 + pan } else { 1.0 };

        oscillators[index].0 += signal * left_gain;
        oscillators[index].1 += signal * right_gain;

        // Advance oscillator and its independent modulation clock.
        voice.phases[index] += phase_increment;
        voice.modulation_phases[index] +=
            mod_rates[index].clamp(0.05, 20.0) / sample_rate.max(1.0);
        voice.modulation_phases[index] =
            voice.modulation_phases[index].rem_euclid(1.0);

        if voice.phases[index] >= 1.0 {
            voice.phases[index] -= 1.0;
        }
    }

    // --------------------------------------------------
    // WAV SAMPLER
    // --------------------------------------------------

    if let Some((sample, sample_root_note)) = sample {
        let sample_length = sample.len();

        let (loop_start_frame, loop_end_frame) = sampler_loop_bounds(
            sample_length, sampler_loop_start, sampler_loop_end,
        );
        let playback_increment = if sample_length > 0 {
            let semitones = voice.sampler_note as f64 - sample_root_note as f64;
            (sample.sample_rate as f64 / sample_rate.max(1.0) as f64)
                * 2.0_f64.powf(semitones / 12.0)
        } else { 1.0 };
        let fade_frames = (playback_increment * sample_rate.max(1.0) as f64 * 0.005)
            .min((loop_end_frame - loop_start_frame).max(0.0) * 0.5);

        if sample_length > 0
            && voice.sample_position >= 0.0
            && voice.sample_position < sample_length as f64
        {
            // A muted sampler still advances its playback cursor so that
            // restoring its level does not restart the note at an old position.
            if sampler_level > 0.0 {
                let position = voice.sample_position;
                let (mut sample_left, mut sample_right) = read_sampler_frame(sample, position);
                // Crossfade only the sampler's loop seam. This is a linked stereo
                // blend and does not touch the synth voice envelopes or other sources.
                if sampler_loop_enabled {
                    let crossfade = if sampler_loop_ping_pong {
                        sampler_ping_pong_crossfade(
                            position, voice.sample_reverse, loop_start_frame, loop_end_frame, fade_frames, playback_increment,
                        )
                    } else {
                        sampler_loop_crossfade(
                            position, voice.sample_reverse, loop_start_frame, loop_end_frame, fade_frames,
                        )
                    };
                    if let Some((alternate_position, blend)) = crossfade {
                        let (alternate_left, alternate_right) = read_sampler_frame(sample, alternate_position);
                        sample_left += (alternate_left - sample_left) * blend;
                        sample_right += (alternate_right - sample_right) * blend;
                    }
                }

                // The sampler filter is independent of the four oscillator filters.
                // Its envelope can modulate either cutoff or wet/dry amount.
                let envelope_targets_cutoff =
                    sampler_filter_env_enabled && sampler_filter_env_target_cutoff;
                let cutoff = velocity_cutoff(
                    sampler_filter_cutoff,
                    voice.velocity_filter_position,
                    velocity_filter_amount,
                );
                let cutoff = if envelope_targets_cutoff {
                    envelope_cutoff(cutoff, sampler_filter_envelope)
                } else {
                    cutoff
                };
                let coefficients = if envelope_targets_cutoff || velocity_filter_amount.abs() > 0.0001 {
                    SvfCoefficients::new(sample_rate, cutoff, sampler_filter_resonance)
                } else {
                    sampler_filter_coefficients
                };
                let filtered_left = voice.sampler_filter_states[0].process(
                    sample_left, coefficients, sampler_filter_mode,
                );
                let filtered_right = voice.sampler_filter_states[1].process(
                    sample_right, coefficients, sampler_filter_mode,
                );
                let envelope_mix = if sampler_filter_env_enabled && !sampler_filter_env_target_cutoff {
                    sampler_filter_mix * sampler_filter_envelope
                } else {
                    sampler_filter_mix
                };
                let filter_mix = if sampler_filter_enabled {
                    envelope_mix.clamp(0.0, 1.0)
                } else {
                    0.0
                };
                sample_left += (filtered_left - sample_left) * filter_mix;
                sample_right += (filtered_right - sample_right) * filter_mix;

                // Phase inversion is a live polarity control; reverse is captured
                // per note in Voice::start and remains completely independent.
                let polarity = if sampler_phase_invert { -1.0 } else { 1.0 };
                let sample_gain = sampler_level.clamp(0.0, 100.0) * 0.01 * polarity * amplitude_gains[4];
                sample_left *= sample_gain;
                sample_right *= sample_gain;

                sampler.0 += sample_left;
                sampler.1 += sample_right;
            } else {
                // A muted sampler does not retain a stale filter tail to
                // reappear when its level is raised again.
                voice.sampler_filter_states[0].reset();
                voice.sampler_filter_states[1].reset();
            }

            // Each voice advances independently through the WAV and keeps its
            // own ping-pong direction when that mode is selected.
            voice.sample_position = advance_sampler_loop(
                voice.sample_position,
                playback_increment,
                &mut voice.sample_reverse,
                sample_length,
                sampler_loop_enabled,
                sampler_loop_start,
                sampler_loop_end,
                sampler_loop_ping_pong,
                fade_frames,
            );
        }
    }

    // Source envelopes scale their own Level controls; Global then shapes the
    // complete per-note OSC + sampler output.
    for index in 0..OSCILLATOR_COUNT {
        let gain = amplitude_gains[index] * global_amplitude_gain * voice.velocity;
        oscillators[index].0 *= gain;
        oscillators[index].1 *= gain;
    }
    let sampler_gain = amplitude_gains[4] * global_amplitude_gain * voice.velocity;
    sampler.0 *= sampler_gain;
    sampler.1 *= sampler_gain;

    if voice.global_amplitude_envelope.is_idle() {
        voice.active = false;
    }

    let steal_gain = voice.steal_fade_gain();
    for source in &mut oscillators {
        source.0 *= steal_gain;
        source.1 *= steal_gain;
    }
    sampler.0 *= steal_gain;
    sampler.1 *= steal_gain;

    VoiceSources { oscillators, sampler }
}

#[cfg(test)]
mod filter_envelope_mapping_tests {
    use super::envelope_cutoff;

    #[test]
    fn exponential_cutoff_mapping_hits_both_endpoints() {
        assert!((envelope_cutoff(12_000.0, 0.0) - 20.0).abs() < 0.001);
        assert!((envelope_cutoff(12_000.0, 1.0) - 12_000.0).abs() < 0.01);
    }

    #[test]
    fn exponential_cutoff_midpoint_is_geometric() {
        let midpoint = envelope_cutoff(20_000.0, 0.5);
        assert!((midpoint - (20.0_f32 * 20_000.0).sqrt()).abs() < 0.1);
    }

    #[test]
    fn velocity_cutoff_is_limited_to_two_octaves_below_base() {
        assert!((super::velocity_cutoff(8_000.0, -1.0, 1.0) - 2_000.0).abs() < 0.1);
        assert!((super::velocity_cutoff(8_000.0, 1.0, 1.0) - 8_000.0).abs() < 0.1);
    }

    #[test]
    fn negative_velocity_filter_amount_reverses_direction() {
        assert!((super::velocity_cutoff(8_000.0, -1.0, -1.0) - 8_000.0).abs() < 0.1);
        assert!((super::velocity_cutoff(8_000.0, 1.0, -1.0) - 2_000.0).abs() < 0.1);
    }

    #[test]
    fn velocity_cutoff_never_exceeds_configured_cutoff() {
        assert!(super::velocity_cutoff(500.0, 1.0, 1.0) <= 500.0);
        assert!(super::velocity_cutoff(500.0, -1.0, -1.0) <= 500.0);
    }
}

#[cfg(test)]
mod sampler_loop_tests {
    use super::{advance_sampler_loop, sampler_loop_bounds, sampler_loop_crossfade, sampler_ping_pong_crossfade};

    #[test]
    fn loop_bounds_sort_markers_and_use_sample_relative_positions() {
        assert_eq!(sampler_loop_bounds(101, 80.0, 20.0), (20.0, 80.0));
    }

    #[test]
    fn forward_loop_crossfade_blends_toward_loop_start() {
        let (alternate, blend) = sampler_loop_crossfade(75.0, false, 20.0, 80.0, 10.0).unwrap();
        assert!((alternate - 25.0).abs() < 1.0e-9);
        assert!((blend - 0.5).abs() < 1.0e-6);
    }

    #[test]
    fn reverse_loop_crossfade_blends_toward_loop_end() {
        let (alternate, blend) = sampler_loop_crossfade(25.0, true, 20.0, 80.0, 10.0).unwrap();
        assert!((alternate - 75.0).abs() < 1.0e-9);
        assert!((blend - 0.5).abs() < 1.0e-6);
    }

    #[test]
    fn forward_loop_wraps_after_crossfade_window() {
        let mut reverse = false;
        let next = advance_sampler_loop(79.0, 2.0, &mut reverse, 101, true, 20.0, 80.0, false, 10.0);
        assert!((next - 31.0).abs() < 1.0e-9);
        assert!(!reverse);
    }

    #[test]
    fn reverse_loop_wraps_after_crossfade_window() {
        let mut reverse = true;
        let next = advance_sampler_loop(21.0, 2.0, &mut reverse, 101, true, 20.0, 80.0, false, 10.0);
        assert!((next - 69.0).abs() < 1.0e-9);
        assert!(reverse);
    }

    #[test]
    fn ping_pong_crossfades_into_reflected_head_at_both_turns() {
        let (upper_alternate, upper_blend) =
            sampler_ping_pong_crossfade(75.0, false, 20.0, 80.0, 10.0, 2.0).unwrap();
        assert!((upper_alternate - 73.0).abs() < 1.0e-9);
        assert!((upper_blend - 0.7).abs() < 1.0e-6);

        let (lower_alternate, lower_blend) =
            sampler_ping_pong_crossfade(25.0, true, 20.0, 80.0, 10.0, 2.0).unwrap();
        assert!((lower_alternate - 27.0).abs() < 1.0e-9);
        assert!((lower_blend - 0.7).abs() < 1.0e-6);
    }

    #[test]
    fn ping_pong_continues_from_crossfade_head_after_each_turn() {
        let mut reverse = false;
        let at_end = advance_sampler_loop(79.0, 2.0, &mut reverse, 101, true, 20.0, 80.0, true, 10.0);
        assert!((at_end - 69.0).abs() < 1.0e-9);
        assert!(reverse);

        let at_start = advance_sampler_loop(21.0, 2.0, &mut reverse, 101, true, 20.0, 80.0, true, 10.0);
        assert!((at_start - 31.0).abs() < 1.0e-9);
        assert!(!reverse);
    }

    #[test]
    fn ping_pong_crossfade_finishes_at_the_next_playback_position() {
        let (upper_alternate, upper_blend) =
            sampler_ping_pong_crossfade(79.0, false, 20.0, 80.0, 10.0, 2.0).unwrap();
        assert!((upper_alternate - 69.0).abs() < 1.0e-9);
        assert!((upper_blend - 1.0).abs() < 1.0e-6);

        let (lower_alternate, lower_blend) =
            sampler_ping_pong_crossfade(21.0, true, 20.0, 80.0, 10.0, 2.0).unwrap();
        assert!((lower_alternate - 31.0).abs() < 1.0e-9);
        assert!((lower_blend - 1.0).abs() < 1.0e-6);
    }

    #[test]
    fn ping_pong_allows_intro_before_loop_start() {
        let mut reverse = false;
        let next = advance_sampler_loop(10.0, 2.0, &mut reverse, 101, true, 20.0, 80.0, true, 5.0);
        assert_eq!(next, 12.0);
        assert!(!reverse);
    }

    #[test]
    fn disabled_loop_keeps_linear_playback_direction() {
        let mut forward = false;
        assert_eq!(advance_sampler_loop(50.0, 2.0, &mut forward, 101, false, 20.0, 80.0, false, 5.0), 52.0);
        let mut reverse = true;
        assert_eq!(advance_sampler_loop(50.0, 2.0, &mut reverse, 101, false, 20.0, 80.0, true, 5.0), 48.0);
    }
}
