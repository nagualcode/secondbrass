//! The tenor. A reed that the breath pushes shut, a mouthpiece, and a cone
//! with holes in it.
//!
//! A cone with its tip cut off has all the harmonics as long as somebody
//! puts the air of the missing tip back: that is what the mouthpiece is.
//! Seen from the reed (docs/ACOUSTICS.md, §7), with `p` the pressure in the
//! mouthpiece, `g` the wave that comes back and `i` the flow through the
//! mass of air at the narrow end,
//!
//! ```text
//! b·p′ = u + 2g − p − i        i′ = a·p        a = c/x₀    b = x₀/3c
//! ```
//!
//! Up to B the cone is as long as half a wave. From C on a hole near the top
//! spoils the lowest resonance, the fingers start again from the bottom and
//! the reed takes the octave.

use super::four::F4;
use super::horn::{Bank, Buzz, C, FINE, LANES, LONGEST, Past, Pole};
use super::horns;
use super::mouth::hz;
use super::player::{Gesture, Live, Player, SAXOPHONIST, Style};
use super::quick::{exp, exp2, ln as ln_of, pow};
use super::tuning;
use std::f32::consts::TAU;

/// What leaves the holes for a wave that arrives there, Pa at a metre for
/// one of 1 kPa at the narrow end, before the length of the cone.
#[derive(Debug)]
pub struct HoleSpec {
    pub outward: &'static [Pole],
    pub direct: f64,
}

/// A mouthpiece, a reed, and the mouth around it. Found like those of the
/// horns, from recorded notes.
#[derive(Clone, Copy, Debug)]
pub struct Reed {
    /// Opening, mm, for C4; how it closes towards the treble and opens with
    /// each step in strength.
    pub open: f32,
    pub open_fall: f32,
    pub wider: f32,
    /// Pressure that shuts it, kPa.
    pub shut: f32,
    pub shut_rise: f32,
    /// Its own resonance, Hz, and how damp the lip makes it.
    pub hz: f32,
    pub q: f32,
    /// Width of the channel, mm.
    pub width: f32,
    /// pp, mf, ff against the pressure that shuts it.
    pub blow: [f32; 3],
    /// Where the holes stop sending sound back, Hz; higher for higher notes
    /// and, a little, for louder ones.
    pub cut: f32,
    pub cut_rise: f32,
    pub cut_loud: f32,
    /// What the walls and pads leave of a wave there and back.
    pub keep: f32,
}

pub const TENOR_REED: Reed = Reed { open: 1.314, open_fall: -0.2101, wider: 1.15, shut: 5.443, shut_rise: 0.4593, hz: 6553.0, q: 0.7141, width: 10.92, blow: [0.3758, 0.4547, 0.5854], cut: 1106.0, cut_rise: 0.1352, cut_loud: 0.3373, keep: 0.995 };

/// Distance of the narrow end from the tip the cone does not have, m, and
/// the radius there.
pub const TIP: f64 = 0.24;
const RADIUS: f64 = 0.006_25;
/// Each step in strength, dB; and the strength the numbers were found at.
const STEP: f32 = 6.0;
const MEASURED: f32 = 1.6;
/// The first key of the upper register.
const BREAK: f32 = 59.5;

/// Flat up to its corner: more than 1/√2 and the holes would send back more
/// than reaches them.
const HOLES_Q: f32 = 0.70;
/// How much harder it gets when the reed meets the lay.
const LAY: f32 = 6.0;
/// What walls, pads and mouth leave of a wave there and back once nobody
/// blows: the resonances of a saxophone are about 25 times as high as wide.
const LEFT: f32 = 0.88;
/// The ear corrects no further than this, cents.
const EAR: f32 = 45.0;

/// A filter of two poles.
struct Corner {
    b: [f32; 3],
    a: [f32; 2],
    s: [f32; 2],
}

impl Corner {
    const fn new() -> Self {
        Self { b: [1.0, 0.0, 0.0], a: [0.0; 2], s: [0.0; 2] }
    }

    fn low(&mut self, hz: f32, q: f32, fs: f32) {
        let (s, c) = (TAU * hz / fs).sin_cos();
        let al = s / (2.0 * q);
        let n = 1.0 / (1.0 + al);
        self.b = [0.5 * (1.0 - c) * n, (1.0 - c) * n, 0.5 * (1.0 - c) * n];
        self.a = [-2.0 * c * n, (1.0 - al) * n];
    }

    /// Nothing passes at `hz`.
    fn notch(&mut self, hz: f32, q: f32, fs: f32) {
        let (s, c) = (TAU * hz / fs).sin_cos();
        let al = s / (2.0 * q);
        let n = 1.0 / (1.0 + al);
        self.b = [n, -2.0 * c * n, n];
        self.a = [-2.0 * c * n, (1.0 - al) * n];
    }

    #[inline(always)]
    fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.s[0];
        self.s[0] = self.b[1] * x - self.a[0] * y + self.s[1];
        self.s[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

/// The numbers of the loop, once per turn of the clock.
#[derive(Clone, Copy, Default)]
struct Now {
    pressure: f32,
    /// Opening, mm; how far a kPa shuts it.
    open: f32,
    give: f32,
    w2: f32,
    ring: f32,
    area: f32,
    /// Lengths there and back in the two registers, samples.
    len: [f32; 2],
    upper: f32,
    /// What a longer cone does for the sound outside.
    shine: f32,
    growl: f32,
    air: f32,
    cut: f32,
    keep: f32,
}

pub struct Sax {
    pub player: Player,
    pub now: Gesture,
    pub reed: Reed,
    fs: f32,
    dt: f32,
    at: Now,
    past: Past,
    holes: Corner,
    out: Bank<8>,
    // The mouthpiece and the reed.
    p: f32,
    flow: f32,
    /// The flow without its corners: what the ear goes by.
    slow: f32,
    x: f32,
    v: f32,
    vent: [Corner; 2],
    upper: bool,
    hiss: f32,
    dice: u32,
    voice: f32,
    /// What the ear asks for, cents; what it last heard; and, for the
    /// workbench, a player without moods who blows this hard.
    ear: f32,
    pub heard: f32,
    pub steady: Option<f32>,
    buzz: Buzz,
    loud: f32,
    quiet: f32,
    asleep: bool,
}

impl Sax {
    /// `fs`: the band's rate; the reed runs at twice that.
    pub fn new(fs: f64, seed: u64) -> Self {
        Self::of(TENOR_REED, &horns::TENOR, fs, seed)
    }

    pub fn of(reed: Reed, holes: &HoleSpec, fs: f64, seed: u64) -> Self {
        let dt = (FINE as f64 / (2.0 * fs)) as f32;
        let all: [(&[Pole], f64); LANES] = [(holes.outward, holes.direct), (&[], 0.0), (&[], 0.0), (&[], 0.0)];
        Self {
            player: Player::new(SAXOPHONIST, dt, seed.wrapping_mul(977) + 13),
            now: Gesture::default(),
            reed,
            fs: 2.0 * fs as f32,
            dt,
            at: Now::default(),
            past: Past::new(),
            holes: Corner::new(),
            out: Bank::new(all, 1.0, 0.5 / fs),
            p: 0.0,
            flow: 0.0,
            slow: 0.0,
            x: reed.open,
            v: 0.0,
            vent: [const { Corner::new() }; 2],
            upper: false,
            hiss: 0.0,
            dice: seed as u32 | 1,
            voice: 0.0,
            ear: 0.0,
            heard: 0.0,
            steady: None,
            buzz: Buzz::default(),
            loud: 0.0,
            quiet: 0.0,
            asleep: true,
        }
    }

    pub fn silence(&mut self) {
        self.player.silence();
        self.now = Gesture::default();
        self.past.clear();
        self.out.clear();
        self.holes.s = [0.0; 2];
        self.vent.iter_mut().for_each(|v| v.s = [0.0; 2]);
        [self.p, self.flow, self.slow, self.v, self.hiss, self.ear, self.loud, self.quiet] = [0.0; 8];
        self.x = self.reed.open;
        self.at = Now::default();
        self.buzz = Buzz::default();
        self.asleep = true;
    }

    pub fn is_idle(&self) -> bool {
        self.asleep && self.player.is_idle()
    }

    pub fn loud(&self) -> f32 {
        if self.asleep { 0.0 } else { self.loud }
    }

    /// The ear's correction, for the workbench.
    pub fn ear(&self) -> (bool, f32) {
        (self.upper, self.ear)
    }

    fn shape(&mut self, g: &Gesture, s: &Style) -> Now {
        let r = &self.reed;
        let f0 = hz(g.key);
        let f = f0 * exp2(g.cents / 1200.0);
        let u = f / 261.6;
        // The octave key, with a little reluctance to change its mind.
        let edge = if self.upper { BREAK - 0.25 } else { BREAK + 0.25 };
        self.upper = if g.start { g.key > BREAK } else { g.key > edge };
        let d = self.steady.unwrap_or(g.strength).clamp(-1.0, 3.5);
        let [p0, p1, p2] = r.blow.map(ln_of);
        let ln = if d < 1.0 {
            p0 + (p1 - p0) * d
        } else if d < 2.0 {
            p1 + (p2 - p1) * (d - 1.0)
        } else {
            p2 + (p2 - p1) * 0.6 * (d - 2.0)
        };
        // Loud is a stiffer lip on a wider reed, in the proportion that leaves
        // the shape of the wave alone; what is left is for the breath.
        let size = exp((d - MEASURED) * STEP / 20.0 * std::f32::consts::LN_10);
        let open = r.open * pow(u, -r.open_fall) * pow(r.wider, d.min(2.6) - 1.0) * size.sqrt();
        let shut = r.shut * pow(u, r.shut_rise) * size;
        // Low notes would rather be the octave when blown at, high ones the
        // octave below when not.
        let blown = if self.upper { exp(ln).clamp(0.54, 0.90) } else { exp(ln).min(0.90) };
        // The workbench is where the table comes from; it does without.
        let known = if self.steady.is_some() { 1.0 } else { tuning::aim_tenor(g.key, d) };
        let aim = f * exp2(self.ear / 1200.0) * known;
        let len = |n: f32| ((n * C as f32 / aim - 2.0 * TIP as f32) / C as f32 * self.fs).max(FINE as f32 + 4.0);
        let w = TAU * r.hz / self.fs;
        let long = C as f32 / (if self.upper { 1.0 } else { 2.0 } * f);
        // Holes that send back more let out less of the bottom; that is not
        // what playing louder does.
        let higher = exp(r.cut_loud * (d - 1.0));
        Now {
            // Nobody blows a reed shut: there is always a little left.
            pressure: blown.min(0.92) * shut * g.breath,
            open,
            give: open / shut,
            w2: w * w,
            ring: 1.0 / (1.0 + w / r.q),
            area: r.width * g.tongue * AREA,
            len: [len(1.0), len(2.0)],
            upper: 0.0,
            shine: long / TIP as f32 * higher,
            growl: 0.75 * g.growl,
            air: 0.5 * s.air,
            cut: r.cut * pow(u, r.cut_rise) * higher,
            keep: r.keep,
        }
    }

    /// One turn of the clock. Returns false, and leaves `out` alone, if
    /// there is nothing to hear.
    pub fn run(&mut self, style: &Style, live: &Live, out: &mut [f32; FINE]) -> bool {
        if self.is_idle() {
            return false;
        }
        let g = self.player.tick(style, live);
        let fresh = g.sounding && !self.now.sounding;
        self.now = g;
        let mut to = if g.sounding { self.shape(&g, style) } else { Now { pressure: 0.0, area: self.at.area * 0.9, growl: 0.0, air: 0.0, keep: self.at.keep + 0.1 * (LEFT - self.at.keep), ..self.at } };
        if fresh || g.start {
            self.at.len = to.len;
            self.at.upper = f32::from(self.upper);
        }
        if fresh {
            self.at = Now { pressure: 0.0, area: 0.0, upper: self.at.upper, ..to };
            self.buzz.forget();
        }
        // One hole takes over from another in a few milliseconds.
        let want = f32::from(self.upper);
        to.upper = self.at.upper + (want - self.at.upper).clamp(-self.dt / 0.006, self.dt / 0.006);
        self.blow(&to, &g, out);
        self.at = to;
        self.listen(&g);
        if self.player.is_idle() && self.loud < 2e-4 {
            self.quiet += self.dt;
            if self.quiet > 0.25 {
                self.silence();
            }
        } else {
            self.quiet = 0.0;
            self.asleep = false;
        }
        true
    }

    fn blow(&mut self, to: &Now, g: &Gesture, out: &mut [f32; FINE]) {
        const PER: f32 = 1.0 / FINE as f32;
        let a = self.at;
        let slope = |x: f32, y: f32| (y - x) * PER;
        let step = |k: usize| slope(a.len[k], to.len[k]).clamp(-0.5, 0.5);
        let most = (LONGEST - FINE - 4) as f32;
        let tap = [0, 1].map(|k| self.past.read(a.len[k].min(most), step(k)));
        self.holes.low(a.cut, HOLES_Q, self.fs);
        let t = 1.0 / self.fs;
        let (ka, kb) = ((C / TIP) as f32 * t, t / (TIP / (3.0 * C)) as f32);
        let (keep, kd) = (1.0 - 0.5 * kb * ka, 1.0 / (1.0 + kb * (1.0 + 0.5 * ka)));
        // The vent near the top is where the lowest resonance has its
        // pressure, and takes it away; and most of the third.
        let high = (g.key - 60.0).max(0.0);
        self.vent[0].notch(0.5 * hz(g.key), 1.6, self.fs);
        self.vent[1].notch(1.5 * hz(g.key), 1.6 + 0.09 * high, self.fs);
        let ks = 1.0 - exp(-TAU * 0.5 * hz(g.key) / self.fs);
        let mut n = a;
        let mut wave = [0.0f32; FINE];
        let mut seen = [0.0f32; FINE];
        let folds = g.voice / self.fs;
        for i in 0..FINE {
            n.pressure += slope(a.pressure, to.pressure);
            n.open += slope(a.open, to.open);
            n.give += slope(a.give, to.give);
            n.area += slope(a.area, to.area);
            n.upper += slope(a.upper, to.upper);
            n.growl += slope(a.growl, to.growl);
            n.keep += slope(a.keep, to.keep);
            let mut blown = n.pressure;
            if n.growl > 0.0 {
                self.voice = (self.voice + folds).fract();
                let open = (self.voice * 1.7).min(1.0);
                blown *= 1.0 - n.growl * (1.0 - open * open * (1.0 - open) * 6.75);
            }
            self.dice = self.dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let throw = (self.dice >> 8) as f32 * (1.0 / 8_388_608.0) - 1.0;
            self.hiss += 0.35 * (throw - self.hiss);
            // What comes back from the holes, upside down.
            let far = self.vent[0].run(tap[1][i]);
            let far = self.vent[1].run(far);
            let back = -n.keep * ((1.0 - n.upper) * tap[0][i] + n.upper * far);
            // The mouthpiece, solved with the jet that fills it.
            let free = (self.p * keep + kb * (2.0 * back - self.flow)) * kd;
            let gap = n.area * self.x.max(0.0) * kb * kd;
            let push = blown - free;
            let root = 0.5 * ((gap * gap + 4.0 * push.abs()).sqrt() - gap);
            let jet = gap * root * push.signum() * (1.0 + a.air * self.hiss);
            let p = free + jet;
            self.flow += ka * 0.5 * (self.p + p);
            self.p = p;
            // The reed: a spring, bent shut by what the breath has over the
            // mouthpiece, and stopped by the lay.
            let across = blown - p;
            let stop = if self.x < 0.0 { 1.0 + LAY } else { 1.0 };
            self.v = (self.v + to.w2 * (n.open - n.give * across - self.x * stop)) * to.ring;
            self.x += self.v;
            let forth = p - back;
            wave[i] = self.holes.run(forth);
            self.slow += ks * (self.flow - self.slow);
            seen[i] = self.slow;
            // What the holes do not send back they let out.
            out[i] = (forth - wave[i]) * a.shine + self.hiss * a.air * jet.abs() * 0.02;
        }
        self.past.write(&wave);
        let four: [F4; FINE] = std::array::from_fn(|i| F4::new([out[i], 0.0, 0.0, 0.0]));
        let y = self.out.block::<false>(&four);
        self.loud = 0.0;
        for (o, y) in out.iter_mut().zip(&y) {
            *o = y.array()[0];
            self.loud = self.loud.max(o.abs());
        }
        self.buzz.listen(&seen, 1.0 - exp(-1.0 / (0.02 * self.fs)));
    }

    fn listen(&mut self, g: &Gesture) {
        if g.start {
            self.ear *= 0.5;
        }
        let f = hz(g.key) * exp2(g.cents / 1200.0);
        if !g.sounding || g.falling || g.since < 0.03 {
            self.buzz.forget();
            return;
        }
        let least = (0.030 * f).ceil().max(3.0) as u32;
        let Some(now) = self.buzz.take(least, self.fs) else { return };
        let off = 1200.0 * (now / f).log2();
        self.heard = off;
        if off.abs() < if self.steady.is_some() { 260.0 } else { 130.0 } {
            let took = least as f32 / f;
            let most = if self.steady.is_some() { 260.0 } else { EAR };
            self.ear = (self.ear - off * (took / 0.11).min(0.5)).clamp(-most, most);
        }
    }
}

/// From an opening in mm² and √kPa to a flow in kPa in the narrow end.
const AREA: f32 = {
    // Zc = ρc/πr²; 1e-6 · Zc · √(2/ρ) · √1000 / 1000.
    let zc = 1.17 * C / (std::f64::consts::PI * RADIUS * RADIUS);
    (zc * 1e-6 * 1.307_44 * 31.622_776_6 / 1000.0) as f32
};

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever is in the horn when nobody blows it dies away.
    #[test]
    fn left_alone_it_falls_silent() {
        let st = Style { loose: 0.0, ..Style::default() };
        for key in 44..78 {
            let mut s = Sax::new(48_000.0, 1);
            s.player.play(key as f32, 0.9, false, 0.0, 0.0, true);
            let mut b = [0.0f32; FINE];
            for i in 0..9000 {
                if i == 600 {
                    s.player.stop(0.0, 0.0);
                }
                s.run(&st, &Live::default(), &mut b);
            }
            assert!(s.is_idle(), "key {key} still at {} Pa", s.loud());
        }
    }

    #[test]
    fn the_reed_speaks_in_both_registers_and_stops() {
        for key in [46.0f32, 53.0, 58.0, 62.0, 68.0, 74.0] {
            let mut s = Sax::new(48_000.0, 1);
            let st = Style { loose: 0.0, scoop: 0.0, vibrato: 0.0, ..Style::default() };
            s.player.play(key, 0.8, false, 0.0, 0.0, true);
            let mut out = vec![];
            let mut b = [0.0f32; FINE];
            for _ in 0..1800 {
                s.run(&st, &Live::default(), &mut b);
                out.extend_from_slice(&b);
            }
            let tail = &out[out.len() / 2..];
            let peak = tail.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(peak > 0.05, "key {key}: {peak} Pa");
            // The period, from the best match of the sound with itself.
            let n = 6000;
            let p = 96_000.0 / hz(key);
            let like = |k: usize| tail[..n].iter().zip(&tail[k..k + n]).map(|(a, b)| a * b).sum::<f32>();
            let best = ((p * 0.45) as usize..(p * 2.4) as usize).max_by(|a, b| like(*a).total_cmp(&like(*b))).expect("a lag");
            let cents = 1200.0 * (p / best as f32).log2();
            assert!(cents.abs() < 25.0, "key {key}: {cents} cents");
            s.player.stop(0.0, 0.0);
            for _ in 0..3000 {
                s.run(&st, &Live::default(), &mut b);
            }
            assert!(s.is_idle(), "key {key} does not end");
        }
    }
}
