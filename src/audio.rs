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


/// Keep a voice inside its normalized loop region after it reaches the loop boundary.
/// Forward playback wraps from end to start; reverse playback wraps from start to end.
fn wrap_sampler_position(
    position: f64,
    sample_length: usize,
    reverse: bool,
    enabled: bool,
    loop_start: f32,
    loop_end: f32,
) -> f64 {
    if !enabled || sample_length < 2 {
        return position;
    }

    let (start, end) = if loop_start <= loop_end {
        (loop_start, loop_end)
    } else {
        (loop_end, loop_start)
    };
    let last_frame = (sample_length - 1) as f64;
    let start_frame = start.clamp(0.0, 100.0) as f64 * 0.01 * last_frame;
    let end_frame = end.clamp(0.0, 100.0) as f64 * 0.01 * last_frame;
    let span = end_frame - start_frame;

    // A loop shorter than one frame cannot be interpolated safely.
    if span < 1.0 {
        return position;
    }

    if reverse {
        if position < start_frame {
            end_frame - (start_frame - position).rem_euclid(span)
        } else {
            position
        }
    } else if position > end_frame {
        start_frame + (position - end_frame).rem_euclid(span)
    } else {
        position
    }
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

        if sample_length > 0 {
            voice.sample_position = wrap_sampler_position(
                voice.sample_position,
                sample_length,
                voice.sample_reverse,
                sampler_loop_enabled,
                sampler_loop_start,
                sampler_loop_end,
            );
        }

        if sample_length > 0
            && voice.sample_position >= 0.0
            && voice.sample_position < sample_length as f64
        {
            // The sampler note has already been transposed before zone selection.
            // Only the distance from that selected sample's root changes playback pitch.
            let total_semitones = voice.sampler_note as f64 - sample_root_note as f64;

            let semitone_ratio =
                2.0_f64.powf(total_semitones / 12.0);

            // Convert the WAV sample rate to the host sample rate,
            // then apply the MIDI pitch ratio.
            let playback_increment =
                (sample.sample_rate as f64 / sample_rate.max(1.0) as f64)
                    * semitone_ratio;

            // A muted sampler still advances its playback cursor so that
            // restoring its level does not restart the note at an old position.
            if sampler_level > 0.0 {
                let position = voice.sample_position;
                let index = position.floor() as usize;
                let fraction = (position - index as f64) as f32;
                let next_index = (index + 1).min(sample_length - 1);

                // Linear interpolation works in either playback direction.
                let normalization_gain = sample.normalization_gain;
                let left_a = sample.left[index] * normalization_gain;
                let left_b = sample.left[next_index] * normalization_gain;
                let mut sample_left = left_a + (left_b - left_a) * fraction;

                let mut sample_right = if sample.is_stereo() {
                    let right_a = sample.right[index] * normalization_gain;
                    let right_b = sample.right[next_index] * normalization_gain;
                    right_a + (right_b - right_a) * fraction
                } else {
                    // Mono audio is duplicated after applying the same normalization gain.
                    sample_left
                };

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

            // Each voice advances independently through the WAV.
            if voice.sample_reverse {
                voice.sample_position -= playback_increment;
            } else {
                voice.sample_position += playback_increment;
            }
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
    use super::wrap_sampler_position;

    #[test]
    fn forward_playback_wraps_from_loop_end_to_start() {
        let position = wrap_sampler_position(81.0, 101, false, true, 20.0, 80.0);
        assert!((position - 21.0).abs() < 1.0e-9);
    }

    #[test]
    fn reverse_playback_wraps_from_loop_start_to_end() {
        let position = wrap_sampler_position(19.0, 101, true, true, 20.0, 80.0);
        assert!((position - 79.0).abs() < 1.0e-9);
    }

    #[test]
    fn reversed_marker_order_is_normalized() {
        let position = wrap_sampler_position(81.0, 101, false, true, 80.0, 20.0);
        assert!((position - 21.0).abs() < 1.0e-9);
    }

    #[test]
    fn disabled_loop_does_not_change_position() {
        assert_eq!(wrap_sampler_position(105.0, 101, false, false, 20.0, 80.0), 105.0);
    }

    #[test]
    fn loop_spanning_the_full_sample_wraps_at_the_end() {
        let position = wrap_sampler_position(101.0, 101, false, true, 0.0, 100.0);
        assert!((position - 1.0).abs() < 1.0e-9);
    }
}
