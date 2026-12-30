//! The two songs that the radio and the gramophone know. They are made up here, note by note, as soon as somebody wants to hear them, and quiet.
use std::f32::consts::TAU;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Song {
    Radio,
    Waltz,
}
/// Samples in a second.
const RATE: usize = 22_050;
/// Half tones above the lowest C, or a rest, and how many beats.
type Notes = &'static [(i32, f32)];
const REST: i32 = -99;

#[rustfmt::skip]
const RADIO: Notes = &[
    (36, 1.0), (40, 0.5), (43, 1.5), (45, 0.5), (43, 0.5), (40, 1.0), (38, 1.0), (41, 0.5), (45, 1.5), (43, 1.0),
    (40, 0.5), (43, 0.5), (48, 1.0), (47, 0.5), (45, 1.5), (43, 0.5), (41, 0.5), (40, 1.0), (38, 2.0), (REST, 0.5),
    (43, 0.5), (45, 1.0), (48, 0.5), (50, 1.5), (48, 0.5), (45, 0.5), (43, 1.0), (40, 1.0), (41, 0.5), (43, 1.5), (REST, 0.5),
    (36, 0.5), (38, 0.5), (40, 1.0), (41, 0.5), (43, 1.5), (45, 1.0), (43, 1.0),
    (45, 0.5), (43, 1.0), (40, 0.5), (38, 1.5), (40, 0.5), (38, 0.5), (36, 3.0),
];
/// The lowest note of every four beats, and whether it is a minor one.
const UNDER_RADIO: &[(i32, bool)] = &[(12, false), (12, false), (17, false), (19, false), (12, false), (17, false), (21, true), (19, false), (17, false), (12, false)];
#[rustfmt::skip]
const WALTZ: Notes = &[
    (41, 2.0), (45, 1.0), (48, 2.0), (45, 1.0), (46, 1.0), (45, 1.0), (43, 1.0), (45, 3.0),
    (43, 2.0), (46, 1.0), (50, 2.0), (46, 1.0), (48, 1.0), (46, 1.0), (45, 1.0), (43, 3.0),
    (41, 2.0), (45, 1.0), (53, 2.0), (50, 1.0), (48, 1.0), (50, 1.0), (45, 1.0), (46, 3.0),
    (43, 1.0), (45, 1.0), (46, 1.0), (48, 2.0), (40, 1.0), (41, 3.0), (41, 3.0),
];
/// And here of every three.
#[rustfmt::skip]
const UNDER_WALTZ: &[(i32, bool)] = &[(17, false), (17, false), (12, false), (17, false), (19, true), (19, true), (12, false), (12, false),
    (17, false), (17, false), (14, true), (10, false), (19, true), (12, false), (17, false), (17, false)];

impl Song {
    /// Beats in a second.
    pub fn beat(self) -> f32 {
        match self {
            Song::Radio => 2.0,
            Song::Waltz => 2.5,
        }
    }
    fn notes(self) -> (Notes, &'static [(i32, bool)], usize) {
        match self {
            Song::Radio => (RADIO, UNDER_RADIO, 4),
            Song::Waltz => (WALTZ, UNDER_WALTZ, 3),
        }
    }
    /// Seconds, with the last note fading away.
    pub fn long(self) -> f32 {
        let (_, under, bar) = self.notes();
        (under.len() * bar) as f32 / self.beat() + 0.6
    }
    /// The whole song the way Windows wants to have it: a file in memory.
    fn wave(self) -> Vec<u8> {
        let (notes, under, bar) = self.notes();
        let beat = RATE as f32 / self.beat();
        let mut out = vec![0f32; (self.long() * RATE as f32) as usize];
        // One note: from where, how long it is held, how high, how loud, and how much of each overtone is in it.
        let mut play = |from: f32, held: f32, note: i32, loud: f32, over: [f32; 4], fades: f32| {
            let step = TAU * 65.406 * 2f32.powf(note as f32 / 12.0) / RATE as f32;
            let (from, held) = (from as usize, held as usize);
            for i in 0..held + RATE / 12 {
                let Some(o) = out.get_mut(from + i) else { break };
                let t = i as f32 / RATE as f32;
                let rise = (t / 0.008).min(1.0);
                let end = 1.0 - (i.saturating_sub(held) as f32 / (RATE / 12) as f32);
                // It trembles a little once it is held.
                let a = i as f32 * step + 0.06 * (t * 34.0).sin() * (t * 3.0).min(1.0);
                let tone: f32 = over.iter().enumerate().map(|(n, much)| much * (a * (n + 1) as f32).sin()).sum();
                *o += tone * loud * rise * end * (-t * fades).exp();
            }
        };
        let mut at = 0.0;
        for (note, long) in notes {
            if *note != REST {
                let over = if self == Song::Radio { [1.0, 0.32, 0.22, 0.05] } else { [1.0, 0.55, 0.30, 0.18] };
                play(at * beat, long * beat * 0.9, *note, 0.30, over, if self == Song::Radio { 1.9 } else { 0.9 });
            }
            at += long;
        }
        for (i, (low, minor)) in under.iter().enumerate() {
            let from = (i * bar) as f32 * beat;
            play(from, beat * 0.8, *low, 0.34, [1.0, 0.4, 0.1, 0.0], 3.0);
            // And the chord on all the others.
            for b in 1..bar {
                for up in [12, if *minor { 15 } else { 16 }, 19] {
                    play(from + b as f32 * beat, beat * 0.35, low + up, 0.075, [1.0, 0.3, 0.0, 0.0], 5.0);
                }
            }
        }
        if self == Song::Waltz {
            // It is an old record.
            let mut n = 0x2545_f491u32;
            let mut dust = 0.0f32;
            for o in &mut out {
                n ^= n << 13;
                n ^= n >> 17;
                n ^= n << 5;
                let r = n as f32 / u32::MAX as f32 - 0.5;
                dust = if n % 5000 == 0 { r * 0.35 } else { dust * 0.72 };
                *o += r * 0.012 + dust;
            }
        }
        // Quiet: this stands in a corner of the room.
        let loudest = out.iter().fold(0.01f32, |m, s| m.max(s.abs()));
        let data = out.iter().flat_map(|s| ((s / loudest * 0.24 * i16::MAX as f32) as i16).to_le_bytes());
        let n = (out.len() * 2) as u32;
        let mut all = Vec::with_capacity(44 + n as usize);
        all.extend(b"RIFF");
        all.extend((36 + n).to_le_bytes());
        all.extend(b"WAVEfmt ");
        all.extend(16u32.to_le_bytes());
        // Plain samples, one ear.
        [1u16, 1].iter().for_each(|v| all.extend(v.to_le_bytes()));
        [RATE as u32, RATE as u32 * 2].iter().for_each(|v| all.extend(v.to_le_bytes()));
        [2u16, 16].iter().for_each(|v| all.extend(v.to_le_bytes()));
        all.extend(b"data");
        all.extend(n.to_le_bytes());
        all.extend(data);
        all
    }
}

/// Windows reads it while it plays, so it stays.
static WAVES: [OnceLock<Vec<u8>>; 2] = [OnceLock::new(), OnceLock::new()];

/// From the beginning, instead of what plays now. Not while we test: nobody has asked for that.
pub fn play(song: Song) {
    if cfg!(test) {
        return;
    }
    use windows::Win32::Media::Audio::*;
    let wave = WAVES[song as usize].get_or_init(|| song.wave());
    unsafe {
        let _ = PlaySoundW(windows::core::PCWSTR(wave.as_ptr().cast()), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
    }
}
pub fn stop() {
    if cfg!(test) {
        return;
    }
    use windows::Win32::Media::Audio::*;
    unsafe {
        let _ = PlaySoundW(windows::core::PCWSTR::null(), None, SND_FLAGS(0));
    }
}
/// Both of them as files, to listen to while working on them.
pub fn draw(dir: &str) -> windows::core::Result<()> {
    for (name, song) in [("radio", Song::Radio), ("waltz", Song::Waltz)] {
        let _ = std::fs::write(format!("{dir}/song-{name}.wav"), song.wave());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_songs_are_whole() {
        for song in [Song::Radio, Song::Waltz] {
            let (notes, under, bar) = song.notes();
            assert_eq!(notes.iter().map(|n| n.1).sum::<f32>(), (under.len() * bar) as f32, "{song:?}");
            assert!((15.0..25.0).contains(&song.long()));
            let w = song.wave();
            assert_eq!(w.len(), 44 + 2 * (song.long() * RATE as f32) as usize);
            assert_eq!((&w[..4], &w[8..16], &w[36..40]), (&b"RIFF"[..], &b"WAVEfmt "[..], &b"data"[..]));
            assert_eq!(u32::from_le_bytes(w[40..44].try_into().unwrap()) as usize, w.len() - 44);
            let all: Vec<i16> = w[44..].chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
            // Quiet, and silent in the end.
            let loudest = |s: &[i16]| s.iter().map(|v| v.unsigned_abs()).max().unwrap();
            assert!((6000..9000).contains(&loudest(&all)), "{}", loudest(&all));
            assert!(loudest(&all[all.len() - 400..]) < 400, "{}", loudest(&all[all.len() - 400..]));
        }
    }
}
