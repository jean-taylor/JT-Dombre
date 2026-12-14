
use crate::oscillator::Waveform;
use crate::sampler::SampleData;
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
    octaves: [f32; OSCILLATOR_COUNT],
    phases: [f32; OSCILLATOR_COUNT],
    sample: Option<&SampleData>,
    sampler_level: f32,
    sampler_phase_invert: bool,
    sampler_transpose: f32,
    sampler_octave: f32,
) -> (f32, f32) {
    if !voice.active {
        return (0.0, 0.0);
    }

    // One shared envelope controls the entire voice.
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

    // --------------------------------------------------
    // FOUR OSCILLATORS
    // --------------------------------------------------

    for index in 0..OSCILLATOR_COUNT {
        // Skip completely silent oscillators.
        if levels[index] <= 0.0 {
            continue;
        }

        // Detune is measured in cents.
        let detune_ratio = 2.0_f32.powf(detunes[index] / 1200.0);
        let octave_ratio = 2.0_f32.powf(octaves[index]);

        let frequency = base_frequency * detune_ratio * octave_ratio;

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

    // --------------------------------------------------
    // WAV SAMPLER
    // --------------------------------------------------

    if let Some(sample) = sample {
        let sample_length = sample.len();

        if sample_length > 0
            && voice.sample_position >= 0.0
            && voice.sample_position < sample_length as f64
        {
            // C4 (MIDI note 60) remains the fixed reference pitch.
            // Transpose shifts by semitones; octave shifts by 12 semitones.
            let total_semitones =
                voice.note as f64 - 60.0
                + sampler_transpose as f64
                + sampler_octave as f64 * 12.0;

            let semitone_ratio =
                2.0_f64.powf(total_semitones / 12.0);

            // Convert the WAV sample rate to the host sample rate,
            // then apply the MIDI pitch ratio.
            let playback_increment =
                (sample.sample_rate as f64 / sample_rate.max(1.0) as f64)
                    * semitone_ratio;

            let position = voice.sample_position;
            let index = position.floor() as usize;
            let fraction = (position - index as f64) as f32;

            let next_index = (index + 1).min(sample_length - 1);

            // Linear interpolation works in either playback direction.
            let left_a = sample.left[index];
            let left_b = sample.left[next_index];

            let mut sample_left =
                left_a + (left_b - left_a) * fraction;

            let mut sample_right = if sample.is_stereo() {
                let right_a = sample.right[index];
                let right_b = sample.right[next_index];

                right_a + (right_b - right_a) * fraction
            } else {
                // Mono WAV: duplicate the signal to both channels.
                sample_left
            };

            // These controls affect the sampler only, not the oscillators.
            let polarity = if sampler_phase_invert { -1.0 } else { 1.0 };
            let sample_gain = sampler_level.clamp(0.0, 100.0) * 0.01 * polarity;
            sample_left *= sample_gain;
            sample_right *= sample_gain;

            left += sample_left;
            right += sample_right;

            // Each voice advances independently through the WAV.
            if voice.sample_reverse {
                voice.sample_position -= playback_increment;
            } else {
                voice.sample_position += playback_increment;
            }
        }
    }

    // Shared velocity and envelope affect oscillators and sampler.
    let envelope_gain = voice.envelope * voice.velocity;

    (
        left * envelope_gain,
        right * envelope_gain,
    )
}
