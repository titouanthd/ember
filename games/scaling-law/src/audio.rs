//! Sound, synthesised at start-up into WAV bytes (no asset files): a
//! soft tick for gradient steps, a blip for purchases, a rising chord
//! when a model deploys, a low hit for story cards, a long swell for a
//! new era, and an ambient drone that deepens with each era.

use ember::prelude::*;
use ember_servers::{AudioClipId, SoundId};

const RATE: u32 = 22_050;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sfx {
    Tick,
    Buy,
    Deny,
    Deploy,
    Event,
    Era,
    Ending,
}

/// Encodes mono 16-bit samples as a WAV file.
pub fn wav(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/// A tone: `(start s, freq Hz, length s, volume)` notes with soft
/// attack and exponential decay; `shape` 0 = sine, 1 = adds a fifth
/// harmonic shimmer.
fn tones(len: f32, notes: &[(f32, f32, f32, f32)], shape: f32) -> Vec<f32> {
    let n = (len * RATE as f32) as usize;
    let mut buf = vec![0.0f32; n];
    for &(start, freq, dur, vol) in notes {
        let s0 = (start * RATE as f32) as usize;
        let count = (dur * RATE as f32) as usize;
        for i in 0..count {
            let idx = s0 + i;
            if idx >= n {
                break;
            }
            let t = i as f32 / RATE as f32;
            let attack = (t / 0.01).min(1.0);
            let decay = (-t * 4.0 / dur).exp();
            let ph = std::f32::consts::TAU * freq * t;
            let wave = ph.sin() + shape * 0.3 * (ph * 2.0).sin() + shape * 0.15 * (ph * 3.0).sin();
            buf[idx] += wave * attack * decay * vol;
        }
    }
    buf
}

fn noise_hit(len: f32, freq: f32, vol: f32) -> Vec<f32> {
    let n = (len * RATE as f32) as usize;
    let mut seed: u32 = 12345;
    let mut lp = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            let white = (seed >> 9) as f32 / (1u32 << 23) as f32 * 2.0 - 1.0;
            lp += (white - lp) * 0.08;
            let env = (-t * 3.0).exp();
            let tone = (std::f32::consts::TAU * freq * t * (1.0 - t * 0.3)).sin();
            (tone * 0.8 + lp * 0.5) * env * vol
        })
        .collect()
}

fn drone(len: f32, base: f32) -> Vec<f32> {
    let n = (len * RATE as f32) as usize;
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let lfo = (std::f32::consts::TAU * t / len).sin() * 0.5 + 0.5;
            let f = |m: f32| (std::f32::consts::TAU * base * m * t).sin();
            (f(1.0) * 0.5 + f(1.5) * 0.25 * lfo + f(2.0) * 0.15 + f(3.01) * 0.06) * 0.22
        })
        .collect()
}

pub fn clip_bytes(sfx: Sfx) -> Vec<u8> {
    let samples = match sfx {
        Sfx::Tick => tones(0.08, &[(0.0, 1320.0, 0.06, 0.18)], 0.0),
        Sfx::Buy => tones(
            0.18,
            &[(0.0, 660.0, 0.08, 0.25), (0.05, 990.0, 0.12, 0.22)],
            0.5,
        ),
        Sfx::Deny => tones(0.15, &[(0.0, 180.0, 0.12, 0.25)], 1.0),
        Sfx::Deploy => tones(
            1.4,
            &[
                (0.0, 523.25, 1.0, 0.25),
                (0.1, 659.25, 1.0, 0.22),
                (0.2, 783.99, 1.0, 0.22),
                (0.3, 1046.5, 1.1, 0.2),
            ],
            0.6,
        ),
        Sfx::Event => noise_hit(1.2, 70.0, 0.6),
        Sfx::Era => {
            let mut a = noise_hit(3.0, 55.0, 0.7);
            let b = tones(
                3.0,
                &[
                    (0.3, 220.0, 2.6, 0.18),
                    (0.6, 329.6, 2.3, 0.15),
                    (0.9, 440.0, 2.0, 0.12),
                ],
                1.0,
            );
            for (x, y) in a.iter_mut().zip(b) {
                *x += y;
            }
            a
        }
        Sfx::Ending => tones(
            5.0,
            &[
                (0.0, 110.0, 5.0, 0.25),
                (0.5, 164.8, 4.5, 0.2),
                (1.0, 220.0, 4.0, 0.15),
                (1.5, 277.2, 3.5, 0.12),
            ],
            1.0,
        ),
    };
    wav(&samples)
}

/// Ambient loop for era `era`: a drone a little lower and fuller each era.
pub fn drone_bytes(era: usize) -> Vec<u8> {
    let base = [110.0, 98.0, 87.3, 73.4, 65.4][era.min(4)];
    wav(&drone(8.0, base))
}

pub struct Audio {
    clips: Vec<(Sfx, AudioClipId)>,
    drones: Vec<AudioClipId>,
    playing_drone: Option<(usize, SoundId)>,
    pub muted: bool,
}

impl Audio {
    pub fn load(audio: &mut dyn AudioServer) -> Self {
        let all = [
            Sfx::Tick,
            Sfx::Buy,
            Sfx::Deny,
            Sfx::Deploy,
            Sfx::Event,
            Sfx::Era,
            Sfx::Ending,
        ];
        let clips = all
            .iter()
            .filter_map(|&s| audio.load_clip(&clip_bytes(s)).ok().map(|id| (s, id)))
            .collect();
        let drones = (0..5)
            .filter_map(|e| audio.load_clip(&drone_bytes(e)).ok())
            .collect();
        Self {
            clips,
            drones,
            playing_drone: None,
            muted: false,
        }
    }

    pub fn play(&self, audio: &mut dyn AudioServer, sfx: Sfx) {
        if self.muted {
            return;
        }
        if let Some((_, id)) = self.clips.iter().find(|(s, _)| *s == sfx)
            && audio.is_clip_ready(*id)
        {
            let vol = match sfx {
                Sfx::Tick => 0.35,
                Sfx::Buy => 0.45,
                _ => 0.8,
            };
            audio.play(*id, vol, 1.0);
        }
    }

    /// Keeps the drone of `era` running (or none, with `None`).
    pub fn ambience(&mut self, audio: &mut dyn AudioServer, era: Option<usize>) {
        let want = if self.muted { None } else { era };
        if self.playing_drone.map(|(e, _)| e) == want {
            return;
        }
        if let Some((_, sound)) = self.playing_drone.take() {
            audio.stop(sound);
        }
        if let Some(e) = want
            && let Some(&id) = self.drones.get(e)
            && audio.is_clip_ready(id)
        {
            self.playing_drone = Some((e, audio.play_looped(id, 0.22)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_header_is_valid() {
        let bytes = clip_bytes(Sfx::Tick);
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..12], b"WAVE");
        let data = u32::from_le_bytes([bytes[40], bytes[41], bytes[42], bytes[43]]);
        assert_eq!(data as usize, bytes.len() - 44);
    }
}
