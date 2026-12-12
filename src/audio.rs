
use crate::oscillator::Waveform;
use crate::voice::Voice;
use crate::OSCILLATOR_COUNT;

pub(crate) fn next_voice_sample(
    voice: &mut Voice,
    sample_rate: f32,
    attack_ms: f32,
    waveforms: [Waveform; OSCILLATOR_COUNT],
    levels: [f32; OSCILLATOR_COUNT],
) -> f32 {
    if !voice.active {
        return 0.0;
    }

    // One shared envelope controls all four oscillators.
    if voice.releasing {
        voice.envelope =
            (voice.envelope - voice.release_step).max(0.0);

        if voice.envelope <= 0.00001 {
            voice.active = false;
            return 0.0;
        }
    } else {
        let attack_samples =
            (attack_ms.max(1.0) * 0.001 * sample_rate).max(1.0);

        voice.envelope =
            (voice.envelope + 1.0 / attack_samples).min(1.0);
    }

    let frequency = nih_plug::prelude::util::midi_note_to_freq(voice.note);
    let phase_increment =
        (frequency / sample_rate).clamp(0.0, 0.49);

    let mut mixed = 0.0;

    for index in 0..OSCILLATOR_COUNT {
        let oscillator = waveforms[index].sample(
            voice.phases[index],
            phase_increment,
        );

        mixed += oscillator * levels[index];

        voice.phases[index] += phase_increment;

        if voice.phases[index] >= 1.0 {
            voice.phases[index] -= 1.0;
        }
    }

    mixed * voice.envelope * voice.velocity
}

