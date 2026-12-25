//! The two drummers. One has a bass drum on a strap and, bolted to the top
//! of it, a cymbal that he plays with a screwdriver in the other hand; the
//! other a snare with a cowbell on its hoop. Whoever is walking behind them
//! claps, or has brought a tambourine.

use super::bank::RUN;
use super::design::{Kind, designs};
use super::drum::{Blow, Drum, Person, Setup};
use super::rng::Rng;
use super::strike;
use std::f32::consts::TAU;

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
                25 => Choke,
                24 => Bass,
                23 => Dead,
                22 => Shot,
                21 => Roll,
                20 => Side,
                19 => Cowbell,
                18 => Crash,
                17 => Clap,
                16 => Tambourine,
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
                56 => Cowbell,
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
/// and the people behind.
pub const PIECES: usize = 5;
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
}

impl Default for Tone {
    fn default() -> Self {
        Self { bass: 0.0, snare: 0.0, muffle: 0.35, wires: 0.45, ring: 1.0 }
    }
}

/// How a piece is set up for that.
fn setup(kind: Kind, t: &Tone) -> Setup {
    let s = Setup { air: 1.0, ..Setup::default() };
    match kind {
        // With the default pillow a stroke falls 10 dB in 130 ms and 20 in 270,
        // like the bare ones in recorded concerts.
        Kind::Bass => Setup { tune: t.bass, ring: (1.0 - t.muffle).powi(2) + 0.10, ..s },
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
/// the next. The difference is let go in a few milliseconds.
#[derive(Clone, Copy, Default)]
struct Mend {
    /// The last sample there was.
    last: f32,
    torn: bool,
    gap: [f32; 2],
}

impl Mend {
    fn run(&mut self, x: &mut [f32], [keep, give]: [f32; 2]) {
        if std::mem::take(&mut self.torn) {
            self.gap = [self.last - x[0], 0.0];
        }
        if self.gap[0].abs() + self.gap[1].abs() > 1e-6 {
            for x in x.iter_mut() {
                *x += self.gap[0] + self.gap[1];
                self.gap = [keep * self.gap[0], keep * (self.gap[1] + give * self.gap[0])];
            }
        }
        self.last = x[x.len() - 1];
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
            Tambourine => return self.people.shake(h.velocity),
            Clap => return self.people.clap(h.velocity),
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
            self.people.run(&mut out[PEOPLE][..n]);
            on[PEOPLE] = true;
        }
        for (i, on) in on.iter().enumerate() {
            let top = if *on { out[i][..n].iter().fold(0.0f32, |m, x| m.max(x.abs())) } else { 0.0 };
            self.loud[i] = self.loud[i].max(top);
        }
        on
    }
}

const HANDS: usize = 8;

/// A resonance of two poles for something small.
#[derive(Clone, Copy, Default)]
struct Ring {
    a: [f32; 2],
    g: f32,
    y: [f32; 2],
}

impl Ring {
    fn new(hz: f32, secs: f32, g: f32, fs: f32) -> Self {
        let r = (-6.9 / (secs * fs)).exp();
        let w = TAU * hz / fs;
        Self { a: [2.0 * r * w.cos(), -r * r], g: g * w.sin(), y: [0.0; 2] }
    }

    #[inline(always)]
    fn run(&mut self, x: f32) -> f32 {
        let y = self.g * x + self.a[0] * self.y[0] + self.a[1] * self.y[1];
        self.y = [y, self.y[0]];
        y
    }
}

/// One pair of hands: when, how hard, and the hollow between the palms.
#[derive(Clone, Copy)]
struct Pair {
    wait: f32,
    amp: f32,
    keep: f32,
    hollow: Ring,
    late: f32,
}

/// The second line. Collisions of small things, each a click, many at a
/// time and never when expected (after Cook's stochastic shakers).
struct People {
    fs: f32,
    rng: Rng,
    dice: u32,
    pairs: [Pair; HANDS],
    /// Swing left in the tambourine, and its jingles and frame.
    swing: f32,
    slow: f32,
    hiss: f32,
    thump: f32,
    jingles: [Ring; 6],
    frame: [Ring; 2],
    left: f32,
}

impl People {
    fn new(fs: f64, seed: u64) -> Self {
        let fs = fs as f32;
        let mut rng = Rng::new(seed ^ 0xC1A9);
        let pairs = std::array::from_fn(|i| {
            let hz = 950.0 * 3.4f32.powf(rng.uniform() as f32);
            Pair { wait: -1.0, amp: 0.0, keep: (-1.0 / (fs * (0.0016 + 0.0022 * rng.uniform() as f32))).exp(), hollow: Ring::new(hz, 0.016 + 0.014 * rng.uniform() as f32, 0.9, fs), late: if i == 0 { 0.0 } else { 0.004 + 0.022 * rng.uniform() as f32 } }
        });
        let jingles = [(4350.0, 0.10, 0.8), (5620.0, 0.12, 1.0), (7150.0, 0.11, 1.0), (8490.0, 0.09, 0.9), (10_300.0, 0.07, 0.8), (12_600.0, 0.05, 0.6)].map(|(hz, s, g)| Ring::new(hz, s, g, fs));
        Self { fs, rng, dice: seed as u32 | 1, pairs, swing: 0.0, slow: (-1.0 / (0.060 * fs)).exp(), hiss: 0.0, thump: 0.0, jingles, frame: [Ring::new(265.0, 0.05, 1.0, fs), Ring::new(610.0, 0.035, 0.7, fs)], left: 0.0 }
    }

    fn silence(&mut self) {
        for p in &mut self.pairs {
            p.wait = -1.0;
            p.amp = 0.0;
            p.hollow.y = [0.0; 2];
        }
        for r in self.jingles.iter_mut().chain(&mut self.frame) {
            r.y = [0.0; 2];
        }
        self.swing = 0.0;
        self.thump = 0.0;
        self.left = 0.0;
    }

    fn is_idle(&self) -> bool {
        self.left <= 0.0
    }

    fn clap(&mut self, v: f32) {
        self.left = 0.35;
        for p in &mut self.pairs {
            p.wait = p.late * (0.7 + 0.6 * self.rng.uniform() as f32) * self.fs;
        }
        // Those still clapping from last time clap again; so be it.
        let g = 5.0 * v.powf(1.4);
        for p in &mut self.pairs {
            p.amp = -g * (0.6 + 0.4 * self.rng.uniform() as f32);
        }
    }

    fn shake(&mut self, v: f32) {
        self.left = 0.6;
        self.swing = (self.swing * self.swing + v.powf(2.4)).sqrt();
        self.thump = v.powf(1.5);
    }

    fn run(&mut self, out: &mut [f32]) {
        let mut dice = self.dice;
        let mut roll = move || {
            dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (dice >> 8) as f32 * (1.0 / 8_388_608.0) - 1.0
        };
        for o in out.iter_mut() {
            let mut y = 0.0;
            for p in &mut self.pairs {
                if p.wait >= 0.0 {
                    p.wait -= 1.0;
                    if p.wait < 0.0 {
                        p.amp = p.amp.abs();
                    }
                }
                let x = if p.amp > 1e-5 {
                    p.amp *= p.keep;
                    p.amp * roll()
                } else {
                    0.0
                };
                y += p.hollow.run(x) + 0.35 * x;
            }
            // Jingles: the more swing, the more of them meet, the harder.
            let mut hit = 0.0;
            if self.swing > 1e-4 {
                self.swing *= self.slow;
                let r = roll();
                if r > 0.90 {
                    hit = self.swing * (r - 0.95) * 20.0;
                }
            }
            self.hiss += 0.7 * (hit - self.hiss);
            let mut j = 0.0;
            for r in &mut self.jingles {
                j += r.run(hit - self.hiss);
            }
            let knock = std::mem::take(&mut self.thump);
            let f = self.frame[0].run(knock) + self.frame[1].run(knock);
            *o = y + 0.9 * j + 2.0 * f;
        }
        self.dice = self.dice.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
        self.left -= out.len() as f32 / self.fs;
        if self.left <= 0.0 {
            self.silence();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_sounds_and_everything_ends() {
        use Stroke::*;
        for s in [Bass, Dead, Hoop, Snare, Shot, Side, Roll, Ting, Choke, Crash, Dome, Cowbell, Tambourine, Clap] {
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
