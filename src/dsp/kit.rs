//! The two drummers. One has a bass drum on a strap and, bolted to the top
//! of it, a cymbal that he plays with a screwdriver in the other hand; the
//! other a snare with a cowbell on its hoop. Whoever is walking behind them
//! claps, or has brought a tambourine.

use super::bank::RUN;
use super::design::{Kind, designs};
use super::drum::{Blow, Drum, Person, Setup};
use super::people::People;
use super::strike;

/// What can be asked of them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Stroke {
    Bass,
    /// With the other head held.
    Dead,
    Hoop,
    Snare,
    /// Rim and head together.
    Shot,
    /// Stick laid across.
    Side,
    /// Pressed until it buzzes.
    Roll,
    Ting,
    /// Struck, and grabbed.
    Choke,
    Crash,
    Dome,
    Cowbell,
    /// With the hand on it.
    Stopped,
    Tambourine,
    Clap,
}

impl Stroke {
    /// The key's stroke: General MIDI's, or, `low`, the half octave below
    /// the sousaphone.
    pub fn of(key: u8, low: bool) -> Option<Self> {
        use Stroke::*;
        Some(if low {
            match key {
                27 => Ting,
                26 => Snare,
                25 => Clap,
                24 => Bass,
                23 => Dead,
                22 => Shot,
                21 => Roll,
                20 => Side,
                19 => Cowbell,
                18 => Crash,
                17 => Choke,
                16 => Tambourine,
                15 => Stopped,
                _ => return None,
            }
        } else {
            match key {
                35 => Dead,
                36 => Bass,
                37 => Side,
                38 => Snare,
                39 => Clap,
                40 => Shot,
                41 | 43 => Hoop,
                42 | 44 => Choke,
                45 | 47 => Roll,
                46 | 51 | 59 => Ting,
                49 | 52 | 55 | 57 => Crash,
                53 => Dome,
                54 => Tambourine,
                56 | 67 => Cowbell,
                68 => Stopped,
                _ => return None,
            }
        })
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Hit {
    pub stroke: Stroke,
    /// 0 … 1.
    pub velocity: f32,
}

/// What is heard from a place of its own: bass drum, snare, cymbal, cowbell,
/// and the people behind, left and right.
pub const PIECES: usize = 6;
const HEARD: [Kind; 4] = [Kind::Bass, Kind::Snare, Kind::Cymbal, Kind::Cowbell];
const PEOPLE: usize = 4;

/// How the drums are set up.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tone {
    /// Semitones.
    pub bass: f32,
    pub snare: f32,
    /// 0 rings as it likes, 1 has a pillow in it.
    pub muffle: f32,
    pub wires: f32,
    /// How long the cymbal is let ring, against as built.
    pub ring: f32,
    /// How many clap, and how far from each other in time.
    pub claps: usize,
    pub loose: f32,
}

impl Default for Tone {
    fn default() -> Self {
        Self { bass: 0.0, snare: 0.0, muffle: 0.10, wires: 0.50, ring: 1.0, claps: 8, loose: 0.35 }
    }
}

/// How a piece is set up for that.
fn setup(kind: Kind, t: &Tone) -> Setup {
    let s = Setup { air: 1.0, ..Setup::default() };
    match kind {
        // From three seconds, as built, to a thud of a fifth of one.
        Kind::Bass => Setup { tune: t.bass, ring: (1.0 - t.muffle).powi(2) + 0.06, ..s },
        Kind::Snare => Setup { tune: t.snare, wires: t.wires, ..s },
        Kind::Cymbal => Setup { ring: t.ring, ..s },
        Kind::Cowbell => s,
    }
}

pub struct Kit {
    drums: [Drum; HEARD.len()],
    people: People,
    tone: Tone,
    /// Loudest of each since last asked, for the picture.
    pub loud: [f32; PIECES],
    mends: [Mend; HEARD.len()],
    /// What a mend keeps from one sample to the next, and what it gives.
    lasts: [f32; 2],
}

/// A drum that is tuned while it rings is another drum from one sample to
/// the next. The difference, and that between where the two are going, is let
/// go in a few milliseconds.
#[derive(Clone, Copy, Default)]
struct Mend {
    /// The last sample there was, and what each of those before it was up on
    /// the one before.
    last: f32,
    rise: f32,
    torn: bool,
    gap: [f32; 2],
}

impl Mend {
    fn run(&mut self, x: &mut [f32], [keep, give]: [f32; 2]) {
        let rise = |x: &[f32]| (x[x.len() - 1] - x[0]) / (x.len() - 1).max(1) as f32;
        if std::mem::take(&mut self.torn) {
            let turn = (rise(x) - self.rise) / give;
            self.gap = [self.last + self.rise - x[0] - turn, turn];
        }
        if self.gap[0].abs() + self.gap[1].abs() > 1e-6 {
            for x in x.iter_mut() {
                *x += self.gap[0] + self.gap[1];
                self.gap = [keep * self.gap[0], keep * (self.gap[1] + give * self.gap[0])];
            }
        }
        self.last = x[x.len() - 1];
        self.rise = rise(x);
    }
}

impl Kit {
    pub fn new(fs: f64, seed: u64) -> Self {
        let who = Person { cents: 0.0, ring: 1.0, hard: 1.0, reach: 1.0, strength: 1.0 };
        let mut s = Self {
            drums: HEARD.map(|k| Drum::new(&designs()[k as usize], fs, who, seed + k as u64)),
            people: People::new(fs, seed),
            tone: Tone::default(),
            loud: [0.0; PIECES],
            mends: [Mend::default(); HEARD.len()],
            lasts: [(-1.0 / (0.001 * fs)).exp() as f32, (1.0 / (0.001 * fs)) as f32],
        };
        s.set(&Tone::default(), true);
        s
    }

    /// Tighten a screw, put a pillow in. Cheap where nothing has changed.
    pub fn set(&mut self, t: &Tone, all: bool) {
        for ((d, m), k) in self.drums.iter_mut().zip(&mut self.mends).zip(HEARD) {
            let want = setup(k, t);
            if all || want != setup(k, &self.tone) {
                m.torn = !d.is_idle();
                d.retune(want);
            }
        }
        self.tone = *t;
    }

    pub fn hit(&mut self, h: Hit, wait: u32) {
        use Stroke::*;
        use strike::Stroke as How;
        let (kind, stroke) = match h.stroke {
            Bass => (Kind::Bass, if h.velocity > 0.93 { How::Accent } else { How::Open }),
            Dead => (Kind::Bass, How::Muted),
            Hoop => (Kind::Bass, How::Rim),
            Snare => (Kind::Snare, How::Open),
            Shot => (Kind::Snare, How::Accent),
            Side => (Kind::Snare, How::Rim),
            Roll => (Kind::Snare, How::Buzz),
            Ting => (Kind::Cymbal, How::Open),
            Choke => (Kind::Cymbal, How::Muted),
            Crash => (Kind::Cymbal, How::Accent),
            Dome => (Kind::Cymbal, How::Rim),
            Cowbell => (Kind::Cowbell, How::Open),
            Stopped => (Kind::Cowbell, How::Muted),
            Tambourine => return self.people.shake(h.velocity),
            Clap => return self.people.clap(h.velocity, self.tone.claps, self.tone.loose, wait),
        };
        self.drums[kind as usize].hit(Blow { stroke, velocity: h.velocity, wait });
    }

    pub fn silence(&mut self) {
        for d in &mut self.drums {
            d.silence();
        }
        self.people.silence();
        self.loud = [0.0; PIECES];
        self.mends = [Mend::default(); HEARD.len()];
    }

    pub fn is_idle(&self) -> bool {
        self.people.is_idle() && self.drums.iter().all(Drum::is_idle)
    }

    /// Each piece into a line of its own, `n` (≤ [`RUN`]) samples; a line
    /// that says false is left alone. `tick` as in [`Drum::play`].
    pub fn run(&mut self, out: &mut [[f32; RUN]; PIECES], n: usize, tick: Option<u32>) -> [bool; PIECES] {
        let mut on = [false; PIECES];
        for (i, ((d, m), out)) in self.drums.iter_mut().zip(&mut self.mends).zip(out.iter_mut()).enumerate() {
            if d.is_idle() {
                *m = Mend::default();
            } else {
                out[..n].fill(0.0);
                d.play(&mut out[..n], tick);
                m.run(&mut out[..n], self.lasts);
                on[i] = true;
            }
        }
        if !self.people.is_idle() {
            let [l, r] = &mut out[PEOPLE..] else { unreachable!("two sides") };
            self.people.run(&mut [&mut l[..n], &mut r[..n]]);
            on[PEOPLE..].fill(true);
        }
        for (i, on) in on.iter().enumerate() {
            let top = if *on { out[i][..n].iter().fold(0.0f32, |m, x| m.max(x.abs())) } else { 0.0 };
            self.loud[i] = self.loud[i].max(top);
        }
        on
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_sounds_and_everything_ends() {
        use Stroke::*;
        for s in [Bass, Dead, Hoop, Snare, Shot, Side, Roll, Ting, Choke, Crash, Dome, Cowbell, Stopped, Tambourine, Clap] {
            let mut k = Kit::new(48_000.0, 3);
            k.hit(Hit { stroke: s, velocity: 0.8 }, 5);
            let mut out = [[0.0f32; RUN]; PIECES];
            let mut top = 0.0f32;
            let mut n = 0;
            while !k.is_idle() && n < 20_000 {
                let on = k.run(&mut out, RUN, Some(n));
                for (o, _) in out.iter().zip(on).filter(|x| x.1) {
                    top = o.iter().fold(top, |m, x| m.max(x.abs()));
                }
                n += 1;
            }
            assert!(top > 0.3 && top < 400.0, "{s:?}: {top} Pa");
            assert!(k.is_idle(), "{s:?} never ends");
        }
    }
}
