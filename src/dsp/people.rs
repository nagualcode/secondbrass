//! The second line: whoever walks behind the band. They clap, and one of
//! them has brought a tambourine.
//!
//! A clap is a hollow that is shut in a hurry: a puff of a millisecond or
//! two, loudest at the pitch of the hollow, which is higher the flatter the
//! hands (Peltola, Erkut, Cook and Välimäki, 2007), with the slap of skin on
//! skin over it. What makes it people is that there are several, each with
//! hands of their own and somewhere to stand, who agree about the beat to a
//! few hundredths of a second and no better.

use super::rng::Rng;
use std::f32::consts::{FRAC_PI_4, TAU};

/// As many as can come along.
pub const PEOPLE: usize = 8;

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

/// Late by this much, s: what each of them is used to, and what happens this
/// time, standard deviations. With *Loose* where it is at first, half a
/// dozen people fill the sixty milliseconds that they do on record.
const HABIT: f32 = 0.016;
const CHANCE: f32 = 0.014;
/// A clap is over after this many seconds, whatever else goes on.
const OVER: f32 = 0.030;
/// Two microphones stand some way apart: the further one hears whoever is
/// furthest out this much later, s.
const APART: f32 = 0.0026;

/// One clap at one microphone.
#[derive(Clone, Copy, Default)]
struct Burst {
    /// Samples until it gets there, and how long it goes on from then, s.
    wait: f32,
    left: f32,
    amp: f32,
    /// The slap without its treble; the bass of it all, which is taken off.
    low: [f32; 2],
    /// The hollow between the palms, the grooves between the fingers.
    hollow: Ring,
    fingers: Ring,
}

/// Somebody, and what their hands are like.
#[derive(Clone, Copy)]
struct Pair {
    /// What is left of the puff after a sample; the slap, and its treble.
    keep: f32,
    slap: f32,
    dull: f32,
    /// Usually late by this much of [`HABIT`], and louder than the others.
    habit: f32,
    strong: f32,
    /// How well either microphone hears them, and how much later, samples.
    at: [f32; 2],
    gap: [f32; 2],
    heard: [Burst; 2],
}

pub struct People {
    fs: f32,
    rng: Rng,
    dice: u32,
    /// Hands are too small for what lies below this.
    chest: f32,
    pairs: [Pair; PEOPLE],
    /// Swing left in the tambourine, and its jingles and frame.
    swing: f32,
    slow: f32,
    hiss: f32,
    thump: f32,
    jingles: [Ring; 6],
    frame: [Ring; 2],
    left: f32,
}

/// Where the tambourine is.
const SHAKER: [f32; 2] = [0.55, 0.83];

impl People {
    pub fn new(fs: f64, seed: u64) -> Self {
        let fs = fs as f32;
        let mut rng = Rng::new(seed ^ 0xC1A9);
        let pairs = std::array::from_fn(|i| {
            // No two pairs of hands alike: spread out, and then by chance.
            let u = ((i * 5 % PEOPLE) as f32 + rng.uniform() as f32) / PEOPLE as f32;
            let hz = 1450.0 * 2.35f32.powf(u);
            // One to the left, one to the right, the first two the furthest
            // out.
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let away = side * (1.0 - 0.75 * (i / 2) as f32 / (PEOPLE / 2) as f32 - 0.10 * rng.uniform() as f32);
            let t = FRAC_PI_4 * (1.0 + away);
            let b = Burst { hollow: Ring::new(hz, 2.2 / (0.22 * hz), 0.55, fs), fingers: Ring::new((1.8 + 0.5 * rng.uniform() as f32) * hz, 2.2 / (0.55 * hz), 0.42, fs), ..Burst::default() };
            Pair {
                keep: (-1.0 / (fs * (0.0007 + 0.0006 * rng.uniform() as f32))).exp(),
                slap: 0.50 + 0.35 * rng.uniform() as f32,
                dull: 1.0 - (-TAU * (2300.0 + 1900.0 * rng.uniform() as f32) / fs).exp(),
                habit: rng.gauss().clamp(-1.7, 1.7),
                strong: 10f32.powf(0.14 * rng.gauss().clamp(-1.8, 1.8)),
                at: [t.cos(), t.sin()],
                gap: [away.max(0.0), (-away).max(0.0)].map(|x| x * APART * fs),
                heard: [b; 2],
            }
        });
        let jingles = [(4350.0, 0.10, 0.8), (5620.0, 0.12, 1.0), (7150.0, 0.11, 1.0), (8490.0, 0.09, 0.9), (10_300.0, 0.07, 0.8), (12_600.0, 0.05, 0.6)].map(|(hz, s, g)| Ring::new(hz, s, g, fs));
        Self { fs, rng, dice: seed as u32 | 1, chest: 1.0 - (-TAU * 370.0 / fs).exp(), pairs, swing: 0.0, slow: (-1.0 / (0.060 * fs)).exp(), hiss: 0.0, thump: 0.0, jingles, frame: [Ring::new(265.0, 0.05, 1.0, fs), Ring::new(610.0, 0.035, 0.7, fs)], left: 0.0 }
    }

    pub fn silence(&mut self) {
        for b in self.pairs.iter_mut().flat_map(|p| &mut p.heard) {
            (b.wait, b.left, b.amp, b.low) = (0.0, 0.0, 0.0, [0.0; 2]);
            b.hollow.y = [0.0; 2];
            b.fingers.y = [0.0; 2];
        }
        for r in self.jingles.iter_mut().chain(&mut self.frame) {
            r.y = [0.0; 2];
        }
        self.swing = 0.0;
        self.hiss = 0.0;
        self.thump = 0.0;
        self.left = 0.0;
    }

    pub fn is_idle(&self) -> bool {
        self.left <= 0.0
    }

    /// `n` of them clap, `wait` samples from now or a little later: whoever
    /// is first is on time.
    pub fn clap(&mut self, v: f32, n: usize, loose: f32, wait: u32) {
        let n = n.min(PEOPLE);
        if n == 0 {
            return;
        }
        let apart = 0.35 + 1.86 * loose;
        let mut late = [0.0f32; PEOPLE];
        for (l, p) in late.iter_mut().zip(&self.pairs) {
            *l = apart * (HABIT * p.habit + CHANCE * self.rng.gauss());
        }
        let first = late[..n].iter().fold(f32::MAX, |m, x| m.min(*x));
        // The puff goes with the square of how fast the hands are.
        let g = 9.0 * v.powf(1.6);
        for (p, late) in self.pairs[..n].iter_mut().zip(late) {
            // Those who have not got to it yet clap once, not twice.
            let amp = g * p.strong * 10f32.powf(0.10 * self.rng.gauss());
            for (b, gap) in p.heard.iter_mut().zip(p.gap) {
                b.wait = wait as f32 + (late - first) * self.fs + gap;
                b.left = OVER;
                b.amp = amp;
            }
        }
        self.left = self.left.max(0.45 * apart.max(0.5));
    }

    pub fn shake(&mut self, v: f32) {
        self.left = self.left.max(0.6);
        self.swing = (self.swing * self.swing + v.powf(2.4)).sqrt();
        self.thump = v.powf(1.5);
    }

    /// Left and right.
    pub fn run(&mut self, out: &mut [&mut [f32]; 2]) {
        let n = out[0].len();
        let mut dice = self.dice;
        let mut roll = move || {
            dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (dice >> 8) as f32 * (1.0 / 8_388_608.0) - 1.0
        };
        let [l, r] = out;
        l.fill(0.0);
        r.fill(0.0);
        for p in &mut self.pairs {
            for ((b, at), out) in p.heard.iter_mut().zip(p.at).zip([&mut *l, &mut *r]) {
                if b.left <= 0.0 {
                    continue;
                }
                let from = (b.wait as usize).min(n);
                b.wait -= from as f32;
                if from == n {
                    continue;
                }
                b.left -= (n - from) as f32 / self.fs;
                for o in &mut out[from..] {
                    let x = b.amp * roll();
                    b.amp *= p.keep;
                    b.low[0] += p.dull * (x - b.low[0]);
                    let y = b.hollow.run(x) + b.fingers.run(x) + p.slap * b.low[0];
                    b.low[1] += self.chest * (y - b.low[1]);
                    *o += at * (y - b.low[1]);
                }
            }
        }
        if self.swing > 1e-4 || self.thump > 0.0 || self.frame[0].y[0].abs() > 1e-5 || self.jingles[0].y[0].abs() > 1e-5 {
            for (l, r) in l.iter_mut().zip(r.iter_mut()) {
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
                let y = 0.9 * j + 2.0 * f;
                *l += SHAKER[0] * y;
                *r += SHAKER[1] * y;
            }
        }
        self.dice = self.dice.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
        self.left -= n as f32 / self.fs;
        if self.left <= 0.0 {
            self.silence();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clap(n: usize, loose: f32) -> [Vec<f32>; 2] {
        let mut p = People::new(48_000.0, 5);
        p.clap(0.8, n, loose, 7);
        let mut o = [vec![], vec![]];
        while !p.is_idle() {
            let (mut a, mut b) = ([0.0f32; 16], [0.0f32; 16]);
            p.run(&mut [&mut a, &mut b]);
            o[0].extend(a);
            o[1].extend(b);
        }
        o
    }

    /// Somebody is on time, and the last of them is not far behind: with
    /// Loose where it is at first, sixty or seventy milliseconds.
    #[test]
    fn they_clap_together_more_or_less() {
        for (loose, apart) in [(0.0, 15.0..35.0), (0.35, 50.0..80.0), (1.0, 110.0..180.0)] {
            let [l, r] = clap(PEOPLE, loose);
            let loud: Vec<f32> = l.iter().zip(&r).map(|(l, r)| l.abs().max(r.abs())).collect();
            let top = loud.iter().fold(0.0f32, |m, x| m.max(*x));
            let first = loud.iter().position(|x| *x > 0.05 * top).unwrap();
            assert!(first < 60, "the first clap comes {first} samples late");
            let mut p = People::new(48_000.0, 5);
            let mut all: Vec<f32> = (0..201)
                .map(|_| {
                    p.clap(0.8, PEOPLE, loose, 0);
                    p.pairs.iter().map(|q| q.heard[0].wait.min(q.heard[1].wait)).fold(0.0f32, f32::max) / 48.0
                })
                .collect();
            all.sort_by(f32::total_cmp);
            assert!(apart.contains(&all[100]), "loose {loose}: {} ms from the first to the last", all[100]);
        }
    }

    /// One is one and eight are eight, on both sides.
    #[test]
    fn more_people_are_louder_and_on_both_sides() {
        let power = |x: &[f32]| x.iter().map(|x| x * x).sum::<f32>();
        let ([a, b], [c, d]) = (clap(1, 0.35), clap(PEOPLE, 0.35));
        assert!(power(&a) > 4.0 * power(&b), "the first one stands on the left");
        assert!(power(&c) + power(&d) > 3.0 * (power(&a) + power(&b)));
        let (l, r) = (power(&c), power(&d));
        assert!((l / r).ln().abs() < 1.4, "left {l}, right {r}");
    }
}
