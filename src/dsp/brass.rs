//! Horns and the people who blow them: up to four to a [`Section`], each a
//! [`Player`] whose gestures are turned into breath, lips and tube.

use super::horn::{Attack, Breath, Buzz, FINE, LANES, Pack};
use super::mouth::{Horn, Mouth, hz};
use super::player::{Gesture, Live, Manner, Player, SOUSAPHONIST, Style, TROMBONIST, TRUMPETER};

/// The part of playing that needs an ear: which resonance one is on, how
/// far out the slide is, whether that was the note.
struct Lip {
    mouth: &'static Mouth,
    n: u8,
    /// Correction the ear has asked for, cents, and the squeeze that gets a
    /// player back who has landed on the wrong resonance.
    ear: f32,
    grip: f32,
    lost: f32,
    at: f32,
    tube: f32,
}

/// The ear corrects no further than this, cents.
const EAR: f32 = 60.0;

impl Lip {
    fn new(h: Horn) -> Self {
        Self { mouth: Mouth::of(h), n: 4, ear: 0.0, grip: 1.0, lost: 0.0, at: 0.0, tube: 0.0 }
    }

    /// What the gesture asks of this horn; and, when the tongue lets go, how
    /// the note begins.
    fn shape(&mut self, g: &Gesture, s: &Style, dt: f32) -> (Breath, Option<Attack>) {
        let m = self.mouth;
        let d = g.strength;
        let f0 = hz(g.key);
        if g.start {
            self.n = m.resonance(g.key);
            self.ear *= 0.5;
            self.grip = 1.0;
            self.lost = 0.0;
        }
        let now = m.follow(self.n, f0, d);
        if now != self.n {
            self.n = now;
        }
        let f = f0 * 2f32.powf(g.cents / 1200.0);
        // A fall lets the lips go and the tube only half follow: down the
        // stairs, not down the banister.
        let mut b = m.breath(f, d);
        let start = g.start.then(|| m.attack(f, &b, 0.18 + 0.70 * s.attack));
        b.pressure *= g.breath;
        b.width *= g.tongue;
        let up = f32::from(self.n + 1) / f32::from(self.n);
        b.lips *= self.grip * (1.0 + g.shake * (up * 1.03 - 1.0));
        let want = m.tube(self.n, f * 2f32.powf(self.ear / 1200.0), d);
        // An arm moves at a few metres a second, a valve at once.
        let most = if m.horn == Horn::Trombone { 9.0 } else { 40.0 } * dt;
        // Between two notes the tongue hides it, and there is time.
        self.tube = if g.start { want } else { self.tube + (want - self.tube).clamp(-most, most) };
        self.at = f;
        b.extra = self.tube;
        b.leak = g.leak;
        b.growl = 0.85 * g.growl;
        b.voice = g.voice;
        b.air = 0.35 * s.air;
        b.edge *= s.edge;
        (b, start)
    }

    /// Compare what the lips do with what was meant.
    fn listen(&mut self, buzz: &mut Buzz, g: &Gesture, fs: f32) {
        if !g.sounding || g.falling || g.shake > 0.02 || g.since < 0.03 {
            buzz.forget();
            return;
        }
        let least = (0.030 * self.at).ceil().max(3.0) as u32;
        let Some(f) = buzz.take(least, fs) else { return };
        let off = 1200.0 * (f / self.at).log2();
        let took = least as f32 / self.at;
        if off.abs() < 130.0 {
            self.lost = 0.0;
            self.ear = (self.ear - off * (took / 0.11).min(0.5)).clamp(-EAR, EAR);
            self.grip += (1.0 - self.grip) * (took / 0.8).min(1.0);
        } else if g.since > 0.06 {
            // On the wrong step of the ladder: squeeze or let go.
            self.lost += took;
            if self.lost > 0.05 {
                self.grip = (self.grip * if off > 0.0 { 0.965 } else { 1.035 }).clamp(0.80, 1.25);
            }
        }
    }
}

pub struct Section {
    pack: Pack,
    pub horns: [Horn; LANES],
    pub players: [Player; LANES],
    lips: [Lip; LANES],
    breath: [Breath; LANES],
    pub now: [Gesture; LANES],
    dt: f32,
    quiet: u32,
    asleep: bool,
}

fn manner(h: Horn) -> Manner {
    match h {
        Horn::Trumpet => TRUMPETER,
        Horn::Trombone => TROMBONIST,
        Horn::Sousaphone => SOUSAPHONIST,
    }
}

impl Section {
    /// `fs`: the band's rate; the horns run at twice that.
    pub fn new(horns: [Horn; LANES], fs: f64, seed: u64) -> Self {
        let dt = (FINE as f64 / (2.0 * fs)) as f32;
        Self {
            pack: Pack::new(horns.map(|h| Mouth::of(h).spec), 2.0 * fs, seed as u32 ^ 0x2B2B),
            horns,
            players: std::array::from_fn(|l| Player::new(manner(horns[l]), dt, seed.wrapping_add(l as u64 * 7919))),
            lips: horns.map(Lip::new),
            breath: [Breath::default(); LANES],
            now: [Gesture::default(); LANES],
            dt,
            quiet: 0,
            asleep: true,
        }
    }

    pub fn silence(&mut self) {
        self.pack.clear();
        for p in &mut self.players {
            p.silence();
        }
        for l in &mut self.lips {
            l.ear = 0.0;
            l.at = 0.0;
        }
        self.breath = [Breath::default(); LANES];
        self.now = [Gesture::default(); LANES];
        self.asleep = true;
    }

    pub fn is_idle(&self) -> bool {
        self.asleep && self.players.iter().all(Player::is_idle)
    }

    /// Loudest thing out of each bell just now, Pa at a metre.
    pub fn loud(&self) -> [f32; LANES] {
        if self.asleep { [0.0; LANES] } else { self.pack.loud }
    }

    /// One turn of the clock. Returns false, and leaves `out` alone, if
    /// nobody makes a sound.
    pub fn run(&mut self, style: &Style, live: &[Live; LANES], out: &mut [[f32; FINE]; LANES]) -> bool {
        if self.is_idle() {
            return false;
        }
        for l in 0..LANES {
            let g = self.players[l].tick(style, &live[l]);
            let fresh = !self.now[l].sounding;
            self.now[l] = g;
            if g.sounding {
                let (b, attack) = self.lips[l].shape(&g, style, self.dt);
                self.breath[l] = b;
                if fresh || g.start {
                    self.pack.place(l, b.extra);
                }
                if let Some(a) = attack {
                    self.pack.start(l, &a);
                }
            } else {
                // Lips at rest, tube as it was, the horn rings out.
                self.breath[l] = Breath { pressure: 0.0, growl: 0.0, air: 0.0, width: self.breath[l].width * 0.9, ..self.breath[l] };
            }
        }
        self.pack.run(&self.breath, out);
        let rate = self.pack.rate() as f32;
        for (l, lip) in self.lips.iter_mut().enumerate() {
            lip.listen(&mut self.pack.buzz[l], &self.now[l], rate);
        }
        if self.players.iter().all(Player::is_idle) && (0..LANES).all(|l| self.pack.still(l)) {
            self.quiet += 1;
            if self.quiet as f32 * self.dt > 0.25 {
                self.silence();
            }
        } else {
            self.quiet = 0;
            self.asleep = false;
        }
        true
    }

    /// The ear's correction, for the workbench.
    pub fn ear(&self, lane: usize) -> (u8, f32, f32) {
        (self.lips[lane].n, self.lips[lane].ear, self.lips[lane].grip)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever is in a horn when nobody blows it dies away.
    #[test]
    fn left_alone_it_falls_silent() {
        let st = Style { loose: 0.0, ..Style::default() };
        for (h, keys) in [(Horn::Trumpet, 52..88), (Horn::Trombone, 35..77), (Horn::Sousaphone, 25..62)] {
            for key in keys.step_by(3) {
                let mut s = Section::new([h, Horn::Trumpet, Horn::Trumpet, Horn::Trumpet], 48_000.0, 1);
                s.players[0].play(key as f32, 0.9, false, 0.0, 0.0, true);
                let mut b = [[0.0f32; FINE]; LANES];
                let mut top = 0.0f32;
                for i in 0..9000 {
                    if i == 600 {
                        s.players[0].stop(0.0, 0.0);
                    }
                    if s.run(&st, &[Live::default(); LANES], &mut b) && (300..600).contains(&i) {
                        top = b[0].iter().fold(top, |m, x| m.max(x.abs()));
                    }
                }
                assert!(top > 0.1 && top < 90.0, "{h:?} {key}: {top} Pa");
                assert!(s.is_idle(), "{h:?} {key} still at {} Pa", s.loud()[0]);
            }
        }
    }
}
