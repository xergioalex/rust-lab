//! A synthesizer: a wave, a filter and an envelope. The answer is the sound.

use std::f32::consts::TAU;

const RATE: f32 = 44_100.0;

#[derive(Clone, Copy)]
enum Wave {
    Sine,
    Triangle,
    Saw,
    Square,
}

impl Wave {
    /// The height of the wave at a moment of its turn, from 0 to 1.
    fn at(self, turn: f32, step: f32) -> f32 {
        match self {
            Wave::Sine => (turn * TAU).sin(),
            Wave::Triangle => 1.0 - 4.0 * (turn - 0.5).abs(),
            Wave::Saw => 2.0 * turn - 1.0 - smooth(turn, step),
            Wave::Square => {
                let edge = smooth(turn, step) - smooth((turn + 0.5) % 1.0, step);
                (if turn < 0.5 { 1.0 } else { -1.0 }) + edge
            }
        }
    }
}

/// Rounds the corner of a jump. A perfect jump has sounds so high that they
/// come back as false notes.
fn smooth(turn: f32, step: f32) -> f32 {
    if turn < step {
        let t = turn / step;
        2.0 * t - t * t - 1.0
    } else if turn > 1.0 - step {
        let t = (turn - 1.0) / step;
        t * t + 2.0 * t + 1.0
    } else {
        0.0
    }
}

/// How loud the note is at each moment: attack, decay, sustain and release.
struct Envelope {
    attack: f32,
    decay: f32,
    sustain: f32,
    release: f32,
}

impl Envelope {
    fn at(&self, time: f32, held: f32) -> f32 {
        let pressed = |t: f32| {
            if t < self.attack {
                t / self.attack
            } else {
                let after = (t - self.attack) / self.decay;
                1.0 - (1.0 - self.sustain) * after.min(1.0)
            }
        };
        if time < held {
            pressed(time)
        } else {
            pressed(held) * (1.0 - (time - held) / self.release).max(0.0)
        }
    }
}

struct Sound {
    wave: Wave,
    /// Where the filter closes, in hertz, and how much it whistles there.
    cutoff: f32,
    ring: f32,
    envelope: Envelope,
    voices: usize,
}

/// Adds a note to the tape.
fn play(tape: &mut [f32], sound: &Sound, note: f32, start: f32, held: f32) {
    let pitch = 440.0 * 2f32.powf((note - 69.0) / 12.0);
    let first = (start * RATE) as usize;
    let length = ((held + sound.envelope.release) * RATE) as usize;
    let mut turns: Vec<f32> = (0..sound.voices).map(|v| v as f32 * 0.37 % 1.0).collect();
    let (mut low, mut band) = (0.0, 0.0);
    for (i, out) in tape.iter_mut().skip(first).take(length).enumerate() {
        let time = i as f32 / RATE;
        let loud = sound.envelope.at(time, held);
        let mut mix = 0.0;
        for (v, turn) in turns.iter_mut().enumerate() {
            // Several voices, a little out of tune, sound like a choir.
            let detune = 1.0 + (v as f32 - (sound.voices - 1) as f32 / 2.0) * 0.004;
            let step = pitch * detune / RATE;
            mix += sound.wave.at(*turn, step);
            *turn = (*turn + step) % 1.0;
        }
        mix /= sound.voices as f32;
        // A state variable filter. The envelope also opens it.
        let cutoff = (sound.cutoff * (0.35 + 0.65 * loud)).min(RATE * 0.45);
        let g = (std::f32::consts::PI * cutoff / RATE).tan();
        let k = 2.0 - 1.9 * sound.ring;
        let high = (mix - (g + k) * band - low) / (1.0 + g * (g + k));
        let new_band = band + g * high;
        let new_low = low + g * new_band;
        // The filter remembers where it is going, not only where it is.
        band = new_band + g * high;
        low = new_low + g * new_band;
        *out += new_low * loud * 0.6;
    }
}

/// Takes "wave cutoff ring attack decay sustain release voices echo" and, on
/// each line, "note start seconds". Answers the samples, as 32-bit numbers.
pub fn render(input: &str) -> Vec<f32> {
    let mut lines = input.lines();
    let first = lines.next().unwrap_or("");
    let (name, rest) = first.split_once(' ').unwrap_or((first, ""));
    let dials: Vec<f32> = rest.split(' ').flat_map(str::parse).collect();
    let [cutoff, ring, attack, decay, sustain, release, voices, echo] = dials[..] else {
        panic!("the synthesizer needs a wave and eight numbers");
    };
    let seconds = |value: f32| value.clamp(0.002, 3.0);
    let sound = Sound {
        wave: match name {
            "sine" => Wave::Sine,
            "triangle" => Wave::Triangle,
            "square" => Wave::Square,
            _ => Wave::Saw,
        },
        cutoff: cutoff.clamp(40.0, 16_000.0),
        ring: ring.clamp(0.0, 1.0),
        envelope: Envelope {
            attack: seconds(attack),
            decay: seconds(decay),
            sustain: sustain.clamp(0.0, 1.0),
            release: seconds(release),
        },
        voices: (voices as usize).clamp(1, 7),
    };
    let notes: Vec<[f32; 3]> = lines
        .take(64)
        .filter_map(|line| {
            let numbers: Vec<f32> = line.split(' ').flat_map(str::parse).collect();
            let &[note, start, held] = &numbers[..] else {
                return None;
            };
            Some([
                note.clamp(12.0, 120.0),
                start.clamp(0.0, 12.0),
                held.clamp(0.02, 4.0),
            ])
        })
        .collect();
    let echo = echo.clamp(0.0, 0.8);
    let end = notes
        .iter()
        .map(|[_, start, held]| start + held)
        .fold(0.0, f32::max);
    let tail = sound.envelope.release + if echo > 0.0 { 1.5 } else { 0.05 };
    let mut tape = vec![0.0; ((end + tail) * RATE) as usize];
    for [note, start, held] in notes {
        play(&mut tape, &sound, note, start, held);
    }
    let gap = (RATE * 0.3) as usize;
    for i in gap..tape.len() {
        tape[i] += tape[i - gap] * echo * 0.6;
    }
    // Many notes together would go over the top. This bends them softly.
    let ending = (RATE * 0.03) as usize;
    let last = tape.len();
    for (i, sample) in tape.iter_mut().enumerate() {
        *sample = sample.tanh() * ((last - i) as f32 / ending as f32).min(1.0);
    }
    tape
}

labkit::bytes_demo!(|input: &[u8]| {
    let samples = render(&String::from_utf8_lossy(input));
    samples
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .collect::<Vec<u8>>()
});

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: &str = "sine 16000 0 0.01 0.1 1 0.05 1 0";

    #[test]
    fn la_is_440_turns_per_second() {
        let tape = render(&format!("{PLAIN}\n69 0 1"));
        let ups = tape[4410..4410 + 22_050]
            .windows(2)
            .filter(|w| w[0] < 0.0 && w[1] >= 0.0)
            .count();
        assert!((219..=221).contains(&ups), "{ups}");
    }

    #[test]
    fn it_never_goes_over_the_top() {
        let chord: String = (0..40).map(|i| format!("\n{} 0 1", 40 + i)).collect();
        for wave in ["sine", "saw", "square", "triangle"] {
            let tape = render(&format!("{wave} 900 1 0.002 0.1 1 0.1 7 0.8{chord}"));
            assert!(
                tape.iter().all(|s| s.is_finite() && s.abs() <= 1.0),
                "{wave}"
            );
        }
    }

    #[test]
    fn the_filter_takes_the_high_part_away() {
        // How much the sound changes from one sample to the next.
        let rough = |cutoff: u32| -> f32 {
            let tape = render(&format!("saw {cutoff} 0 0.01 0.1 1 0.05 1 0\n57 0 1"));
            let size: f32 = tape.iter().map(|s| s * s).sum();
            tape.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum::<f32>() / size
        };
        assert!(rough(300) < rough(8000) / 2.0);
    }

    #[test]
    fn it_begins_and_ends_in_silence() {
        let tape = render(&format!("{PLAIN}\n60 0 0.5"));
        assert!(tape[0].abs() < 0.01 && tape[tape.len() - 1].abs() < 0.01);
    }
}
