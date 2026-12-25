//! Horns and the people who blow them: up to four to a [`Section`], each a
//! [`Player`] whose gestures are turned into breath, lips and tube.

use super::horn::{Attack, Breath, Buzz, FINE, LANES, Pack};
use super::mouth::{Horn, Mouth, hz};
use super::player::{Gesture, Live, Manner, Player, SOUSAPHONIST, Style, TROMBONIST, TRUMPETER};
use super::quick::{exp, exp2};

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
    /// Between two steps of the ladder the breath gives way for a moment.
    pause: f32,
    /// What is left of the last note's end before that, s.
    hush: f32,
    over: bool,
}

/// The ear corrects no further than this, cents.
const EAR: f32 = 60.0;
/// Time it takes to shut a horn between two steps of the ladder, s.
const HUSH: f32 = 0.003;
const SHARE: f32 = 0.6;

impl Lip {
    fn new(h: Horn) -> Self {
        Self { mouth: Mouth::of(h), n: 4, ear: 0.0, grip: 1.0, lost: 0.0, at: 0.0, tube: 0.0, pause: 0.0, hush: 0.0, over: false }
    }

    /// The resonance for the end of a slur. Valves have one for every key.
    /// An arm stays on the one it has, if the note is near and there is
    /// slide for it: that is a smear.
    fn step(&self, g: &Gesture, s: &Style) -> u8 {
        let m = self.mouth;
        let near = g.leap <= 2.5 + 6.0 * s.slide && g.to < 69.0;
        if m.horn == Horn::Trombone && near && (0.0..1.25).contains(&m.tube(self.n, hz(g.to), 1.0)) { self.n } else { m.resonance(g.to) }
    }

    /// What the gesture asks of this horn; and, when the tongue lets go, how
    /// the note begins.
    fn shape(&mut self, g: &Gesture, s: &Style, dt: f32) -> (Breath, Option<Attack>) {
        let m = self.mouth;
        let d = g.strength;
        self.over &= g.way < 1.0 && !g.start;
        // Half way through a slur the lips take the next step of the ladder,
        // if that is where the new note is.
        // It takes a moment, for which the horn is shut.
        let mut step = false;
        if g.start {
            self.hush = 0.0;
        } else if self.hush > 0.0 {
            self.hush -= dt;
            step = self.hush <= 0.0;
        } else if g.way < 1.0 && g.way >= 0.5 && self.step(g, s) != self.n {
            self.hush = HUSH;
        }
        if g.start || step {
            self.n = if step { self.step(g, s) } else { m.resonance(g.key) };
            self.ear *= 0.5;
            self.grip = 1.0;
            self.lost = 0.0;
            self.over = step;
        }
        // There is nothing between two steps: past it, this is the new note.
        let f0 = hz(if self.over { g.to } else { g.key });
        if g.way >= 1.0 && self.hush <= 0.0 {
            self.n = m.follow(self.n, f0, d);
        }
        let f = f0 * exp2(g.cents / 1200.0);
        // A fall lets the lips go and the tube only half follow: down the
        // stairs, not down the banister.
        let mut b = m.breath(f, d);
        let start = (g.start || step).then(|| m.attack(f, &b, if step { SHARE } else { 0.18 + 0.70 * s.attack }));
        self.pause = if step { 1.0 } else { self.pause * exp(-dt / 0.006) };
        b.pressure *= g.breath * (1.0 - self.pause);
        b.width *= g.tongue * (1.0 - self.pause);
        b.open = if self.hush > 0.0 { self.hush / HUSH } else { (4.0 * g.tongue).min(1.0) * (1.0 - self.pause) };
        let up = f32::from(self.n + 1) / f32::from(self.n);
        b.lips *= self.grip * (1.0 + g.shake * (up * 1.03 - 1.0));
        let want = m.tube(self.n, f * exp2(self.ear / 1200.0), d);
        // An arm moves at a few metres a second, a valve at once.
        let most = if m.horn == Horn::Trombone { 9.0 } else { 40.0 } * dt;
        // Between two notes the tongue hides it, and there is time.
        self.tube = if g.start || step { want } else { self.tube + (want - self.tube).clamp(-most, most) };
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
                if fresh || attack.is_some() {
                    self.pack.place(l, b.extra);
                }
                if let Some(a) = attack {
                    self.pack.start(l, &a, !g.start);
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

    /// Which resonance a note lands on is decided in its first moments, and
    /// the wrong one is a semitone or two away. The ear says where it is: as
    /// long as it has not run out of what it can correct, that was the note.
    #[test]
    fn notes_and_slurs_land_where_they_should() {
        let st = Style { loose: 0.0, scoop: 0.0, vibrato: 0.0, ..Style::default() };
        for (h, keys) in [(Horn::Trumpet, 54..87), (Horn::Trombone, 38..76), (Horn::Sousaphone, 31..59)] {
            for from in keys.clone().step_by(4) {
                for by in [-7, -3, -2, -1, 1, 2, 5, 12] {
                    let to = from + by;
                    if !keys.contains(&to) {
                        continue;
                    }
                    let mut s = Section::new([h, Horn::Trumpet, Horn::Trumpet, Horn::Trumpet], 48_000.0, 3 + from as u64);
                    let mut b = [[0.0f32; FINE]; LANES];
                    s.players[0].play(from as f32, 0.6, false, 0.0, 0.0, true);
                    for i in 0..3600 {
                        if i == 1500 {
                            assert!(s.lips[0].ear.abs() < 45.0, "{h:?} {from}: {:+.0} cents of help", s.lips[0].ear);
                            s.players[0].play(to as f32, 0.6, true, 0.0, 0.0, true);
                        }
                        s.run(&st, &[Live::default(); LANES], &mut b);
                    }
                    assert!(s.lips[0].ear.abs() < 45.0, "{h:?} {from} to {to}: {:+.0} cents of help", s.lips[0].ear);
                }
            }
        }
    }

    /// Lips that change step in the middle of a breath do not click.
    #[test]
    fn a_slur_does_not_click() {
        let st = Style { loose: 0.0, scoop: 0.0, vibrato: 0.0, air: 0.0, ..Style::default() };
        for (h, from, to) in [(Horn::Trumpet, 74.0, 70.0), (Horn::Trumpet, 65.0, 67.0), (Horn::Trombone, 53.0, 58.0)] {
            let mut s = Section::new([h, Horn::Trumpet, Horn::Trumpet, Horn::Trumpet], 48_000.0, 3);
            let mut b = [[0.0f32; FINE]; LANES];
            s.players[0].play(from, 0.45, false, 0.0, 0.0, true);
            // What is left after taking differences twice is mostly treble.
            let (mut d, mut before, mut during) = ([0.0f32; 2], 0.0f32, 0.0f32);
            for i in 0..3000 {
                if i == 1800 {
                    s.players[0].play(to, 0.45, true, 0.0, 0.0, true);
                }
                s.run(&st, &[Live::default(); LANES], &mut b);
                for x in b[0] {
                    let mut x = x;
                    for d in &mut d {
                        (x, *d) = (x - *d, x);
                    }
                    if (1200..1800).contains(&i) {
                        before = before.max(x.abs());
                    } else if (1800..2400).contains(&i) {
                        during = during.max(x.abs());
                    }
                }
            }
            assert!(during < 2.5 * before, "{h:?} {from} to {to}: {before} -> {during}");
        }
    }
}
