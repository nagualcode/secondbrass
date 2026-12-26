//! What touches the drums: a felt mallet, a wooden stick, the tip and the
//! shank of a screwdriver. Each is a mass that arrives with a speed and
//! pushes through a spring that hardens as it is squeezed,
//!
//! `F = K δ^β (1 + λ δ̇)`   (Hunt and Crossley, 1975)
//!
//! while the head gives way underneath. Nothing here says how long a blow
//! lasts or how bright it is: that comes out of the two of them meeting,
//! which is why a hard blow is brighter and a slack head is rounder.

use super::design::{Design, Kind};
use super::quick;
use super::simd::Lanes;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Stroke {
    /// The plain blow.
    Open = 0,
    /// Hard, catching the rim as well; a cymbal on its edge.
    Accent = 1,
    /// While the other hand is on it.
    Muted = 2,
    /// The hoop; the dome of a cymbal.
    Rim = 3,
    /// Stick pressed into the head until it buzzes.
    Buzz = 4,
}

/// A way of hitting.
#[derive(Clone, Copy, Debug)]
pub struct Touch {
    /// Effective mass, kg; K in N/m^β; β; λ in s/m.
    pub mass: f64,
    pub k: f64,
    pub beta: f64,
    pub lambda: f64,
    /// Contact patch radius and length along the radius, m.
    pub patch: f64,
    pub line: f64,
    /// Where on the head (0 centre, 1 rim) and how far it wanders.
    pub at: f64,
    pub wander: f64,
    /// Speed at full velocity, m/s.
    pub speed: f64,
    /// Force kept up after landing, N, and for how long, s.
    pub press: f64,
    pub dwell: f64,
    /// Damping by a hand on the head, 1/s, and how long it stays, s
    /// (0: until the next blow).
    pub hand: f64,
    pub stay: f64,
    /// The grain of what lands: felt, coating, a tip that is not one point.
    /// Many small contacts as the patch grows, felt only by the high modes:
    /// their share of the momentum, how long they go on, s, and where the
    /// hiss of them rolls off, Hz.
    pub grain: f64,
    pub grain_time: f64,
    pub grain_top: f64,
    /// Push on the shell: through the head's edge, and by hitting the hoop.
    pub shell: f64,
    pub hoop: f64,
}

/// Felt on a wooden core, the size of a fist.
const MALLET: Touch =
    Touch { mass: 0.170, k: 2.4e6, beta: 1.8, lambda: 0.35, patch: 0.030, line: 0.0, at: 0.14, wander: 0.06, speed: 5.6, press: 0.0, dwell: 0.0, hand: 0.0, stay: 0.0, grain: 0.0030, grain_time: 0.0045, grain_top: 2200.0, shell: 0.010, hoop: 0.0 };
const STICK: Touch =
    Touch { mass: 0.020, k: 6.0e8, beta: 1.8, lambda: 0.15, patch: 0.0045, line: 0.012, at: 0.24, wander: 0.10, speed: 9.0, press: 0.0, dwell: 0.0, hand: 0.0, stay: 0.0, grain: 0.004, grain_time: 0.0012, grain_top: 9000.0, shell: 0.02, hoop: 0.0 };
/// The end of a long screwdriver on bronze, and a stick on iron.
const TIP: Touch = Touch { mass: 0.016, k: 1.6e9, beta: 1.5, lambda: 0.06, patch: 0.0, line: 0.0, at: 0.62, wander: 0.06, speed: 3.4, press: 0.0, dwell: 0.0, hand: 0.0, stay: 0.0, grain: 0.0, grain_time: 0.001, grain_top: 9000.0, shell: 0.0, hoop: 0.0 };
const ON_IRON: Touch = Touch { mass: 0.018, k: 1.1e8, lambda: 0.12, at: 0.84, speed: 5.0, ..TIP };

/// How `stroke` is played on this.
pub fn touch(d: &Design, stroke: Stroke) -> Touch {
    match (d.kind, stroke) {
        (Kind::Bass, Stroke::Accent) => Touch { k: MALLET.k * 1.8, speed: MALLET.speed * 1.15, shell: 0.03, ..MALLET },
        // A knee or the free hand on the other side.
        (Kind::Bass, Stroke::Muted) => Touch { hand: 26.0, ..MALLET },
        (Kind::Bass, Stroke::Rim) => Touch { hoop: 0.75, speed: 7.0, mass: 0.02, at: 1.0, grain: 0.012, grain_time: 0.0016, grain_top: 8000.0, ..STICK },
        (Kind::Bass, _) => MALLET,
        (Kind::Snare, Stroke::Open) => STICK,
        (Kind::Snare, Stroke::Accent) => Touch { at: 0.36, line: 0.035, speed: 10.5, hoop: 0.4, shell: 0.06, ..STICK },
        (Kind::Snare, Stroke::Muted) => Touch { hand: 75.0, ..STICK },
        (Kind::Snare, Stroke::Rim) => Touch { hoop: 0.45, speed: 8.0, at: 1.0, grain: 0.006, grain_time: 0.0016, ..STICK },
        (Kind::Snare, Stroke::Buzz) => Touch { mass: 0.022, speed: 5.5, press: 6.5, dwell: 0.115, at: 0.30, ..STICK },
        // The shank against the edge, the tip on the dome, a hand on the
        // bronze.
        (Kind::Cymbal, Stroke::Accent) => Touch { mass: 0.050, k: 3.5e8, lambda: 0.10, at: 0.97, wander: 0.01, speed: 7.0, ..TIP },
        (Kind::Cymbal, Stroke::Rim) => Touch { at: 0.16, wander: 0.03, ..TIP },
        (Kind::Cymbal, Stroke::Muted) => Touch { hand: 42.0, ..TIP },
        (Kind::Cymbal, _) => TIP,
        (Kind::Cowbell, Stroke::Accent) => Touch { speed: ON_IRON.speed * 1.25, k: ON_IRON.k * 1.4, ..ON_IRON },
        (Kind::Cowbell, Stroke::Muted) => Touch { hand: 60.0, ..ON_IRON },
        (Kind::Cowbell, _) => ON_IRON,
    }
}

/// Time constants, s, over which the head beyond the voices gives way. A
/// membrane pushed at a point sinks as the logarithm of time while the wave
/// spreads from the edge of the mallet to the rim: three steps on that
/// staircase.
const SPREADING: [f64; 3] = [3.0e-5, 1.4e-4, 6.5e-4];

/// One hand and what it holds, while it is near the head.
#[derive(Clone)]
pub struct Hand {
    pub busy: bool,
    /// What the head yields at once, per newton.
    pub give: f32,
    /// The staircase: state, share kept per sample, share gained per newton.
    sink: [f32; 3],
    keep: [f32; 3],
    gain: [f32; 3],
    k: f32,
    beta: f32,
    lambda: f32,
    /// Position and speed towards the head, per sample.
    y: f32,
    vy: f32,
    /// dt²/m.
    ease: f32,
    /// How far it is squeezed, and by how much more than the sample before.
    squeeze: f32,
    rise: f32,
    pull: f32,
    lift: f32,
    press_for: i32,
    apart: u32,
    age: u32,
    touched: bool,
}

impl Hand {
    pub const fn away() -> Self {
        Self { busy: false, give: 0.0, sink: [0.0; 3], keep: [0.0; 3], gain: [0.0; 3], k: 0.0, beta: 2.0, lambda: 0.0, y: 0.0, vy: 0.0, ease: 0.0, squeeze: 0.0, rise: 0.0, pull: 0.0, lift: 0.0, press_for: 0, apart: 0, age: 0, touched: false }
    }

    /// Bring it down: `speed` in m/s, `hard` scales the stiffness, `give` is
    /// Σφ²·dt², `sag` the static give the voices leave out, `here` where
    /// the head is now.
    pub fn arrive(&mut self, t: &Touch, speed: f64, hard: f64, give: f64, sag: f64, here: f32, fs: f64) {
        let dt = 1.0 / fs;
        self.busy = true;
        self.ease = (dt * dt / t.mass) as f32;
        let mut now = give + dt * dt / t.mass;
        self.sink = [0.0; 3];
        for (i, tau) in SPREADING.iter().enumerate() {
            let x = dt / tau;
            self.keep[i] = (1.0 / (1.0 + x)) as f32;
            let g = sag / 3.0 * x / (1.0 + x);
            self.gain[i] = g as f32;
            now += g;
        }
        self.give = now as f32;
        self.k = (t.k * hard) as f32;
        self.beta = t.beta as f32;
        self.lambda = (t.lambda * fs) as f32;
        self.y = here;
        self.vy = (speed * dt) as f32;
        self.squeeze = 0.0;
        self.rise = 0.0;
        self.pull = (t.press * dt * dt / t.mass) as f32;
        // A soft stroke is a slow one all the way: the arm that brings the
        // mallet down gently does not snatch it back.
        self.lift = (480.0 * (speed / t.speed).clamp(0.02, 1.2) * dt * dt) as f32;
        self.press_for = (t.dwell * fs) as i32;
        self.apart = 0;
        self.age = 0;
        self.touched = false;
    }

    /// What it still carries, in newtons held for a sample (analysis).
    #[cfg(test)]
    pub fn momentum(&self) -> f32 {
        self.vy / self.ease
    }

    /// The force on the head this sample, given where the head would be
    /// without it.
    #[inline(always)]
    pub fn meet<L: Lanes>(&mut self, head: f32, patience: u32) -> f32 {
        self.age += 1;
        if self.press_for > 0 {
            self.press_for -= 1;
            self.vy += self.pull;
        } else if self.touched {
            // Done: the player takes it away.
            self.vy -= self.lift;
        }
        self.y += self.vy;
        let mut head = head;
        for (x, k) in self.sink.iter_mut().zip(&self.keep) {
            *x *= k;
            head += *x;
        }
        let gap = self.y - head;
        let mut force = 0.0;
        if gap > 0.0 {
            // δ + B·K δ^β (1 + λ (δ − δ₀)) = gap, by Newton from where it was
            // going. The number of right digits doubles with every turn, so
            // the last one need not be checked.
            let was = self.squeeze;
            let mut d = if was > 0.0 { (was + self.rise).clamp(0.1 * was, gap.max(0.1 * was)) } else { gap };
            for _ in 0..12 {
                let p = if d > 0.0 { quick::power::<L>(d, self.beta - 1.0) } else { 0.0 };
                let visc = 1.0 + self.lambda * (d - was);
                let (f, df) = if visc > 0.0 { (self.k * p * d * visc, self.k * p * (self.beta * visc + self.lambda * d)) } else { (0.0, 0.0) };
                let step = (d + self.give * f - gap) / (1.0 + self.give * df);
                d = (d - step).max(0.0);
                if step.abs() < 1e-9 + 2e-3 * d {
                    break;
                }
            }
            force = ((gap - d) / self.give).max(0.0);
            self.rise = d - was;
            self.squeeze = d;
            self.touched = true;
            self.apart = 0;
            self.vy -= self.ease * force;
            self.y -= self.ease * force;
            for (x, g) in self.sink.iter_mut().zip(&self.gain) {
                *x += g * force;
            }
        } else {
            self.squeeze = 0.0;
            self.rise = 0.0;
            self.apart += 1;
            if self.touched && self.press_for <= 0 && self.apart > patience {
                self.busy = false;
            }
        }
        if self.age > patience * 400 {
            self.busy = false;
        }
        force
    }
}

/// A short knock on the hoop.
#[derive(Clone, Copy)]
pub struct Knock {
    pub left: u32,
    pub len: u32,
    pub force: f32,
}

impl Knock {
    pub const fn none() -> Self {
        Self { left: 0, len: 1, force: 0.0 }
    }

    #[inline(always)]
    pub fn tick(&mut self) -> f32 {
        if self.left == 0 {
            return 0.0;
        }
        self.left -= 1;
        let x = (self.len - self.left) as f32 / (self.len + 1) as f32;
        self.force * (std::f32::consts::PI * x).sin()
    }
}

/// The small contacts under a mallet or a hand: a short hiss of force.
#[derive(Clone, Copy)]
pub struct Grain {
    pub left: u32,
    len: f32,
    amp: f32,
    low: f32,
    keep: f32,
    seed: u32,
}

impl Grain {
    pub const fn none() -> Self {
        Self { left: 0, len: 1.0, amp: 0.0, low: 0.0, keep: 0.0, seed: 1 }
    }

    /// `impulse` in N·s, spread over `secs`; `top` is where it rolls off, Hz.
    pub fn new(impulse: f64, secs: f64, top: f64, fs: f64, seed: u32) -> Self {
        let n = (secs * fs).max(8.0);
        // White force with the spectrum level a single blow of that impulse
        // would have; the envelope (1 − t)² lasts n/5 samples in energy.
        Self { left: n as u32, len: n as f32, amp: (impulse * fs * (15.0 / n).sqrt()) as f32, low: 0.0, keep: (-std::f64::consts::TAU * top / fs).exp() as f32, seed: seed | 1 }
    }

    #[inline(always)]
    pub fn tick(&mut self) -> f32 {
        if self.left == 0 {
            return 0.0;
        }
        let t = self.left as f32 / self.len;
        self.left -= 1;
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        let x = self.seed as f32 / 2_147_483_648.0 - 1.0;
        self.low = x + self.keep * (self.low - x);
        self.amp * t * t * self.low
    }
}
