
use crate::oscillator::Waveform;
use crate::voice::Voice;
use crate::OSCILLATOR_COUNT;

pub(crate) fn next_voice_sample(
    voice: &mut Voice,
    sample_rate: f32,
    attack_ms: f32,
    waveforms: [Waveform; OSCILLATOR_COUNT],
    levels: [f32; OSCILLATOR_COUNT],
    pans: [f32; OSCILLATOR_COUNT],
    detunes: [f32; OSCILLATOR_COUNT],
    phases: [f32; OSCILLATOR_COUNT],
) -> (f32, f32) {
    if !voice.active {
        return (0.0, 0.0);
    }

    // One shared envelope controls all four oscillators.
    if voice.releasing {
        voice.envelope =
            (voice.envelope - voice.release_step).max(0.0);

        if voice.envelope <= 0.00001 {
            voice.active = false;
            return (0.0, 0.0);
        }
    } else {
        let attack_samples =
            (attack_ms.max(1.0) * 0.001 * sample_rate).max(1.0);

        voice.envelope =
            (voice.envelope + 1.0 / attack_samples).min(1.0);
    }

    let base_frequency =
        nih_plug::prelude::util::midi_note_to_freq(voice.note);

    let mut left = 0.0;
    let mut right = 0.0;

    for index in 0..OSCILLATOR_COUNT {
        // Skip completely silent oscillators.
        // No waveform, detune, pan or phase calculations.
        if levels[index] <= 0.0 {
            continue;
        }

        // Detune is measured in cents.
        let detune_ratio = 2.0_f32.powf(detunes[index] / 1200.0);

        let frequency = base_frequency * detune_ratio;

        let phase_increment =
            (frequency / sample_rate).clamp(0.0, 0.49);

        // Phase control offsets the oscillator's waveform position.
        let phase_offset = (phases[index] / 360.0).rem_euclid(1.0);

        let playback_phase =
            (voice.phases[index] + phase_offset).rem_euclid(1.0);

        let oscillator = waveforms[index].sample(
            playback_phase,
            phase_increment,
        );

        let signal = oscillator * levels[index];

        // Linear panning.
        let pan = (pans[index] / 100.0).clamp(-1.0, 1.0);

        let left_gain = if pan > 0.0 { 1.0 - pan } else { 1.0 };
        let right_gain = if pan < 0.0 { 1.0 + pan } else { 1.0 };

        left += signal * left_gain;
        right += signal * right_gain;

        // Advance only active oscillators.
        voice.phases[index] += phase_increment;

        if voice.phases[index] >= 1.0 {
            voice.phases[index] -= 1.0;
        }
    }

    let envelope_gain = voice.envelope * voice.velocity;

    (
        left * envelope_gain,
        right * envelope_gain,
    )
}
