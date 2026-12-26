//! No two notes of a saxophone are made alike: other holes are open, some of
//! them forked, and the first harmonics of one note have little to do with
//! those of its neighbour. The cone in `sax.rs` has the same hole at every
//! length; what the real ones do on top of that is a table, read from
//! recorded notes, and narrow bands that ride on the harmonics.

use super::horn::FINE;
use super::mouth::hz;
use super::quick::exp2;
use std::f32::consts::TAU;

pub const HARMONICS: usize = 16;
pub const NOTES: usize = 31;

include!("fingers_table.rs");

/// The table, and the key of its first row.
#[derive(Clone, Copy, Debug)]
pub struct Fingers {
    pub first: f32,
    pub rows: &'static [[f32; HARMONICS]; NOTES],
    /// dB for all of it, so that a note is as loud as it was without its
    /// fingering: nobody wants one key to jump out.
    pub level: &'static [f32; NOTES],
}

impl Fingers {
    /// dB for each harmonic of a note anywhere between two keys.
    fn at(&self, key: f32) -> ([f32; HARMONICS], f32) {
        let x = (key - self.first).clamp(0.0, (NOTES - 1) as f32 - 0.001);
        let (i, u) = (x as usize, x.fract());
        let mix = |a: f32, b: f32| a + u * (b - a);
        (std::array::from_fn(|h| mix(self.rows[i][h], self.rows[i + 1][h])), mix(self.level[i], self.level[i + 1]))
    }
}

/// The tenor's.
pub const TENOR: Fingers = Fingers { first: 45.0, rows: &TENOR_ROWS, level: &TENOR_LEVEL };

/// Width of a band against the distance of two harmonics.
const WIDE: f32 = 0.55;

/// The bands. Each lets its own harmonic through, and what is added to the
/// sound is as much of that as the table says.
#[derive(Clone, Copy, Default)]
pub struct Bands {
    b: [f32; HARMONICS],
    a1: [f32; HARMONICS],
    a2: [f32; HARMONICS],
    s1: [f32; HARMONICS],
    s2: [f32; HARMONICS],
    gain: [f32; HARMONICS],
    all: f32,
    was: f32,
}

impl Bands {
    pub fn clear(&mut self) {
        self.s1 = [0.0; HARMONICS];
        self.s2 = [0.0; HARMONICS];
    }

    /// For the next turn of the clock. `fresh`: a new note begins, and there
    /// is nothing left of the last one.
    pub fn follow(&mut self, table: &Fingers, key: f32, fs: f32, fresh: bool) {
        let w = TAU * hz(key) / fs;
        let (s1, c1) = w.sin_cos();
        let (mut s, mut c) = (s1, c1);
        let (db, all) = table.at(key);
        let all = exp2(all / 6.0206);
        self.was = if fresh { all } else { self.all };
        self.all = self.was + 0.08 * (all - self.was);
        for h in 0..HARMONICS {
            // Half the width of a band, as an angle.
            let al = if s > 0.02 { (0.5 * WIDE * w).min(0.9) } else { 1.0 };
            let n = 1.0 / (1.0 + al);
            self.b[h] = al * n;
            self.a1[h] = -2.0 * c * n;
            self.a2[h] = (1.0 - al) * n;
            let to = if (h + 1) as f32 * w < 0.9 * std::f32::consts::PI { exp2(db[h] / 6.0206) - 1.0 } else { 0.0 };
            self.gain[h] = if fresh { to } else { self.gain[h] + 0.08 * (to - self.gain[h]) };
            (s, c) = (s * c1 + c * s1, c * c1 - s * s1);
        }
        if fresh {
            self.clear();
        }
    }

    pub fn run(&mut self, x: &mut [f32; FINE]) {
        let me = *self;
        let (mut s1, mut s2) = (me.s1, me.s2);
        let (mut all, step) = (me.was, (me.all - me.was) / FINE as f32);
        for x in x.iter_mut() {
            all += step;
            let mut add = 0.0;
            for h in 0..HARMONICS {
                let y = me.b[h] * *x + s1[h];
                s1[h] = s2[h] - me.a1[h] * y;
                s2[h] = -me.b[h] * *x - me.a2[h] * y;
                add += me.gain[h] * y;
            }
            *x = (*x + add) * all;
        }
        (self.s1, self.s2) = (s1, s2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the table says of a harmonic happens to it, and to the others next
    /// to nothing.
    #[test]
    fn a_harmonic_does_what_its_number_says() {
        static ROWS: [[f32; HARMONICS]; NOTES] = {
            let mut r = [[0.0; HARMONICS]; NOTES];
            let mut i = 0;
            while i < NOTES {
                (r[i][2], r[i][7]) = (6.0, -10.0);
                i += 1;
            }
            r
        };
        let f = Fingers { first: 45.0, rows: &ROWS, level: &[-2.0; NOTES] };
        let fs = 96_000.0;
        for key in [46.0f32, 58.5, 70.0] {
            for h in 0..12 {
                let mut b = Bands::default();
                b.follow(&f, key, fs, true);
                let w = TAU * hz(key) * (h + 1) as f32 / fs;
                let mut top = 0.0f32;
                for t in 0..400 {
                    let mut x: [f32; FINE] = std::array::from_fn(|k| (w * (t * FINE + k) as f32).sin());
                    b.run(&mut x);
                    if t > 300 {
                        top = x.iter().fold(top, |m, x| m.max(x.abs()));
                    }
                }
                let off = 20.0 * top.log10() + 2.0 - ROWS[0][h];
                assert!(off.abs() < 1.6, "key {key}, harmonic {}: {off:+.1} dB off", h + 1);
            }
        }
    }
}
