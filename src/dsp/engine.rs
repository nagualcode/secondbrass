//! The whole band: who stands where, what the place adds, the last fader.
//!
//! Everything goes round once every [`TURN`] samples of the band's own rate
//! (44.1 or 48 kHz): the players make up their minds, the horns run at
//! twice that rate, the drums at that rate, four lines are mixed (left and
//! right as the microphones hear them, left and right as the place does)
//! and halved. What the host asks for is taken from the last turn, so its
//! block sizes make no difference to the sound.

use super::band::{Band, ROLES, Role, Rules, SEATS, SOUSA, TENOR, TRUMPETS};
use super::bank::RUN;
use super::four::F4;
use super::glue::Glue;
use super::horn::{FINE, LANES};
use super::kit::{Kit, PIECES, Stroke, Tone};
use super::player::{Mood, Style};
use super::space::{Place, Space};
use super::upsample::Upsampler;

/// Samples of the band in one turn.
pub const TURN: usize = FINE / 2;
/// Full scale, Pa at one metre from everybody.
const FULL: f32 = 36.0;
/// Sections as the mixer has them.
pub const SECTIONS: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Part {
    Trumpets = 0,
    Trombones = 1,
    Tenor = 2,
    Sousaphone = 3,
    Snare = 4,
    Bass = 5,
    Cymbal = 6,
    Claps = 7,
}

pub const PARTS: [Part; SECTIONS] = [Part::Trumpets, Part::Trombones, Part::Tenor, Part::Sousaphone, Part::Snare, Part::Bass, Part::Cymbal, Part::Claps];

/// The section of a seat.
pub const fn part_of(seat: usize) -> Part {
    if seat < TRUMPETS {
        Part::Trumpets
    } else if seat < TENOR {
        Part::Trombones
    } else if seat == TENOR {
        Part::Tenor
    } else {
        Part::Sousaphone
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    pub rules: Rules,
    pub style: Style,
    pub tone: Tone,
    /// Gain and place (−1 left … 1 right) of each section.
    pub level: [f32; SECTIONS],
    pub pan: [f32; SECTIONS],
    /// Bells towards us (0) or up the street (1).
    pub aim: f32,
    /// From arm's length (0) to the end of the block (1).
    pub far: f32,
    pub place: Place,
    pub room: f32,
    pub glue: f32,
    pub gain: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self { rules: Rules::default(), style: Style::default(), tone: Tone::default(), level: [1.0; SECTIONS], pan: [0.45, -0.45, 0.15, -0.12, 0.25, 0.0, -0.05, 0.0], aim: 0.25, far: 0.3, place: Place::Street, room: 0.5, glue: 0.3, gain: 1.0 }
    }
}

/// How the band's sections stand against each other when every fader is in
/// the middle: a stroke against a note, a note against another, as they are
/// on a record (docs/ACOUSTICS.md, §10).
const BALANCE: [f32; SECTIONS] = [0.44, 0.33, 0.95, 1.51, 1.11, 2.25, 0.475, 1.05];

/// Nothing on the panel jumps: this much of the way in every turn.
const WALK: f32 = 0.02;

/// Above this a bell sends its sound forwards only, Hz.
const BEAM: [f32; SEATS] = [1300.0, 1300.0, 1300.0, 850.0, 850.0, 850.0, 850.0, 1700.0, 380.0];

/// Taps of the filter that halves the rate, and its middle.
const TAPS: usize = 47;
const MID: usize = TAPS / 2;

/// Four lines at twice the rate in, four at the band's out.
struct Half {
    h: [f32; MID.div_ceil(2)],
    past: [F4; TAPS - 1 + FINE],
}

impl Half {
    fn new() -> Self {
        let mut h = [0.0; MID.div_ceil(2)];
        let mut sum = 0.0;
        for (j, h) in h.iter_mut().enumerate() {
            // Distance from the middle: odd, or the tap would be zero.
            let t = (MID - 2 * j) as f64;
            let x = std::f64::consts::PI * t / (MID + 1) as f64;
            let window = 0.358_75 + 0.488_29 * x.cos() + 0.141_28 * (2.0 * x).cos() + 0.011_68 * (3.0 * x).cos();
            let sinc = (std::f64::consts::FRAC_PI_2 * t).sin() / (std::f64::consts::PI * t);
            *h = (sinc * window) as f32;
            sum += 2.0 * sinc * window;
        }
        // Unity at the bottom, whatever the window took.
        h.iter_mut().for_each(|h| *h *= (0.5 / sum) as f32);
        Self { h, past: [F4::default(); TAPS - 1 + FINE] }
    }

    fn block(&mut self, x: &[F4; FINE]) -> [F4; TURN] {
        self.past[TAPS - 1..].copy_from_slice(x);
        let half = F4::splat(0.5);
        let y = std::array::from_fn(|m| {
            let p = &self.past[2 * m + 1..2 * m + 1 + TAPS];
            let mut y = p[MID] * half;
            for (j, h) in self.h.iter().enumerate() {
                y += F4::splat(*h) * (p[2 * j] + p[TAPS - 1 - 2 * j]);
            }
            y
        });
        self.past.copy_within(FINE.., 0);
        y
    }

    fn clear(&mut self) {
        self.past = [F4::default(); TAPS - 1 + FINE];
    }
}

/// Something with a place in the picture: its share of the four lines.
#[derive(Clone, Copy, Default)]
struct Stand {
    now: F4,
    to: F4,
    low: f32,
}

/// What the picture is drawn from.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Shown {
    /// Loudest of each horn, Pa at a metre, and its key (0: silent).
    pub horns: [f32; SEATS],
    pub notes: [f32; SEATS],
    pub drums: [f32; PIECES],
}

pub struct Engine {
    host: f64,
    /// The band's rate.
    fs: f32,
    over: usize,
    up: Upsampler,
    pub band: Band,
    kit: Kit,
    set: Settings,
    fresh: bool,
    stands: [Stand; SEATS + PIECES],
    beam: [f32; SEATS],
    half: Half,
    space: Space,
    glue: Glue,
    room: f32,
    /// Before the machines at the end, and after them.
    gain: [f32; 2],
    /// Where the bells point, and how much the compressor does, on their way
    /// to what is set.
    away: f32,
    lean: f32,
    mood: Mood,
    // The last turn, and how much of it the host has had.
    out: [[f32; TURN]; 2],
    used: usize,
    tick: u32,
    tail: usize,
    /// Samples of silence that have gone to the upsampler.
    still: usize,
    shown: Shown,
}

impl Engine {
    pub fn new(host: f64) -> Self {
        let over = Upsampler::factor(host);
        let fs = host / over as f64;
        let mut s = Self {
            host,
            fs: fs as f32,
            over,
            up: Upsampler::new(over),
            band: Band::new(fs),
            kit: Kit::new(fs, 1965),
            set: Settings::default(),
            fresh: true,
            stands: [Stand::default(); SEATS + PIECES],
            beam: BEAM.map(|hz| 1.0 - (-std::f32::consts::TAU * hz / (2.0 * fs as f32)).exp()),
            half: Half::new(),
            space: Space::new(fs),
            glue: Glue::new(fs),
            room: 0.0,
            gain: [1.0; 2],
            away: 0.0,
            lean: 0.0,
            mood: Mood::default(),
            out: [[0.0; TURN]; 2],
            used: TURN,
            tick: 0,
            tail: 0,
            still: 0,
            shown: Shown::default(),
        };
        s.set(&Settings::default());
        s
    }

    pub fn host_rate(&self) -> f64 {
        self.host
    }

    /// Host samples between a key and its drum: the rest of a turn, and the
    /// filters.
    pub fn latency(&self) -> u32 {
        (TURN * self.over) as u32 + self.up.latency()
    }

    pub fn settings(&self) -> &Settings {
        &self.set
    }

    /// New settings: whoever is sent home stops, whoever is moved walks.
    pub fn set(&mut self, s: &Settings) {
        if !self.fresh && *s == self.set {
            return;
        }
        if self.fresh || s.tone != self.set.tone {
            self.kit.set(&s.tone, self.fresh);
        }
        self.set = *s;
        self.band.roll_call(&s.rules, &s.style);
        if self.band.is_idle() {
            self.mood.set(&s.style);
        }
        self.arrange();
        if self.fresh || self.is_asleep() {
            // Nobody hears it: no need to walk.
            for s in &mut self.stands {
                s.now = s.to;
            }
            (self.room, self.gain) = self.faders();
            (self.away, self.lean) = (s.aim, s.glue);
            self.move_on();
        }
        self.fresh = false;
    }

    /// To the place that is asked for, which is silent when they get there.
    fn move_on(&mut self) {
        if self.set.place != self.space.place() {
            self.space.go(self.set.place);
            self.space.clear();
        }
    }

    /// The room, and the last gain: more of it goes into the machines at the
    /// end, less is taken off what they have made, which stays what it was.
    fn faders(&self) -> (f32, [f32; 2]) {
        let s = &self.set;
        // Further off there is less of them and more of everything else.
        (s.room * 1.15 * (0.30 + 1.15 * s.far), [s.gain.max(1.0) / FULL, s.gain.min(1.0)])
    }

    /// Everybody's share of the four lines.
    fn arrange(&mut self) {
        let s = &self.set;
        let direct = (1.0 - 0.72 * s.far) * 1.18;
        let width = 1.0 - 0.45 * s.far;
        for i in 0..SEATS + PIECES {
            let (part, spread) = if i < SEATS {
                let p = part_of(i);
                // Shoulder to shoulder.
                let (k, n) = match p {
                    Part::Trumpets => (i, s.rules.trumpets),
                    Part::Trombones => (i - TRUMPETS, s.rules.trombones),
                    _ => (0, 1),
                };
                (p, if n > 1 { 0.30 * (k as f32 / (n - 1) as f32 - 0.5) } else { 0.0 })
            } else {
                match i - SEATS {
                    0 => (Part::Bass, 0.0),
                    1 => (Part::Snare, 0.0),
                    2 => (Part::Cymbal, 0.0),
                    3 => (Part::Snare, 0.08),
                    // On either side of the street.
                    4 => (Part::Claps, -0.85),
                    _ => (Part::Claps, 0.85),
                }
            };
            let p = part as usize;
            let g = s.level[p] * BALANCE[p];
            let pan = ((s.pan[p] + spread) * width).clamp(-1.0, 1.0);
            let t = 0.25 * std::f32::consts::PI * (1.0 + pan);
            let (l, r) = (t.cos(), t.sin());
            // The place hears everybody from about the same distance, and
            // hears less of where they stand. The band has a microphone in
            // front of it; whoever claps has not.
            let (wl, wr) = (0.5 * l + 0.354, 0.5 * r + 0.354);
            let away = if part == Part::Claps { 2.5 * g } else { g };
            self.stands[i].to = F4::new([g * direct * l, g * direct * r, away * wl, away * wr]);
        }
    }

    // -- what the hands do ------------------------------------------------

    /// Samples of the band until the next turn has room for a stroke that
    /// falls now.
    fn wait(&self) -> u32 {
        if self.used == TURN { TURN as u32 } else { self.used as u32 }
    }

    pub fn note_on(&mut self, key: u8, vel: f32, chan: u8) {
        let n = self.band.n_hits;
        self.band.note_on(key, vel, chan, &self.set.rules, &self.set.style);
        let wait = self.wait();
        for h in &mut self.band.hits[n..self.band.n_hits] {
            h.0 = wait as f32;
        }
    }

    pub fn note_off(&mut self, key: u8, chan: u8) {
        self.band.note_off(key, chan, &self.set.rules, &self.set.style);
    }

    pub fn strike(&mut self, stroke: Stroke, vel: f32) {
        let n = self.band.n_hits;
        self.band.strike(stroke, vel);
        let wait = self.wait();
        for h in &mut self.band.hits[n..self.band.n_hits] {
            h.0 = wait as f32;
        }
    }

    /// A controller, 0 … 1.
    pub fn control(&mut self, cc: u8, v: f32) {
        if !v.is_finite() {
            return;
        }
        let (rules, style) = (self.set.rules, self.set.style);
        match cc {
            1 => self.band.set_wheel(v),
            2 | 11 => self.band.set_breath(v),
            64 => self.band.pedal(v >= 0.5, &rules, &style),
            67 => self.band.falls = v >= 0.5,
            120 => self.panic(),
            121 => self.band.reset_controllers(&rules, &style),
            123..=127 => self.band.all_off(&style),
            _ => {}
        }
    }

    pub fn all_off(&mut self) {
        self.band.all_off(&self.set.style);
    }

    /// Everything stops now.
    pub fn panic(&mut self) {
        self.band.silence();
        self.kit.silence();
        self.space.clear();
        self.glue.clear();
        self.half.clear();
        self.up.clear();
        for s in &mut self.stands {
            s.low = 0.0;
            s.now = s.to;
        }
        self.out = [[0.0; TURN]; 2];
        self.tail = 0;
        self.shown = Shown::default();
    }

    pub fn is_asleep(&self) -> bool {
        self.tail == 0 && self.band.is_idle() && self.band.n_hits == 0 && self.kit.is_idle() && self.space.asleep
    }

    /// What has been going on since last asked.
    pub fn show(&mut self) -> Shown {
        let s = Shown { notes: self.band.notes(), ..self.shown };
        self.shown = Shown::default();
        s
    }

    // -- sound -------------------------------------------------------------

    /// The next samples, at the host's rate.
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        if self.over == 1 {
            self.take(l, r);
            return;
        }
        const PIECE: usize = 256;
        for (l, r) in l.chunks_mut(PIECE).zip(r.chunks_mut(PIECE)) {
            let (mut a, mut b) = ([0.0f32; PIECE], [0.0f32; PIECE]);
            let n = self.up.needed(l.len());
            self.take(&mut a[..n], &mut b[..n]);
            // Nothing in, and nothing left inside: nothing out.
            let silent = a[..n].iter().chain(&b[..n]).all(|x| *x == 0.0);
            self.still = if silent { self.still.saturating_add(n) } else { 0 };
            if self.still > Upsampler::REACH + n {
                l.fill(0.0);
                r.fill(0.0);
                self.up.skip(l.len());
                continue;
            }
            self.up.run([&a[..n], &b[..n]], [&mut *l, &mut *r]);
            // What lies between the samples can still go past the ceiling.
            for x in l.iter_mut().chain(r.iter_mut()) {
                *x = x.clamp(-0.999, 0.999);
            }
        }
    }

    fn take(&mut self, l: &mut [f32], r: &mut [f32]) {
        let mut done = 0;
        while done < l.len() {
            if self.used == TURN {
                self.turn();
                self.used = 0;
            }
            let n = (TURN - self.used).min(l.len() - done);
            l[done..done + n].copy_from_slice(&self.out[0][self.used..self.used + n]);
            r[done..done + n].copy_from_slice(&self.out[1][self.used..self.used + n]);
            self.used += n;
            done += n;
        }
    }

    fn turn(&mut self) {
        self.band.pass(TURN as f32 / self.fs);
        let since = if self.tick.is_multiple_of(2) { 0 } else { TURN };
        let tick = (since == 0).then_some(self.tick / 2);
        self.tick = self.tick.wrapping_add(1);
        if self.is_asleep() {
            self.out = [[0.0; TURN]; 2];
            return;
        }
        for i in 0..std::mem::take(&mut self.band.n_hits) {
            let (wait, hit) = self.band.hits[i];
            self.kit.hit(hit, wait as u32);
        }
        // Falls are asked for with a foot, too.
        let mut style = self.set.style;
        if self.band.falls {
            style.fall = style.fall.max(0.8);
        }
        let style = self.mood.follow(&style, TURN as f32 / self.fs);
        let rules = self.set.rules;
        self.away += WALK * (self.set.aim - self.away);
        let mut bus = [F4::default(); FINE];
        let mut horns = [[0.0f32; FINE]; LANES];
        let mut any = false;
        let live: [_; SEATS] = std::array::from_fn(|s| self.band.live(s, &rules));
        if self.band.high.run(&style, &[live[0], live[1], live[2], live[SOUSA]], &mut horns) {
            any = true;
            for (seat, x) in [0, 1, 2, SOUSA].into_iter().zip(&horns) {
                self.mix(seat, x, &mut bus);
            }
        }
        if self.band.low.run(&style, &[live[3], live[4], live[5], live[6]], &mut horns) {
            any = true;
            for (seat, x) in (TRUMPETS..TENOR).zip(&horns) {
                self.mix(seat, x, &mut bus);
            }
        }
        if self.band.sax.run(&style, &live[TENOR], &mut horns[0]) {
            any = true;
            let x = horns[0];
            self.mix(TENOR, &x, &mut bus);
        }
        let loud = self.band.loud();
        for (s, l) in self.shown.horns.iter_mut().zip(loud) {
            *s = s.max(l);
        }
        let mut four = self.half.block(&bus);
        let mut lines = [[0.0f32; RUN]; PIECES];
        let on = self.kit.run(&mut lines, TURN, tick);
        for (p, line) in lines.iter().enumerate().filter(|(p, _)| on[*p]) {
            any = true;
            let s = &mut self.stands[SEATS + p];
            let step = s.step(TURN);
            for (y, x) in four.iter_mut().zip(line) {
                s.now += step;
                *y += s.now * F4::splat(*x);
            }
        }
        for (s, l) in self.shown.drums.iter_mut().zip(&mut self.kit.loud) {
            *s = s.max(std::mem::take(l));
        }
        // What is still in the filters.
        self.tail = if any { 4 } else { self.tail.saturating_sub(1) };
        let (mut room, gain) = self.faders();
        // From one place to another: round a corner, out of earshot of both.
        if self.set.place != self.space.place() {
            room = 0.0;
            if self.room < 1e-3 && since == 0 {
                self.move_on();
            }
        }
        self.room += WALK * (room - self.room);
        let was = self.gain;
        let step: [f32; 2] = std::array::from_fn(|i| {
            self.gain[i] += WALK * (gain[i] - self.gain[i]);
            (self.gain[i] - was[i]) / TURN as f32
        });
        let mut send = [[0.0f32; TURN]; 2];
        let [l, r] = &mut self.out;
        for (i, y) in four.iter().enumerate() {
            let g = was[0] + step[0] * (i + 1) as f32;
            let y = (*y * F4::splat(g)).array();
            l[i] = y[0];
            r[i] = y[1];
            send[0][i] = y[2];
            send[1][i] = y[3];
        }
        let [a, b] = &mut send;
        self.space.run([a, b], l, r, self.room, since);
        self.lean += WALK * (self.set.glue - self.lean);
        self.glue.run(l, r, self.lean);
        for (i, (l, r)) in l.iter_mut().zip(r.iter_mut()).enumerate() {
            let g = was[1] + step[1] * (i + 1) as f32;
            *l *= g;
            *r *= g;
        }
    }

    /// One horn into the four lines: forwards as it is, round the corner
    /// without its treble.
    fn mix(&mut self, seat: usize, x: &[f32; FINE], bus: &mut [F4; FINE]) {
        let s = &mut self.stands[seat];
        let step = s.step(FINE);
        let k = self.beam[seat];
        // Even a bell that points at us does not point at both ears.
        let away = 0.75 * self.away;
        let mut low = s.low;
        for (y, x) in bus.iter_mut().zip(x) {
            low += k * (x - low);
            let front = x + away * (low - x);
            let round = low + 0.35 * (x - low);
            s.now += step;
            *y += s.now * F4::new([front, front, round, round]);
        }
        s.low = low;
    }
}

impl Stand {
    /// What to add each sample: a walk of some twenty milliseconds.
    fn step(&self, n: usize) -> F4 {
        (self.to - self.now) * F4::splat(0.018 / n as f32)
    }
}

/// The role with this number.
pub fn role(i: usize) -> Role {
    ROLES[i.min(ROLES.len() - 1)]
}
