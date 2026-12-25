//! Who plays what. Keys come in; lips, tongues and sticks are told what to
//! do. This file has the rules and no formulas: before changing one, read
//! the tests at the end, each named after what somebody at a keyboard
//! expects.
//!
//! Eight horns at most: three trumpets, four trombones, a tenor. In a
//! *section* all of them always play: one key is everybody, in octaves,
//! three keys are a chord with the trumpets on top. *Solo* gives every key
//! one player. Keys that arrive together are a chord; a key pressed while
//! another is held is where the nearest voice goes next.

use super::brass::Section;
use super::kit::{Hit, Stroke};
use super::mouth::Horn;
use super::player::{Live, Player, Style};
use super::sax::Sax;

pub const TRUMPETS: usize = 3;
pub const TROMBONES: usize = 4;
pub const HORNS: usize = TRUMPETS + TROMBONES + 1;
/// Seats in the band as the picture and the mixer count them: trumpets,
/// trombones, tenor, sousaphone.
pub const SEATS: usize = HORNS + 1;
pub const TENOR: usize = HORNS - 1;
pub const SOUSA: usize = HORNS;

/// Keys that come this close together are one chord, s.
const CHORD: f32 = 0.045;
const MOST: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    /// Drums, sousaphone and horns, from left to right.
    Band,
    Horns,
    Trumpets,
    Trombones,
    Tenor,
    Sousaphone,
    Drums,
}

pub const ROLES: [Role; 7] = [Role::Band, Role::Horns, Role::Trumpets, Role::Trombones, Role::Tenor, Role::Sousaphone, Role::Drums];

/// How the keyboard is read.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rules {
    pub role: Role,
    /// MIDI channels 2 to 6 and 10 go straight to a section.
    pub channels: bool,
    pub mpe: bool,
    /// Every key one player, instead of everybody all the time.
    pub solo: bool,
    /// Keys pressed over held ones stand beside them, instead of being where
    /// the nearest voice goes.
    pub stack: bool,
    /// Horns that double a note take the octave that suits them.
    pub octaves: bool,
    /// Lowest key of the horns.
    pub split: u8,
    pub bend: f32,
    /// How many of each are out today.
    pub trumpets: usize,
    pub trombones: usize,
    pub tenor: bool,
    pub sousaphone: bool,
}

impl Default for Rules {
    fn default() -> Self {
        Self { role: Role::Band, channels: true, mpe: false, solo: false, stack: false, octaves: true, split: 48, bend: 2.0, trumpets: 2, trombones: 2, tenor: true, sousaphone: true }
    }
}

/// Where a horn is at home (keys): what it can reach, and where the street
/// wants it.
#[derive(Clone, Copy)]
struct Range {
    low: f32,
    high: f32,
    sweet: [f32; 2],
}

const fn range(seat: usize) -> Range {
    if seat < TRUMPETS {
        Range { low: 52.0, high: 87.0, sweet: [62.0, 80.0] }
    } else if seat < TENOR {
        Range { low: 35.0, high: 75.0, sweet: [46.0, 68.0] }
    } else {
        Range { low: 44.0, high: 77.0, sweet: [50.0, 72.0] }
    }
}

/// From the top of the score down.
const SCORE: [usize; HORNS] = [0, 1, 2, TENOR, 3, 4, 5, 6];

/// What it costs a seat to play a key, and the octave it would take.
fn cost(seat: usize, key: f32, octaves: bool) -> (f32, f32) {
    let r = range(seat);
    let at = |k: f32| {
        let out = (r.low - k).max(0.0) + (k - r.high).max(0.0);
        let off = (r.sweet[0] - k).max(0.0) + (k - r.sweet[1]).max(0.0);
        20.0 * out + off + 0.02 * (k - 0.5 * (r.sweet[0] + r.sweet[1])).abs()
    };
    let shifts: &[f32] = if octaves { &[0.0, 12.0, -12.0] } else { &[0.0] };
    shifts.iter().map(|o| (at(key + o) + if *o == 0.0 { 0.0 } else { 0.5 }, *o)).min_by(|a, b| a.0.total_cmp(&b.0)).expect("a shift")
}

/// A key and those who play it.
#[derive(Clone, Copy, Debug)]
struct Voice {
    key: u8,
    chan: u8,
    vel: f32,
    /// Bit per seat.
    who: u16,
    /// The people it was given out among: sections with a channel of their
    /// own do not lend each other players.
    crew: u16,
    /// Finger on the key; or only the pedal.
    held: bool,
    pedal: bool,
    /// The chord it came with.
    chord: u32,
    /// The key this voice came from, if that one is still down.
    from: Option<(u8, u8)>,
}

#[derive(Clone, Copy)]
struct Down {
    key: u8,
    chan: u8,
}

/// Voices of the horns, and the keys that are down.
struct Desk {
    voices: [Voice; MOST],
    n: usize,
    down: [Down; MOST],
    keys: usize,
    chord: u32,
    /// Seconds since the first key of the last chord.
    since: f32,
}

const NOBODY: Voice = Voice { key: 0, chan: 0, vel: 0.0, who: 0, crew: 0, held: false, pedal: false, chord: 0, from: None };

impl Desk {
    const fn new() -> Self {
        Self { voices: [NOBODY; MOST], n: 0, down: [Down { key: 0, chan: 0 }; MOST], keys: 0, chord: 0, since: 9.0 }
    }

    fn drop(&mut self, i: usize) {
        self.voices.copy_within(i + 1..self.n, i);
        self.n -= 1;
    }

    fn press(&mut self, key: u8, chan: u8) {
        self.lift(key, chan);
        if self.keys < MOST {
            self.down[self.keys] = Down { key, chan };
            self.keys += 1;
        }
    }

    fn lift(&mut self, key: u8, chan: u8) {
        if let Some(i) = (0..self.keys).find(|&i| self.down[i].key == key && self.down[i].chan == chan) {
            self.down.copy_within(i + 1..self.keys, i);
            self.keys -= 1;
        }
    }

    fn is_down(&self, key: u8, chan: u8) -> bool {
        self.down[..self.keys].iter().any(|d| d.key == key && d.chan == chan)
    }
}

/// What a seat has been told to play.
#[derive(Clone, Copy, Default, PartialEq)]
struct Told {
    key: f32,
    chan: u8,
    note: u8,
    playing: bool,
}

pub struct Band {
    /// Trumpets and the sousaphone, trombones, the tenor.
    pub high: Section,
    pub low: Section,
    pub sax: Sax,
    desk: Desk,
    bass: Desk,
    told: [Told; SEATS],
    out_today: u16,
    // Hands and feet.
    bend: [f32; 16],
    press: [f32; 16],
    key_bend: [f32; 128],
    key_press: [f32; 128],
    wheel: f32,
    breath: f32,
    sustain: bool,
    /// Pedal 67: whatever is let go of falls off.
    pub falls: bool,
    /// Sticks to be swung, and when (s).
    pub hits: [(f32, Hit); MOST],
    pub n_hits: usize,
}

/// Which section a seat's player sits in: 0 high, 1 low, 2 sax; and where.
const fn chair(seat: usize) -> (usize, usize) {
    if seat < TRUMPETS {
        (0, seat)
    } else if seat < TENOR {
        (1, seat - TRUMPETS)
    } else if seat == TENOR {
        (2, 0)
    } else {
        (0, TRUMPETS)
    }
}

fn put(at: &mut f32, v: f32, least: f32, most: f32) {
    if v.is_finite() {
        *at = v.clamp(least, most);
    }
}

/// How hard a key was hit; in the middle, if nobody knows.
fn hardness(v: f32) -> f32 {
    if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.6 }
}

impl Band {
    /// `fs`: the band's own rate.
    pub fn new(fs: f64) -> Self {
        Self {
            high: Section::new([Horn::Trumpet, Horn::Trumpet, Horn::Trumpet, Horn::Sousaphone], fs, 1995),
            low: Section::new([Horn::Trombone; 4], fs, 504),
            sax: Sax::new(fs, 8),
            desk: Desk::new(),
            bass: Desk::new(),
            told: [Told::default(); SEATS],
            out_today: 0,
            bend: [0.0; 16],
            press: [0.0; 16],
            key_bend: [0.0; 128],
            key_press: [0.0; 128],
            wheel: 0.0,
            breath: 1.0,
            sustain: false,
            falls: false,
            hits: [(0.0, Hit { stroke: Stroke::Bass, velocity: 0.0 }); MOST],
            n_hits: 0,
        }
    }

    pub fn player(&mut self, seat: usize) -> &mut Player {
        match chair(seat) {
            (0, l) => &mut self.high.players[l],
            (1, l) => &mut self.low.players[l],
            _ => &mut self.sax.player,
        }
    }

    /// Loudest thing out of each bell just now, Pa.
    pub fn loud(&self) -> [f32; SEATS] {
        let (h, l, s) = (self.high.loud(), self.low.loud(), self.sax.loud());
        std::array::from_fn(|i| match chair(i) {
            (0, k) => h[k],
            (1, k) => l[k],
            _ => s,
        })
    }

    pub fn silence(&mut self) {
        self.high.silence();
        self.low.silence();
        self.sax.silence();
        self.desk = Desk::new();
        self.bass = Desk::new();
        self.told = [Told::default(); SEATS];
        self.n_hits = 0;
    }

    pub fn is_idle(&self) -> bool {
        self.high.is_idle() && self.low.is_idle() && self.sax.is_idle()
    }

    // -- the hands -------------------------------------------------------
    // What is not a number is not a message.

    pub fn set_bend(&mut self, chan: u8, v: f32) {
        put(&mut self.bend[usize::from(chan & 15)], v, -1.0, 1.0);
    }
    pub fn set_pressure(&mut self, chan: u8, v: f32) {
        put(&mut self.press[usize::from(chan & 15)], v, 0.0, 1.0);
    }
    pub fn set_key_bend(&mut self, key: u8, semis: f32) {
        put(&mut self.key_bend[usize::from(key & 127)], semis, -48.0, 48.0);
    }
    pub fn set_key_pressure(&mut self, key: u8, v: f32) {
        put(&mut self.key_press[usize::from(key & 127)], v, 0.0, 1.0);
    }
    pub fn set_wheel(&mut self, v: f32) {
        put(&mut self.wheel, v, 0.0, 1.0);
    }
    pub fn set_breath(&mut self, v: f32) {
        put(&mut self.breath, v, 0.0, 1.0);
    }
    pub fn pedal_down(&self) -> bool {
        self.sustain
    }

    pub fn reset_controllers(&mut self, rules: &Rules, style: &Style) {
        self.bend = [0.0; 16];
        self.press = [0.0; 16];
        self.key_bend = [0.0; 128];
        self.key_press = [0.0; 128];
        self.wheel = 0.0;
        self.breath = 1.0;
        self.falls = false;
        self.pedal(false, rules, style);
    }

    pub fn pedal(&mut self, down: bool, rules: &Rules, style: &Style) {
        self.sustain = down;
        if down {
            return;
        }
        for bass in [false, true] {
            let mut i = 0;
            while i < self.desk_of(bass).n {
                let v = self.desk_of(bass).voices[i];
                if v.pedal && !v.held {
                    self.end(bass, i, rules, style);
                } else {
                    self.desk_of(bass).voices[i].pedal = false;
                    i += 1;
                }
            }
        }
    }

    fn desk_of(&mut self, bass: bool) -> &mut Desk {
        if bass { &mut self.bass } else { &mut self.desk }
    }

    /// Where a key on a channel goes: a role, and the key it finds there.
    fn route(&self, key: u8, chan: u8, rules: &Rules) -> Role {
        if rules.channels && !rules.mpe {
            match chan {
                1 => return Role::Trumpets,
                2 => return Role::Trombones,
                3 => return Role::Tenor,
                4 => return Role::Sousaphone,
                5 => return Role::Horns,
                9 => return Role::Drums,
                _ => {}
            }
        }
        match rules.role {
            Role::Band if key < 28 => Role::Drums,
            Role::Band if key < rules.split => Role::Sousaphone,
            Role::Band => Role::Horns,
            r => r,
        }
    }

    /// Who is out today, a bit per seat.
    fn crew(role: Role, r: &Rules) -> u16 {
        let bits = |from: usize, n: usize| (((1u32 << n) - 1) << from) as u16;
        let (tp, tb, ts) = (bits(0, r.trumpets.min(TRUMPETS)), bits(TRUMPETS, r.trombones.min(TROMBONES)), u16::from(r.tenor) << TENOR);
        match role {
            Role::Trumpets => tp,
            Role::Trombones => tb,
            Role::Tenor => ts,
            _ => tp | tb | ts,
        }
    }

    /// People who went home stop playing.
    pub fn roll_call(&mut self, rules: &Rules, style: &Style) {
        let today = Self::crew(Role::Horns, rules) | u16::from(rules.sousaphone) << SOUSA;
        let gone = self.out_today & !today;
        self.out_today = today;
        if gone == 0 {
            return;
        }
        for bass in [false, true] {
            let mut i = 0;
            while i < self.desk_of(bass).n {
                let v = &mut self.desk_of(bass).voices[i];
                v.who &= !gone;
                if v.who == 0 {
                    self.desk_of(bass).drop(i);
                } else {
                    i += 1;
                }
            }
        }
        for seat in 0..SEATS {
            if gone >> seat & 1 == 1 {
                self.hush(seat, style.loose);
            }
        }
    }

    fn tell(&mut self, seat: usize, v: &Voice, octave: f32, slur: bool, first: bool, style: &Style) {
        let key = f32::from(v.key) + octave;
        let r = if seat == SOUSA { Range { low: 25.0, high: 61.0, sweet: [28.0, 50.0] } } else { range(seat) };
        // Nobody refuses a note; it moves to an octave they have.
        let mut k = key;
        while k < r.low {
            k += 12.0;
        }
        while k > r.high {
            k -= 12.0;
        }
        self.told[seat] = Told { key: k, chan: v.chan, note: v.key, playing: true };
        let loose = style.loose;
        self.player(seat).play(k, v.vel, slur, 0.0, loose, first);
    }

    fn hush(&mut self, seat: usize, loose: f32) {
        if self.told[seat].playing {
            self.told[seat].playing = false;
            self.player(seat).stop(0.0, loose);
        }
    }

    /// Time passes: `dt` seconds.
    pub fn pass(&mut self, dt: f32) {
        self.desk.since += dt;
        self.bass.since += dt;
    }

    pub fn note_on(&mut self, key: u8, vel: f32, chan: u8, rules: &Rules, style: &Style) {
        let vel = hardness(vel);
        self.roll_call(rules, style);
        match self.route(key, chan, rules) {
            Role::Drums => {
                let low = rules.role == Role::Band && !(rules.channels && chan == 9 && !rules.mpe);
                if let Some(stroke) = Stroke::of(key, low) {
                    self.strike(stroke, vel);
                }
            }
            Role::Sousaphone => {
                if rules.sousaphone {
                    self.bass_on(key, vel, chan, rules, style);
                }
            }
            role => self.horns_on(key, vel, chan, Self::crew(role, rules), rules, style),
        }
    }

    pub fn strike(&mut self, stroke: Stroke, velocity: f32) {
        if self.n_hits < MOST {
            self.hits[self.n_hits] = (0.0, Hit { stroke, velocity: hardness(velocity) });
            self.n_hits += 1;
        }
    }

    /// One voice, the last key down.
    fn bass_on(&mut self, key: u8, vel: f32, chan: u8, rules: &Rules, style: &Style) {
        self.bass.press(key, chan);
        let slur = !rules.stack && self.bass.n > 0 && self.bass.voices[0].held && self.bass.voices[0].key != key;
        let from = slur.then(|| (self.bass.voices[0].key, self.bass.voices[0].chan));
        let v = Voice { key, chan, vel, who: 1 << SOUSA, crew: 1 << SOUSA, held: true, pedal: self.sustain, chord: 0, from };
        self.bass.voices[0] = v;
        self.bass.n = 1;
        self.tell(SOUSA, &v, 0.0, slur, true, style);
    }

    fn horns_on(&mut self, key: u8, vel: f32, chan: u8, crew: u16, rules: &Rules, style: &Style) {
        if crew == 0 {
            return;
        }
        self.desk.press(key, chan);
        // A new chord, or one more key of the last?
        if self.desk.since > CHORD {
            self.desk.chord = self.desk.chord.wrapping_add(1);
            self.desk.since = 0.0;
        }
        let chord = self.desk.chord;
        // The same key again: the same people again.
        if let Some(i) = (0..self.desk.n).find(|&i| self.desk.voices[i].key == key && self.desk.voices[i].chan == chan) {
            if self.desk.voices[i].chord != chord {
                let v = Voice { vel, held: true, pedal: self.sustain, chord, from: None, ..self.desk.voices[i] };
                self.desk.voices[i] = v;
                self.again(&v, false, rules, style);
            }
            return;
        }
        // Where the nearest voice goes next.
        if !rules.stack {
            let near = (0..self.desk.n)
                .filter(|&i| {
                    let v = &self.desk.voices[i];
                    v.chord != chord && v.held && v.who & crew != 0 && (rules.mpe || v.chan == chan)
                })
                .min_by_key(|&i| (i32::from(self.desk.voices[i].key) - i32::from(key)).abs());
            if let Some(i) = near {
                let old = self.desk.voices[i];
                let v = Voice { key, chan, vel, held: true, pedal: self.sustain, chord, from: Some((old.key, old.chan)), ..old };
                self.desk.voices[i] = v;
                self.again(&v, true, rules, style);
                return;
            }
        }
        // Somebody free, or somebody this chord has only just been given to.
        let mut busy = 0u16;
        for v in &self.desk.voices[..self.desk.n] {
            if v.chord != chord || v.crew != crew || v.from.is_some() {
                busy |= v.who;
            }
        }
        let mut free = crew & !busy;
        if free == 0 {
            // Everybody has a note already. The fullest voice gives up half,
            // or the oldest gives up.
            let ours = |v: &Voice| (v.who & crew).count_ones();
            let i = (0..self.desk.n).filter(|&i| ours(&self.desk.voices[i]) > 0 && (self.desk.voices[i].chord != chord || self.desk.voices[i].crew != crew)).max_by_key(|&i| (ours(&self.desk.voices[i]), u32::MAX - self.desk.voices[i].chord));
            let Some(i) = i else { return };
            let who = self.desk.voices[i].who & crew;
            let n = who.count_ones();
            let mut left = who;
            for (k, seat) in SCORE.iter().filter(|s| who >> **s & 1 == 1).enumerate() {
                if k as u32 >= n / 2 {
                    left &= !(1 << seat);
                }
            }
            if n == 1 {
                left = 0;
            }
            free = who & !left;
            self.desk.voices[i].who &= !free;
            if self.desk.voices[i].who == 0 {
                self.desk.drop(i);
            }
        }
        if self.desk.n == MOST {
            self.desk.drop(0);
        }
        self.desk.voices[self.desk.n] = Voice { key, chan, vel, who: 0, crew, held: true, pedal: self.sustain, chord, from: None };
        self.desk.n += 1;
        self.deal(chord, crew, free, rules, style);
    }

    /// Give the keys of a chord to the people who are free, top to bottom.
    fn deal(&mut self, chord: u32, crew: u16, free: u16, rules: &Rules, style: &Style) {
        let mut keys = [0usize; MOST];
        let mut k = 0;
        for i in 0..self.desk.n {
            let v = &self.desk.voices[i];
            if v.chord == chord && v.crew == crew && v.from.is_none() {
                keys[k] = i;
                k += 1;
            }
        }
        keys[..k].sort_unstable_by_key(|&i| std::cmp::Reverse(self.desk.voices[i].key));
        let mut seats = [0usize; HORNS];
        let mut n = 0;
        for s in SCORE {
            if free >> s & 1 == 1 {
                seats[n] = s;
                n += 1;
            }
        }
        if n == 0 || k == 0 {
            return;
        }
        let key_of = |j: usize, d: &Desk| f32::from(d.voices[keys[j]].key);
        let mut share = [0u16; MOST];
        if rules.solo || k >= n {
            // One each, whoever it suits; with more keys than people the
            // inner ones go without.
            let take = k.min(n);
            let which = |j: usize| if j + 1 == take && k > take { k - 1 } else { j };
            let mut left = free;
            for j in 0..take {
                let key = key_of(which(j), &self.desk);
                let best = seats[..n].iter().copied().filter(|s| left >> s & 1 == 1).min_by(|a, b| {
                    // Those already on it keep it.
                    let c = |s: usize| cost(s, key, false).0 - if self.told[s].playing && self.told[s].note == key as u8 { 3.0 } else { 0.0 } + 0.01 * s as f32;
                    c(*a).total_cmp(&c(*b))
                });
                if let Some(s) = best {
                    share[which(j)] = 1 << s;
                    left &= !(1 << s);
                }
            }
        } else {
            // Everybody plays: cut the score into as many parts as there are
            // keys, evenly, where it hurts least.
            let mut best = [[(f32::MAX, 0usize); HORNS + 1]; MOST + 1];
            best[0][0].0 = 0.0;
            let even = n as f32 / k as f32;
            for j in 0..k {
                for to in j + 1..=n - (k - j - 1) {
                    for from in j..to {
                        if best[j][from].0 == f32::MAX {
                            continue;
                        }
                        let own: f32 = seats[from..to].iter().map(|s| cost(*s, key_of(j, &self.desk), rules.octaves).0).sum();
                        let c = best[j][from].0 + own + 2.5 * ((to - from) as f32 - even).powi(2);
                        if c < best[j + 1][to].0 {
                            best[j + 1][to] = (c, from);
                        }
                    }
                }
            }
            let mut to = n;
            for j in (0..k).rev() {
                let from = best[j + 1][to].1;
                for s in &seats[from..to] {
                    share[j] |= 1 << s;
                }
                to = from;
            }
        }
        for j in 0..k {
            let i = keys[j];
            self.desk.voices[i].who = share[j];
            let v = self.desk.voices[i];
            self.again(&v, false, rules, style);
        }
        // Keys nobody can play are not voices.
        let mut i = 0;
        while i < self.desk.n {
            if self.desk.voices[i].who == 0 { self.desk.drop(i) } else { i += 1 }
        }
    }

    /// Everybody of a voice plays its key. Those who already do go on.
    fn again(&mut self, v: &Voice, slur: bool, rules: &Rules, style: &Style) {
        let key = f32::from(v.key);
        let mut octave = [0.0f32; HORNS];
        let mut there = false;
        for s in 0..HORNS {
            if v.who >> s & 1 == 1 {
                octave[s] = cost(s, key, rules.octaves && !rules.solo).1;
                there |= octave[s] == 0.0;
            }
        }
        if !there {
            // The key itself has to be heard.
            let best = (0..HORNS).filter(|s| v.who >> s & 1 == 1).min_by(|a, b| cost(*a, key, false).0.total_cmp(&cost(*b, key, false).0));
            if let Some(s) = best {
                octave[s] = 0.0;
            }
        }
        // Whoever has the note itself is on time.
        let first = (0..HORNS).find(|s| v.who >> s & 1 == 1 && octave[*s] == 0.0);
        for s in 0..HORNS {
            if v.who >> s & 1 == 1 {
                let same = self.told[s].playing && self.told[s].note == v.key && self.told[s].chan == v.chan && (self.told[s].key - key - octave[s]).abs() < 0.5;
                if !(same && self.desk.since > 0.0 && v.chord == self.desk.chord && self.desk.since <= CHORD) {
                    self.tell(s, v, octave[s], slur, Some(s) == first, style);
                }
            }
        }
    }

    pub fn note_off(&mut self, key: u8, chan: u8, rules: &Rules, style: &Style) {
        for bass in [false, true] {
            self.desk_of(bass).lift(key, chan);
            let sustain = self.sustain;
            let d = self.desk_of(bass);
            let Some(i) = (0..d.n).find(|&i| d.voices[i].key == key && d.voices[i].chan == chan) else { continue };
            d.voices[i].held = false;
            if sustain {
                d.voices[i].pedal = true;
            } else {
                self.end(bass, i, rules, style);
            }
        }
    }

    /// The end of a voice; or back to the key it came from.
    fn end(&mut self, bass: bool, i: usize, rules: &Rules, style: &Style) {
        let d = self.desk_of(bass);
        let v = d.voices[i];
        // The bass goes back to any key still down, a horn to its own.
        let back = if bass { (0..d.keys).next_back().map(|k| (d.down[k].key, d.down[k].chan)) } else { v.from.filter(|&(k, c)| d.is_down(k, c) && !d.voices[..d.n].iter().any(|v| v.key == k && v.chan == c)) };
        if let Some((key, chan)) = back.filter(|_| !rules.stack) {
            let v = Voice { key, chan, held: true, pedal: false, from: None, ..v };
            d.voices[i] = v;
            if bass {
                self.tell(SOUSA, &v, 0.0, true, true, style)
            } else {
                self.again(&v, true, rules, style)
            }
            return;
        }
        d.drop(i);
        for s in 0..SEATS {
            if v.who >> s & 1 == 1 {
                self.hush(s, style.loose);
            }
        }
    }

    /// Everybody stops where they are.
    pub fn all_off(&mut self, style: &Style) {
        self.desk = Desk::new();
        self.bass = Desk::new();
        self.sustain = false;
        for s in 0..SEATS {
            self.hush(s, style.loose);
        }
    }

    /// What the hands at the keyboard are doing to a seat.
    pub fn live(&self, seat: usize, rules: &Rules) -> Live {
        let t = self.told[seat];
        let c = usize::from(t.chan & 15);
        let k = usize::from(t.note & 127);
        let whole = if rules.mpe { 48.0 } else { rules.bend };
        let wide = if rules.mpe && c != 0 { self.bend[0] * rules.bend } else { 0.0 };
        Live { bend: self.bend[c] * whole + wide + self.key_bend[k], wheel: self.wheel, press: self.press[c].max(self.key_press[k]), breath: self.breath }
    }

    /// The keys being played, for the picture: 0 where nobody plays.
    pub fn notes(&self) -> [f32; SEATS] {
        std::array::from_fn(|s| if self.told[s].playing { self.told[s].key } else { 0.0 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn band() -> (Band, Rules, Style) {
        (Band::new(48_000.0), Rules::default(), Style { loose: 0.0, ..Style::default() })
    }

    fn on(b: &mut Band, keys: &[u8], r: &Rules, s: &Style) {
        for k in keys {
            b.note_on(*k, 0.8, 0, r, s);
            b.pass(0.004);
        }
        b.pass(0.2);
    }

    /// Seats and what they play.
    fn who(b: &Band) -> Vec<(usize, u8)> {
        (0..SEATS).filter(|s| b.told[*s].playing).map(|s| (s, b.told[s].key as u8)).collect()
    }

    #[test]
    fn one_key_is_everybody_in_octaves() {
        let (mut b, r, s) = band();
        on(&mut b, &[60], &r, &s);
        assert_eq!(who(&b), [(0, 72), (1, 72), (3, 60), (4, 60), (TENOR, 60)]);
        b.note_off(60, 0, &r, &s);
        assert!(who(&b).is_empty());
        // Without the octaves, all on the key itself.
        let r = Rules { octaves: false, ..r };
        on(&mut b, &[60], &r, &s);
        assert!(who(&b).iter().all(|(_, k)| *k == 60));
    }

    #[test]
    fn a_chord_is_shared_out_from_the_top() {
        let (mut b, r, s) = band();
        for keys in [[58u8, 62, 65, 70], [70, 58, 65, 62]] {
            on(&mut b, &keys, &r, &s);
            let w = who(&b);
            assert_eq!(w.len(), 5, "somebody is not playing: {w:?}");
            let has = |k: u8| w.iter().filter(|(_, x)| *x == k).count();
            assert!(keys.iter().all(|k| has(*k) >= 1), "{w:?}");
            assert_eq!(w.iter().find(|x| x.0 == 0), Some(&(0, 70)), "first trumpet has the top: {w:?}");
            assert!(w.iter().filter(|x| (TRUMPETS..TENOR).contains(&x.0)).all(|x| x.1 <= 65), "{w:?}");
            for k in keys {
                b.note_off(k, 0, &r, &s);
            }
            assert!(who(&b).is_empty());
        }
    }

    #[test]
    fn a_line_over_a_held_chord_moves_the_nearest_voice() {
        let (mut b, r, s) = band();
        on(&mut b, &[53, 58, 62, 70], &r, &s);
        let before = who(&b);
        on(&mut b, &[72], &r, &s);
        let after = who(&b);
        for (x, y) in before.iter().zip(&after) {
            assert_eq!(x.0, y.0);
            assert_eq!(y.1, if x.1 == 70 { 72 } else { x.1 }, "{before:?} {after:?}");
        }
        // Let go of it with the old key still down: back again.
        b.note_off(72, 0, &r, &s);
        assert_eq!(who(&b), before);
        // Let go of the old key first: it is nobody's.
        on(&mut b, &[72], &r, &s);
        b.note_off(70, 0, &r, &s);
        assert_eq!(who(&b), after);
    }

    #[test]
    fn stacked_keys_find_somebody() {
        let (mut b, r, s) = band();
        let r = Rules { stack: true, ..r };
        on(&mut b, &[60], &r, &s);
        on(&mut b, &[67], &r, &s);
        let w = who(&b);
        assert_eq!(w.len(), 5);
        assert!(w.iter().any(|x| x.1 % 12 == 0) && w.iter().any(|x| x.1 % 12 == 7), "{w:?}");
    }

    #[test]
    fn solo_is_one_each() {
        let (mut b, r, s) = band();
        let r = Rules { solo: true, ..r };
        on(&mut b, &[74], &r, &s);
        assert_eq!(who(&b), [(0, 74)]);
        b.note_off(74, 0, &r, &s);
        on(&mut b, &[50], &r, &s);
        assert_eq!(who(&b), [(3, 50)]);
        b.note_off(50, 0, &r, &s);
        on(&mut b, &[50, 57, 60, 66, 70, 74], &r, &s);
        let w = who(&b);
        assert_eq!(w.len(), 5, "five horns, six keys: {w:?}");
        assert!(w.iter().any(|x| x.1 == 74) && w.iter().any(|x| x.1 == 50), "the outer voices matter: {w:?}");
    }

    #[test]
    fn the_left_hand_has_the_bass_and_the_drums() {
        let (mut b, r, s) = band();
        on(&mut b, &[34], &r, &s);
        assert_eq!(who(&b), [(SOUSA, 34)]);
        on(&mut b, &[41], &r, &s);
        assert_eq!(who(&b), [(SOUSA, 41)], "one voice, the last key");
        b.note_off(41, 0, &r, &s);
        assert_eq!(who(&b), [(SOUSA, 34)], "and back");
        b.note_off(34, 0, &r, &s);
        on(&mut b, &[24, 26], &r, &s);
        assert!(who(&b).is_empty());
        assert_eq!(b.n_hits, 2);
        // Channels go straight to their section, which does what sections do.
        b.note_on(67, 0.8, 1, &r, &s);
        assert_eq!(who(&b), [(0, 67), (1, 67)]);
        b.note_on(36, 0.8, 9, &r, &s);
        assert_eq!(b.n_hits, 3);
    }

    /// A score with a channel for each section: however thick it gets, nobody
    /// plays another section's part.
    #[test]
    fn sections_keep_to_their_own_channel() {
        let (mut b, r, s) = band();
        // All at once, as a sequencer does it.
        for (key, chan) in [(70u8, 1u8), (53, 2), (58, 2), (62, 3), (34, 4)] {
            b.note_on(key, 0.8, chan, &r, &s);
        }
        let all = [(0, 70), (1, 70), (3, 58), (4, 53), (TENOR, 62), (SOUSA, 34)];
        assert_eq!(who(&b), all);
        // More trombone notes than trombones, now and later.
        b.note_on(50, 0.8, 2, &r, &s);
        b.pass(0.2);
        b.note_on(46, 0.8, 2, &Rules { stack: true, ..r }, &s);
        let w = who(&b);
        assert!(w.contains(&(0, 70)) && w.contains(&(1, 70)) && w.contains(&(TENOR, 62)) && w.contains(&(SOUSA, 34)), "{w:?}");
        assert!(w.iter().filter(|x| (TRUMPETS..TENOR).contains(&x.0)).all(|x| [46, 50, 53, 58].contains(&x.1)), "{w:?}");
        // The trumpets go on; the others do not notice.
        b.pass(0.2);
        b.note_on(74, 0.8, 1, &r, &s);
        let after = who(&b);
        assert!(after.contains(&(0, 74)) && after.contains(&(1, 74)) && after.contains(&(TENOR, 62)), "{after:?}");
    }

    /// With MPE, a finger bends and leans on its own note; the first channel
    /// is for all of them.
    #[test]
    fn a_finger_bends_its_own_note() {
        let (mut b, r, s) = band();
        let r = Rules { mpe: true, solo: true, octaves: false, ..r };
        b.note_on(60, 0.8, 1, &r, &s);
        b.note_on(65, 0.8, 2, &r, &s);
        b.set_bend(2, 0.25);
        b.set_pressure(1, 0.7);
        let hands = |b: &Band, key: u8| {
            let (seat, _) = who(b).into_iter().find(|(_, k)| *k == key).expect("somebody plays it");
            let l = b.live(seat, &r);
            (l.bend, l.press)
        };
        assert_eq!((hands(&b, 60), hands(&b, 65)), ((0.0, 0.7), (12.0, 0.0)));
        b.set_bend(0, -1.0);
        assert_eq!((hands(&b, 60).0, hands(&b, 65).0), (-r.bend, 12.0 - r.bend));
    }

    #[test]
    fn those_who_go_home_stop() {
        let (mut b, r, s) = band();
        on(&mut b, &[60], &r, &s);
        let fewer = Rules { trumpets: 0, trombones: 1, ..r };
        b.roll_call(&fewer, &s);
        assert_eq!(who(&b), [(3, 60), (TENOR, 60)]);
        b.note_off(60, 0, &fewer, &s);
        assert!(who(&b).is_empty());
    }

    #[test]
    fn the_pedal_holds_and_lets_go() {
        let (mut b, r, s) = band();
        b.pedal(true, &r, &s);
        on(&mut b, &[60, 64, 67], &r, &s);
        for k in [60, 64, 67] {
            b.note_off(k, 0, &r, &s);
        }
        assert_eq!(who(&b).len(), 5);
        b.pedal(false, &r, &s);
        assert!(who(&b).is_empty());
    }
}
