//! What the two of them strike that is not a drum: a cymbal bolted to the top
//! of the bass drum, a cowbell on the hoop of the snare.
//!
//! They ring the way the drums do, through the same resonators and under
//! the same tools; only the list of modes comes from elsewhere. A cymbal is
//! a plate that a dome and a taper have made a little less regular than
//! Chladni's, `f = c (m + 2n)^p`; it has a mode every twenty hertz, so above
//! a few kilohertz one of them stands for its neighbours. A cowbell is five
//! sheets of steel that share two loud ideas.

use super::design::{Design, FLAT, Kind, Part, Voice};
use super::rng::Rng;
use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Solid {
    Cymbal,
    Cowbell,
}

pub const SOLIDS: [Solid; 2] = [Solid::Cymbal, Solid::Cowbell];

/// One mode: Hz, T60 in s, 1/√(modal mass), nodal diameters, wavenumber
/// along the radius, place of the pattern, and pressure for a unit of its
/// acceleration.
struct Ring {
    f: f64,
    t60: f64,
    amp: f64,
    m: usize,
    k: f64,
    axis: f64,
    level: f64,
}

/// How well a mode of the cymbal is heard, dB at these frequencies. Slow
/// waves in the metal cancel out in the air, fast ones are gone before they
/// have crossed a street; between the two is the voice that a screwdriver on
/// a cheap crash has on record.
const HEARD: [(f64, f64); 8] = [(500.0, -2.0), (1000.0, -4.0), (2000.0, -5.0), (3000.0, -1.5), (4200.0, 0.0), (6000.0, -7.0), (9000.0, -10.0), (14_000.0, -11.0)];

fn heard(f: f64) -> f64 {
    let x = f.ln();
    let i = HEARD.iter().rposition(|h| h.0.ln() <= x).unwrap_or(0).min(HEARD.len() - 2);
    let [(a, from), (b, to)] = [HEARD[i], HEARD[i + 1]];
    let t = ((x - a.ln()) / (b / a).ln()).clamp(0.0, 1.0);
    0.75 * 10f64.powf((from + t * (to - from)) / 20.0)
}

/// Voices of the cymbal.
const BRONZE: usize = 384;
/// The law of its modes, 14" across and better than a millimetre thick.
const LAW: (f64, f64) = (36.0, 1.70);

fn cymbal(rng: &mut Rng) -> Vec<Ring> {
    let mut all = Vec::new();
    for n in 0..22usize {
        for m in 0..44usize {
            // Held in the middle: nothing swings about a diameter.
            if m + 2 * n < 2 || (n == 0 && m < 2) {
                continue;
            }
            let q = (m + 2 * n) as f64;
            let f = LAW.0 * q.powf(LAW.1) * (1.0 + 0.030 * f64::from(rng.gauss()) - 0.010 * n as f64);
            if (90.0..17_000.0).contains(&f) {
                all.push((f, m, q));
            }
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Every pair up to somewhere, then fewer and fewer.
    let pairs = BRONZE / 2;
    let share = |f: f64, from: f64| (from / f).min(1.0).powf(1.5);
    let (mut lo, mut hi) = (500.0, 20_000.0);
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        if all.iter().map(|x| share(x.0, mid)).sum::<f64>() > pairs as f64 { hi = mid } else { lo = mid }
    }
    let mut v = Vec::new();
    let mut owed = 0.0;
    for (f, m, q) in all {
        let s = share(f, lo);
        owed += s;
        if owed < 0.5 || v.len() + 2 > BRONZE {
            continue;
        }
        owed -= 1.0;
        let axis = rng.uniform() * TAU;
        // Hammered: the two of each pair are a little apart.
        let split = 0.002 + 0.006 * rng.uniform();
        for side in 0..2 {
            let z = side as f64;
            v.push(Ring { f: f * (1.0 + split * (z - 0.5)), t60: 4.3 / (1.0 + (f / 6500.0).powf(1.6)), amp: 2.4 / s.sqrt(), m, k: 1.45 * q, axis: if m == 0 { rng.uniform() } else { axis + z * PI / (2.0 * m as f64) }, level: heard(f) });
        }
    }
    v
}

fn cowbell(rng: &mut Rng) -> Vec<Ring> {
    // Large, low and thin: a third apart, and iron all the way up.
    [
        (369.0, 0.62, 1.0),
        (478.0, 0.56, 0.82),
        (797.0, 0.42, 0.36),
        (1274.0, 0.34, 0.26),
        (2180.0, 0.26, 0.03),
        (2825.0, 0.24, 0.075),
        (3788.0, 0.21, 0.19),
        (4520.0, 0.19, 0.36),
        (5815.0, 0.16, 0.34),
        (6440.0, 0.15, 0.80),
        (7200.0, 0.13, 0.75),
        (8050.0, 0.12, 0.80),
        (9700.0, 0.10, 0.80),
        (11_400.0, 0.08, 0.90),
        (13_300.0, 0.07, 1.10),
        (15_600.0, 0.05, 1.10),
    ]
    .into_iter()
    .enumerate()
    .map(|(n, (f, t60, level))| Ring { f: f * (1.0 + 0.006 * f64::from(rng.gauss())), t60, amp: 3.0, m: n + 1, k: 0.0, axis: 0.30 * rng.uniform(), level })
    .collect()
}

pub fn design(s: Solid) -> Design {
    let mut rng = Rng::new(0x50_11D + s as u64 * 7919);
    let (kind, modes, heard) = match s {
        Solid::Cymbal => (Kind::Cymbal, cymbal(&mut rng), 0.0011),
        Solid::Cowbell => (Kind::Cowbell, cowbell(&mut rng), 0.0016),
    };
    let mut voices: Vec<Voice> = modes
        .into_iter()
        .map(|r| {
            let sign = if rng.uniform() < 0.5 { -1.0 } else { 1.0 };
            let far = heard * r.level * sign;
            Voice {
                part: Part::Solid,
                f: r.f,
                alpha: 6.91 / r.t60,
                alpha_out: 0.0,
                alpha_air: 0.0,
                m: r.m,
                k: r.k,
                tension: 1.0,
                struck: 1.0,
                upper: &FLAT,
                lower: &FLAT,
                amp: r.amp,
                axis: r.axis,
                phase: 0.0,
                near: far,
                far,
                late: TAU * rng.uniform(),
                grain: 0.0,
            }
        })
        .collect();
    voices.sort_by(|x, y| x.alpha.total_cmp(&y.alpha));
    Design::of_solid(kind, s, voices)
}

/// Shape of mode `v` where the tool lands: `r` along the body, `th` round it.
pub fn shape(s: Solid, v: &Voice, r: f64, th: f64) -> f64 {
    let m = v.m as f64;
    v.amp
        * match s {
            // The dome hardly moves; patterns with many diameters live at the
            // edge.
            Solid::Cymbal => {
                let x = v.k * r;
                let inside = if x > m { 1.0 } else { ((x + 0.5) / (m + 0.5)).powi(3) };
                let edge = 1.0 + 0.9 * (6.0 * (r - 1.0)).exp();
                let turn = if v.m == 0 { std::f64::consts::FRAC_1_SQRT_2 } else { (m * (th - v.axis)).cos() };
                inside * edge * (2.2 / x.max(m).max(1.0)).sqrt() * (x - m * PI / 2.0 - PI / 4.0).cos() * turn * (2.5 * r).min(1.0)
            }
            // The mouth moves most.
            Solid::Cowbell => (m * 0.55 * th + v.axis).cos() * (0.5 * PI * r).sin(),
        }
}
