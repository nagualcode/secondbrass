//! The picture: the band on its way past seven house-fronts, and whoever
//! follows it, all of it cut from painted paper.
//!
//! Every figure is somebody. Touch one and he goes home; what stays behind
//! is the hole he was cut from, and touching that brings him back. The disc
//! on each wall is where the section stands: across is left and right, up is
//! louder. The star over the bass drum is the cymbal's own. What comes out
//! of a bell is as large as it is loud, and the slides are where the note
//! is.

use super::Ctx;
use super::controls::{Handle, dot};
use super::paint::*;
use crate::dsp::band::{SEATS, SOUSA, TENOR, TROMBONES, TRUMPETS};
use crate::dsp::kit::PIECES;
use crate::dsp::mouth::{Horn, Mouth, hz};
use crate::dsp::people::PEOPLE;
use crate::params::SecondBrassParamsParamId as P;
use crate::params::{load_f32, take_f32};
use egui::{Align2, Color32, Painter, Pos2, Rect, Sense, Ui, Vec2, pos2, vec2};
use std::f32::consts::{PI, TAU};
use truce_core::editor::PluginContextReadF32;

/// Below this (Pa at a metre) nobody moves.
pub const AUDIBLE: f32 = 0.03;

/// The walls from left to right.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wall {
    Trombones,
    Trumpets,
    Tenor,
    Sousaphone,
    Snare,
    Bass,
    Claps,
}

const WALLS: [Wall; 7] = [Wall::Trombones, Wall::Trumpets, Wall::Tenor, Wall::Sousaphone, Wall::Snare, Wall::Bass, Wall::Claps];
/// Room each of them takes, against its height.
const ROOM: [f32; 7] = [2.95, 2.30, 1.25, 1.50, 1.20, 1.45, 1.75];

pub struct House {
    pub wall: Wall,
    pub r: Rect,
    /// Where everybody stands (feet), and how tall they are.
    pub spots: Vec<Pos2>,
    pub tall: f32,
    /// Level and pan.
    pub sun: Handle,
}

impl House {
    pub fn name(&self) -> &'static str {
        ["Trombones", "Trumpets", "Tenor", "Sousaphone", "Snare", "Bass drum", "Claps"][self.wall as usize]
    }

    /// The parameter that says who is out, and how many can be.
    pub fn crew(&self) -> (P, usize) {
        match self.wall {
            Wall::Trombones => (P::Trombones, TROMBONES),
            Wall::Trumpets => (P::Trumpets, TRUMPETS),
            Wall::Tenor => (P::Tenor, 1),
            Wall::Sousaphone => (P::Sousaphone, 1),
            Wall::Snare => (P::Snare, 1),
            Wall::Bass => (P::Drum, 1),
            Wall::Claps => (P::Claps, PEOPLE),
        }
    }

    pub fn mix(&self) -> (P, P) {
        [(P::LvTrombones, P::PanTrombones), (P::LvTrumpets, P::PanTrumpets), (P::LvTenor, P::PanTenor), (P::LvSousaphone, P::PanSousaphone), (P::LvSnare, P::PanSnare), (P::LvDrum, P::PanDrum), (P::LvClaps, P::PanClaps)][self.wall as usize]
    }

    /// What can be touched of somebody.
    pub fn touch(&self, i: usize) -> Rect {
        let w = (self.r.width() / self.spots.len() as f32).min(0.62 * self.tall).max(10.0);
        Rect::from_min_max(pos2(self.spots[i].x - 0.5 * w, self.spots[i].y - 1.05 * self.tall), pos2(self.spots[i].x + 0.5 * w, self.spots[i].y)).intersect(self.r)
    }

    /// The cymbal's star.
    pub fn star(&self) -> Option<Handle> {
        let r = self.r;
        (self.wall == Wall::Bass).then(|| Handle { x: None, y: Some((P::LvCymbal, r.bottom() - 0.20 * r.height(), r.top() + 0.08 * r.height())), rest: pos2(r.right() - (0.13 * r.width()).max(10.0), r.center().y) })
    }
}

/// Seven walls in one row, or in two where that makes for taller people.
pub fn houses(a: Rect) -> Vec<House> {
    if a.height() < 24.0 || a.width() < 60.0 {
        return Vec::new();
    }
    let gap = (0.012 * a.width()).clamp(3.0, 9.0);
    let a = a.shrink2(vec2(gap, 0.0));
    let tall = |n: f32, rows: f32| (0.80 * (a.height() / rows - gap)).min(a.width() / n / 0.56);
    let one = tall(ROOM.iter().sum::<f32>(), 1.0);
    let rows: &[&[usize]] = if tall(7.15, 2.0) > 1.08 * one { &[&[0, 1], &[2, 3, 4, 5, 6]] } else { &[&[0, 1, 2, 3, 4, 5, 6]] };
    let h = (a.height() - gap * (rows.len() - 1) as f32) / rows.len() as f32;
    let mut out = Vec::new();
    for (j, row) in rows.iter().enumerate() {
        let all: f32 = row.iter().map(|i| ROOM[*i]).sum();
        let unit = (a.width() - gap * (row.len() - 1) as f32) / all;
        let mut x = a.left();
        for &i in *row {
            let w = unit * ROOM[i];
            let r = Rect::from_min_size(pos2(x, a.top() + j as f32 * (h + gap)), vec2(w, h));
            x += w + gap;
            out.push(house(WALLS[i], r));
        }
    }
    out
}

fn house(wall: Wall, r: Rect) -> House {
    let n = match wall {
        Wall::Trombones => TROMBONES,
        Wall::Trumpets => TRUMPETS,
        Wall::Claps => PEOPLE,
        _ => 1,
    };
    let name = name_height(r);
    let ground = r.bottom() - name;
    let each = r.width() / (n as f32 + 0.10);
    let tall = (0.90 * (ground - r.top())).min(each / if n > 1 { 0.50 } else { 0.62 });
    // What they hold is in front of them.
    let place = match wall {
        Wall::Trombones | Wall::Trumpets => 0.40,
        Wall::Tenor => 0.44,
        Wall::Sousaphone | Wall::Bass => 0.53,
        Wall::Snare => 0.48,
        Wall::Claps => 0.5,
    };
    if wall == Wall::Claps {
        return crowd(r, ground);
    }
    let spots = (0..n).map(|i| pos2(r.left() + (i as f32 + place) * each, ground - 0.05 * tall * (i % 2) as f32)).collect();
    let (m, top) = ((0.09 * r.width()).max(8.0), r.top() + (0.07 * r.height()).max(8.0));
    let mut h = House { wall, r, spots, tall, sun: Handle { x: None, y: None, rest: r.center() } };
    let (level, pan) = h.mix();
    h.sun = Handle { x: Some((pan, r.left() + m, r.right() - m)), y: Some((level, ground - 0.06 * r.height(), top)), rest: r.center() };
    h
}

/// The people behind the band: half of them in front, the others looking
/// over their shoulders. Everybody has a strip of the wall to be touched in.
fn crowd(r: Rect, ground: f32) -> House {
    let each = r.width() / (PEOPLE as f32 + 0.6);
    let tall = (0.70 * (ground - r.top())).min(4.7 * each);
    let spots = (0..PEOPLE)
        .map(|i| {
            let (row, k) = (i / (PEOPLE / 2), i % (PEOPLE / 2));
            pos2(r.left() + (2 * k + row) as f32 * each + 0.8 * each, ground - 0.03 * tall * (k % 2) as f32 - 0.25 * tall * row as f32)
        })
        .collect();
    let (m, top) = ((0.09 * r.width()).max(8.0), r.top() + (0.07 * r.height()).max(8.0));
    let mut h = House { wall: Wall::Claps, r, spots, tall, sun: Handle { x: None, y: None, rest: r.center() } };
    let (level, pan) = h.mix();
    h.sun = Handle { x: Some((pan, r.left() + m, r.right() - m)), y: Some((level, ground - 0.06 * r.height(), top)), rest: r.center() };
    h
}

/// Room for the name under their feet.
fn name_height(r: Rect) -> f32 {
    if r.height() < 92.0 { 0.05 * r.height() } else { (0.115 * r.height()).clamp(18.0, 62.0) }
}

/// What the picture remembers between frames.
#[derive(Clone, Copy)]
struct Memory {
    horns: [f32; SEATS],
    drums: [f32; PIECES],
    keys: [f32; SEATS],
    step: f32,
}

impl Default for Memory {
    fn default() -> Self {
        Self { horns: [0.0; SEATS], drums: [0.0; PIECES], keys: [58.0; SEATS], step: 0.0 }
    }
}

/// Loudness as the eye wants it: 0 … 1 from a whisper to the full band.
fn sight(pa: f32, full: f32) -> f32 {
    (1.0 + (pa / full).max(1e-6).log10() * 20.0 / 34.0).clamp(0.0, 1.0)
}

/// Draw it and answer the hand. Returns whether anything in it moves.
pub fn picture(ui: &mut Ui, ctx: &Ctx, k: Look, a: Rect) -> bool {
    let g = k.g;
    let sh = &ctx.params().ui;
    let id = egui::Id::new("secondbrass-picture");
    let mut m: Memory = ui.ctx().data(|d| d.get_temp(id)).unwrap_or_default();
    let dt = ui.input(|i| i.stable_dt).min(0.1);
    let fall = (-dt / 0.16).exp();
    for s in 0..SEATS {
        m.horns[s] = (m.horns[s] * fall).max(sight(take_f32(&sh.horns[s]), 14.0));
        let key = load_f32(&sh.notes[s]);
        if key > 0.0 {
            m.keys[s] += (1.0 - (-dt / 0.05).exp()) * (key - m.keys[s]);
        }
    }
    for p in 0..PIECES {
        m.drums[p] = (m.drums[p] * (-dt / 0.10).exp()).max(sight(take_f32(&sh.drums[p]), [8.0, 18.0, 9.0, 4.0, 24.0, 24.0][p]));
    }
    let busy = m.horns.iter().chain(&m.drums).fold(0.0f32, |a, b| a.max(*b));
    let moves = busy > 0.01;
    if moves {
        m.step = (m.step + dt * 1.15 * TAU).rem_euclid(2.0 * TAU);
    }
    ui.ctx().data_mut(|d| d.insert_temp(id, m));

    for (n, h) in houses(a).iter().enumerate() {
        let i = h.wall as usize;
        let (level, pan) = h.mix();
        let (crew, most) = h.crew();
        let out = (ctx.get_param(crew) * most as f32).round() as usize;
        // The people first: the disc is laid over them and wins the click.
        let mut hover = None;
        for s in 0..h.spots.len() {
            let resp = ui.interact(h.touch(s), ui.id().with(("somebody", i, s)), Sense::click());
            if resp.hovered() {
                hover = Some(s);
            }
            if resp.clicked() {
                let next = if s < out { out - 1 } else { out + 1 };
                ctx.automate(crew, next as f64 / most as f64);
            }
        }
        let c = h.sun.pos(ctx);
        let size = (0.075 * h.r.height()).clamp(8.5, 52.0);
        let sun = ui.interact(around(c, 2.6 * size, 2.6 * size), ui.id().with(("sun", i)), Sense::click_and_drag());
        h.sun.follow(ui, ctx, &sun);
        let star = h.star().map(|st| {
            let r = ui.interact(around(st.pos(ctx), 2.4 * size, 2.4 * size), ui.id().with("star"), Sense::click_and_drag());
            st.follow(ui, ctx, &r);
            (st, r)
        });

        let pt = ui.painter();
        let wall = g.wall[i];
        sheet(pt, h.r, 200 + n as u32, wall);
        front(pt, h, i as u32, g);
        let pt = &pt.with_clip_rect(h.r.expand(1.0));
        let held = sun.hovered() || sun.dragged();
        // On a small wall a small dot.
        let grip = (0.070 * size).max(0.6);
        disc(pt, c, size * if held { 1.12 } else { 1.0 }, 300 + i as u32, g.sun[i]);
        let hole = mix(wall, if wall.r() as u32 + wall.g() as u32 + wall.b() as u32 > 330 { Color32::BLACK } else { Color32::WHITE }, 0.13);
        // Those at the back first.
        for (s, foot) in h.spots.iter().enumerate().rev().filter(|_| h.wall == Wall::Claps).chain(h.spots.iter().enumerate().filter(|_| h.wall != Wall::Claps)) {
            let here = s < out;
            let seat = match h.wall {
                Wall::Trumpets => Some(s),
                Wall::Trombones => Some(TRUMPETS + s),
                Wall::Tenor => Some(TENOR),
                Wall::Sousaphone => Some(SOUSA),
                _ => None,
            };
            let loud = if here { seat.map_or(0.0, |s| m.horns[s]) } else { 0.0 };
            let f = Figure {
                pt,
                foot: *foot,
                h: h.tall * if hover == Some(s) { 1.03 } else { 1.0 },
                sway: if moves { (m.step + 0.9 * s as f32 + 1.7 * i as f32).sin() * busy.min(1.0) } else { 0.35 * (hash((7 * i + s) as u32) * 2.0 - 1.0) },
                loud,
                body: if here { g.body } else { hole },
                brass: if here { g.brass[i] } else { hole },
                shade: if here { mix(g.brass[i], g.body, 0.55) } else { mix(hole, wall, 0.5) },
                leaf: g.leaf[i],
                here,
                seed: (17 * i + s) as u32,
            };
            match h.wall {
                Wall::Trumpets => f.trumpet(),
                Wall::Trombones => f.trombone(m.keys[TRUMPETS + s]),
                Wall::Tenor => f.tenor(),
                Wall::Sousaphone => f.sousaphone(k),
                Wall::Snare => f.snare(m.drums[1], g),
                Wall::Bass => f.bass(m.drums[0], m.drums[2], g),
                Wall::Claps => f.clap(m.drums[4 + s % 2], s, g),
            }
        }
        if let Some((st, r)) = &star {
            let hot = r.hovered() || r.dragged();
            let q = 0.80 * size * if hot { 1.15 } else { 1.0 };
            burst(pt, st.pos(ctx), 8, 0.48 * q, |j| q * (0.90 + 0.25 * hash(j as u32 + 3)), 0.2, g.leaf[i]);
            dot(pt, Look { s: 0.8 * grip, ..k }, st.pos(ctx), g.hot, hot);
        }
        dot(pt, Look { s: grip, ..k }, c, if near(g.sun[i], g.hot) { g.page } else { g.hot }, held);
        // The name, or what the hand is on.
        let room = h.r.width() - 10.0;
        let y = 0.5 * name_height(h.r);
        if h.r.height() >= 92.0 {
            let at = pos2(h.r.center().x, h.r.bottom() - y - 1.0);
            let size = (1.45 * y / k.s).min(21.0f32.max(0.052 * h.r.height() / k.s));
            if held {
                text(pt, k, at, Align2::CENTER_CENTER, &format!("{}   {}", ctx.format_param(level), ctx.format_param(pan)), k.brush(size * 0.95), g.sign[i], room);
            } else if star.as_ref().is_some_and(|(_, r)| r.hovered() || r.dragged()) {
                text(pt, k, at, Align2::CENTER_CENTER, &format!("Cymbal  {}", ctx.format_param(P::LvCymbal)), k.brush(size * 0.95), g.sign[i], room);
            } else {
                title(pt, k, at, Align2::CENTER_CENTER, h.name(), size, g.sign[i], room);
            }
        }
    }
    moves
}

/// What makes a wall a house: shutters and a door, a shade away from the
/// paint, and the wooden lace under the roof.
fn front(pt: &Painter, h: &House, seed: u32, g: &Paper) {
    let r = h.r;
    if r.height() < 110.0 {
        return;
    }
    let wall = g.wall[h.wall as usize];
    let dark = wall.r() as u32 + wall.g() as u32 + wall.b() as u32 > 330;
    let shade = mix(wall, if dark { Color32::BLACK } else { Color32::WHITE }, 0.065);
    let (top, floor) = (r.top() + 0.17 * r.height(), h.sun.y.map_or(r.bottom(), |y| y.1) + 0.06 * r.height());
    let n = (r.width() / (0.50 * (floor - top))).round().clamp(1.0, 6.0) as usize;
    let each = r.width() / n as f32;
    for i in 0..n {
        let c = r.left() + (i as f32 + 0.5) * each;
        let w = 0.30 * each.min(0.62 * (floor - top));
        // Every other one is a door, down to the step.
        let foot = if i % 2 == (seed as usize) % 2 { floor } else { lerp(top, floor, 0.60) };
        for s in [-1.0, 1.0] {
            let leaf = Rect::from_x_y_ranges(c + s * 0.54 * w - 0.48 * w..=c + s * 0.54 * w + 0.48 * w, top..=foot);
            sheet(pt, leaf, 500 + 10 * seed + 2 * i as u32 + u32::from(s > 0.0), shade);
        }
        sheet(pt, Rect::from_x_y_ranges(c - 1.02 * w..=c + 1.02 * w, top - 0.075 * r.height()..=top - 0.022 * r.height()), 560 + 10 * seed + i as u32, shade);
    }
    // The lace.
    let step = (0.034 * r.height()).clamp(7.0, 20.0);
    let n = (r.width() / step).round().max(2.0) as usize;
    let step = r.width() / n as f32;
    // From above the cut edge of the wall, so that nothing shows over it.
    let (over, y) = (r.top() - 6.0, r.top() + 1.0);
    let mut edge = vec![pos2(r.left() - 3.0, over)];
    let mut line = vec![pos2(r.left() - 3.0, y + 0.25 * step)];
    for i in 0..n {
        let x = r.left() + i as f32 * step;
        for (u, v) in [(0.18, 0.55), (0.5, 1.05 + 0.35 * hash(seed * 50 + i as u32)), (0.82, 0.55), (1.0, 0.25)] {
            edge.push(pos2(x + u * step, over));
            line.push(pos2(x + u * step, y + v * step));
        }
    }
    edge.push(pos2(r.right() + 4.0, over));
    line.push(pos2(r.right() + 4.0, y + 0.25 * step));
    ribbon(&pt.with_clip_rect(r.expand2(vec2(4.0, 7.0))), &edge, &line, g.page);
}

/// Somebody, in units of their own height, feet at the origin.
struct Figure<'a> {
    pt: &'a Painter,
    foot: Pos2,
    h: f32,
    /// −1 … 1, from one leg to the other.
    sway: f32,
    loud: f32,
    body: Color32,
    brass: Color32,
    shade: Color32,
    leaf: Color32,
    here: bool,
    seed: u32,
}

impl Figure<'_> {
    fn at(&self, x: f32, y: f32) -> Pos2 {
        self.foot + vec2(x * self.h, -y * self.h)
    }

    fn cut(&self, p: &[(f32, f32)], n: usize, wide: impl Fn(f32) -> f32, col: Color32) {
        let pts: Vec<Pos2> = p.iter().map(|(x, y)| self.at(*x, *y)).collect();
        limb(self.pt, &if n > 0 { bend(&pts, n) } else { pts }, |u| wide(u) * self.h, col);
    }

    /// Legs, trunk, head and the band's cap. Returns the middle of the head.
    fn stand(&self) -> (f32, f32) {
        let head = self.stand_bare(self.body);
        let c = self.body;
        self.cut(&[(head.0 - 0.060, head.1 + 0.050), (head.0 + 0.045, head.1 + 0.056)], 0, |_| 0.052, c);
        self.cut(&[(head.0 + 0.020, head.1 + 0.026), (head.0 + 0.105, head.1 + 0.018)], 0, |_| 0.017, c);
        head
    }

    /// The same without the cap, in a shirt.
    fn stand_bare(&self, shirt: Color32) -> (f32, f32) {
        let s = self.sway;
        let up = 0.05 * s.abs();
        let hip = (0.035 * s, 0.47);
        let c = self.body;
        // One knee up, then the other.
        let (l, r) = (0.10 * (-s).max(0.0), 0.10 * s.max(0.0));
        self.cut(&[hip, (-0.075 - 0.02 * s, 0.25 + 0.4 * l), (-0.085 - 0.3 * l, 0.03 + l)], 10, |u| 0.105 - 0.050 * u, c);
        self.cut(&[hip, (0.085 - 0.02 * s, 0.25 + 0.4 * r), (0.085 + 0.3 * r, 0.03 + r)], 10, |u| 0.105 - 0.050 * u, c);
        self.cut(&[(-0.095 - 0.3 * l, 0.022 + l), (-0.030 - 0.3 * l, 0.018 + l)], 0, |_| 0.040, c);
        self.cut(&[(0.075 + 0.3 * r, 0.022 + r), (0.140 + 0.3 * r, 0.018 + r)], 0, |_| 0.040, c);
        let neck = (0.015 * s, 0.790 + 0.2 * up);
        self.cut(&[hip, (0.03 * s, 0.62), neck], 10, |u| 0.150 + 0.050 * (PI * u).sin() - 0.055 * u * u, shirt);
        let head = (neck.0 + 0.012, neck.1 + 0.082);
        self.pt.circle_filled(self.at(head.0, head.1), 0.058 * self.h, c);
        head
    }

    fn arm(&self, from: (f32, f32), elbow: (f32, f32), hand: (f32, f32)) {
        self.cut(&[from, elbow, hand], 8, |u| 0.056 - 0.018 * u, self.body);
    }

    /// Sound leaves a bell at `p` towards `dir`.
    fn sound(&self, p: Pos2, dir: Vec2, more: f32) {
        if self.here && self.loud > 0.04 {
            let long = more * self.h * (0.16 + 0.42 * self.loud);
            frond(self.pt, p + dir * 0.03 * self.h, dir * long, 0.36 * self.h * (0.6 + 0.5 * self.loud), 4, self.loud * 1.1, self.seed, self.leaf);
        }
    }

    /// A tube from `a` to a bell of radius `r` at `b`, cut off straight.
    fn flare(&self, a: Pos2, b: Pos2, thin: f32, r: f32) {
        let d = (b - a).normalized();
        let n = vec2(-d.y, d.x);
        // The last third opens, the last tenth in a hurry.
        let half = |u: f32| self.h * (0.5 * thin + (r - 0.5 * thin) * (0.22 * u.powi(3) + 0.78 * u.powi(14)));
        let side = |s: f32| {
            curve(26, |u| {
                let u = 1.0 - (1.0 - u).powi(2);
                between(a, b, u) + n * s * half(u)
            })
        };
        ribbon(self.pt, &side(-1.0), &side(1.0), self.brass);
        limb(self.pt, &[b - n * r * self.h, b + n * r * self.h], |_| 0.014 * self.h, self.brass);
    }

    fn trumpet(&self) {
        let head = self.stand();
        let lift = 0.06 + 0.42 * self.loud;
        let d = vec2(lift.cos(), -lift.sin());
        let m = self.at(head.0 + 0.062, head.1 - 0.022);
        let hh = self.h;
        let b = m + d * 0.335 * hh;
        self.sound(b, d, 1.0);
        let n = vec2(-d.y, d.x);
        // The tube goes round once.
        let o = m + d * 0.155 * hh + n * 0.028 * hh;
        let ring = curve(20, |u| {
            let (s, c) = (TAU * u).sin_cos();
            o + d * (0.085 * hh * c) + n * (0.030 * hh * s)
        });
        limb(self.pt, &ring, |_| 0.017 * hh, self.brass);
        self.flare(m, b, 0.018, 0.066 * (1.0 + 0.25 * self.loud));
        let hand = |u: f32, v: f32| {
            let p = m + d * u * hh + n * v * hh - self.foot;
            (p.x / hh, -p.y / hh)
        };
        self.arm((0.05, 0.745), (0.14, 0.62), hand(0.155, 0.055));
        self.arm((-0.05, 0.745), (0.05, 0.60), hand(0.115, 0.060));
        for i in 0..3 {
            let p = o + d * (i as f32 - 1.0) * 0.026 * hh;
            limb(self.pt, &[p - n * 0.052 * hh, p + n * 0.030 * hh], |_| 0.017 * hh, self.shade);
        }
    }

    fn trombone(&self, key: f32) {
        let head = self.stand();
        let lift = -0.04 + 0.34 * self.loud;
        let d = vec2(lift.cos(), -lift.sin());
        let n = vec2(-d.y, d.x);
        let m = self.at(head.0 + 0.062, head.1 - 0.022);
        let hh = self.h;
        // Out as far as the note asks.
        let t = Mouth::of(Horn::Trombone);
        let out = (t.tube(t.resonance(key), hz(key), 1.0) / 2.2).clamp(0.0, 1.0);
        let end = m + d * (0.24 + 0.17 * out) * hh + n * 0.034 * hh;
        let b = m + d * 0.215 * hh - n * 0.058 * hh;
        self.sound(b, d, 0.85);
        // The bell section goes back past the ear.
        let back = m - d * 0.13 * hh;
        limb(self.pt, &curve(10, |u| back - n * 0.012 * hh + (0.046 * hh) * (-d * (PI * u).sin() - n * (PI * u).cos())), |_| 0.017 * hh, self.brass);
        self.flare(back - n * 0.058 * hh, b, 0.017, 0.082 * (1.0 + 0.22 * self.loud));
        for (v, w) in [(0.0, 0.015), (0.034, 0.015)] {
            limb(self.pt, &[m + n * v * hh - d * if v > 0.0 { 0.12 } else { 0.0 } * hh, end + n * (v - 0.034) * hh], |_| w * hh, self.brass);
        }
        limb(self.pt, &curve(8, |u| end - n * 0.017 * hh + 0.017 * hh * (d * (PI * u).sin() - n * (PI * u).cos())), |_| 0.017 * hh, self.brass);
        let to = |p: Pos2| {
            let p = p - self.foot;
            (p.x / hh, -p.y / hh)
        };
        self.arm((-0.04, 0.745), (0.03, 0.62), to(m + d * 0.03 * hh + n * 0.045 * hh));
        let hand = to(m + d * (0.10 + 0.17 * out) * hh + n * 0.045 * hh);
        self.arm((0.05, 0.745), (0.10 + 0.25 * hand.0, 0.60), hand);
    }

    fn tenor(&self) {
        let head = self.stand();
        let g = self.brass;
        let lean = 0.10 * self.loud;
        let q = |x: f32, y: f32| (head.0 + 0.06 + x + lean * (0.5 - y), head.1 - y);
        let mouth = q(0.0, 0.020);
        let bell = q(0.228, 0.268);
        let b = self.at(bell.0, bell.1);
        let dir = vec2(0.50, -0.87);
        self.sound(b, dir, 0.95);
        self.cut(&[mouth, q(0.045, 0.005), q(0.080, 0.050)], 8, |u| 0.014 + 0.010 * u, self.shade);
        self.cut(&[q(0.078, 0.045), q(0.082, 0.22), q(0.096, 0.385), q(0.140, 0.440), q(0.180, 0.400), q(0.198, 0.350)], 24, |u| 0.026 + 0.052 * u, g);
        // The bell, cut across.
        let (from, to) = (self.at(q(0.188, 0.385).0, q(0.188, 0.385).1), b);
        let d = (to - from).normalized();
        let n = vec2(-d.y, d.x);
        let half = |u: f32| self.h * (0.039 + (0.034 + 0.018 * self.loud) * u * u);
        let side = |s: f32| curve(10, |u| between(from, to, u) + n * s * half(u));
        ribbon(self.pt, &side(-1.0), &side(1.0), g);
        for i in 0..4 {
            let p = q(0.084 + 0.004 * i as f32, 0.15 + 0.062 * i as f32);
            self.pt.circle_filled(self.at(p.0, p.1), 0.013 * self.h, self.shade);
        }
        let (up, low) = (q(0.075, 0.170), q(0.080, 0.330));
        self.arm((0.05, 0.745), (0.13, 0.60), up);
        self.arm((-0.05, 0.745), (-0.03, 0.54), low);
    }

    fn sousaphone(&self, k: Look) {
        let f = Figure { h: 0.755 * self.h, ..*self };
        let r = 0.200 * (1.0 + 0.16 * f.loud);
        let bell = f.at(0.075, 1.155);
        if f.here && f.loud > 0.04 {
            for i in 0..5 {
                let a = PI * (0.08 + 0.21 * i as f32);
                let dir = vec2(a.cos(), -a.sin());
                let long = 0.34 * f.h * f.loud;
                frond(f.pt, bell + dir * 0.86 * r * f.h, dir * long, 0.22 * f.h, 3, f.loud * 1.1, f.seed + i, f.leaf);
            }
        }
        // Behind him: the way up.
        f.cut(&[(-0.20, 0.60), (-0.225, 0.82), (-0.14, 1.04), (0.05, 1.145)], 18, |u| 0.050 + 0.080 * u, f.brass);
        f.stand();
        // Round him.
        let ring = curve(34, |u| {
            let (s, c) = (TAU * (u * 0.94 + 0.28)).sin_cos();
            f.at(0.212 * c - 0.005, 0.600 + 0.225 * s)
        });
        limb(f.pt, &ring, |u| f.h * (0.046 + 0.018 * u), f.brass);
        f.arm((0.05, 0.745), (0.15, 0.60), (0.080, 0.545));
        f.arm((-0.05, 0.745), (-0.115, 0.60), (-0.045, 0.530));
        for i in 0..3 {
            f.cut(&[(-0.005 + 0.032 * i as f32, 0.500), (-0.005 + 0.032 * i as f32, 0.565)], 0, |_| 0.020, f.shade);
        }
        // Over him, with the name on it.
        disc(f.pt, bell, r * f.h, 400, f.brass);
        disc(f.pt, bell, 0.80 * r * f.h, 401, if f.here { mix(f.brass, Color32::WHITE, 0.28) } else { f.shade });
        disc(f.pt, bell, 0.33 * r * f.h, 402, if f.here { f.body } else { f.brass });
        if f.here && r * f.h > 26.0 {
            let size = 0.36 * r * f.h / k.s;
            text(f.pt, k, bell - vec2(0.0, 0.56 * r * f.h), Align2::CENTER_CENTER, "2nd", k.brush(size), f.body, 2.0 * r * f.h);
            text(f.pt, k, bell + vec2(0.0, 0.56 * r * f.h), Align2::CENTER_CENTER, "brass", k.brush(size), f.body, 2.0 * r * f.h);
        }
    }

    /// Hands over the head; one has a parasol, as somebody always does.
    fn clap(&self, hit: f32, s: usize, g: &Paper) {
        let lean = 0.020 * self.sway;
        let own = [self.brass, g.sign[0], self.leaf, g.sun[6]][(s + s / 4) % 4];
        let shirt = if self.here { own } else { self.body };
        let head = self.stand_bare(shirt);
        let gap = if self.here { 0.115 * (1.0 - hit).powi(2) + 0.012 } else { 0.05 };
        let (x, y) = (head.0 + lean, head.1 + 0.165 - 0.03 * hit);
        if s == 2 {
            // One hand for the parasol.
            let top = (x + 0.02, y + 0.115);
            self.cut(&[(x + 0.055, y - 0.10), top], 0, |_| 0.012, if self.here { g.sign[0] } else { self.shade });
            let c = self.at(top.0, top.1 - 0.035);
            let half = |r: f32, up: f32| curve(14, |u| c + self.h * vec2(-r * (PI * u).cos(), -up * (PI * u).sin()));
            ribbon(self.pt, &half(0.185, 0.125), &(0..=14).map(|i| c + self.h * vec2(-0.185 * (PI * i as f32 / 14.0).cos(), 0.018 * (5.0 * PI * i as f32 / 14.0).sin().abs())).collect::<Vec<_>>(), if self.here { self.leaf } else { self.brass });
            self.arm((0.05, 0.745), (0.115, 0.84), (x + 0.055, y - 0.085));
            self.arm((-0.05, 0.745), (-0.13, 0.82), (x - 0.10 - 0.3 * gap, y - 0.05));
            return;
        }
        if self.here && hit > 0.05 {
            burst(self.pt, self.at(x, y + 0.01), 7, 0.030 * self.h, |j| self.h * (0.045 + 0.075 * hit * (0.7 + 0.6 * hash(self.seed * 9 + j as u32))), 0.3 * self.sway, self.leaf);
        }
        self.arm((-0.05, 0.745), (-0.125, 0.86), (x - gap, y));
        self.arm((0.05, 0.745), (0.125, 0.86), (x + gap, y));
    }

    fn snare(&self, hit: f32, g: &Paper) {
        self.stand();
        let (top, w) = (0.485, 0.150);
        let (skin, shell) = if self.here { (g.sign[0], self.leaf) } else { (self.shade, self.brass) };
        if self.here && hit > 0.04 {
            for i in 0..5 {
                let a = PI * (0.14 + 0.18 * i as f32);
                let dir = vec2(a.cos(), -a.sin());
                let from = self.at(0.09, top + 0.02) + dir * 0.13 * self.h;
                limb(self.pt, &[from, from + dir * self.h * 0.16 * hit], |u| self.h * 0.030 * (1.0 - 0.7 * u), self.leaf);
            }
        }
        // The strap, the drum, two sticks.
        self.cut(&[(-0.05, 0.77), (0.09, top)], 0, |_| 0.018, shell);
        let r = Rect::from_two_pos(self.at(0.09 - w, top), self.at(0.09 + w, top - 0.135));
        sheet(self.pt, r, 210, shell);
        self.cut(&[(0.09 - w, top), (0.09 + w, top)], 0, |_| 0.036, skin);
        self.cut(&[(0.09 - w, top - 0.135), (0.09 + w, top - 0.135)], 0, |_| 0.022, skin);
        let up = 0.115 * (1.0 - hit) + 0.02;
        let stick = |hand: (f32, f32), tip: (f32, f32)| self.cut(&[hand, tip], 0, |u| 0.016 - 0.004 * u, if self.here { g.sign[0] } else { self.shade });
        stick((0.215, 0.565), (0.080, top + 0.025 + up));
        stick((-0.090, 0.555), (0.055, top + 0.025 + 0.5 * up));
        self.arm((0.05, 0.745), (0.185, 0.665), (0.220, 0.565));
        self.arm((-0.05, 0.745), (-0.135, 0.640), (-0.095, 0.555));
    }

    fn bass(&self, hit: f32, ting: f32, g: &Paper) {
        self.stand();
        let (o, r) = (self.at(0.02, 0.455), 0.235 * self.h);
        let (skin, shell) = if self.here { (g.sign[0], self.leaf) } else { (self.shade, self.brass) };
        disc(self.pt, o, r * 1.05, 220, shell);
        disc(self.pt, o, r * 0.92, 221, skin);
        // The head, and what a blow does to it.
        if self.here {
            burst(self.pt, o, 9, r * (0.20 + 0.14 * hit), |i| r * (0.34 + 0.46 * hit * (0.75 + 0.5 * hash(i as u32))), -PI / 2.0 + 0.2 * self.sway, g.hot);
        }
        // The cymbal on its rod.
        let y = 0.455 + 0.235 * 1.05 + 0.040;
        let tilt = 0.030 * ting * (1.0 + self.sway);
        if self.here && ting > 0.04 {
            for i in 0..5 {
                let a = PI * (0.16 + 0.17 * i as f32);
                let dir = vec2(a.cos(), -a.sin());
                let from = self.at(0.115, y) + dir * 0.10 * self.h;
                limb(self.pt, &[from, from + dir * self.h * 0.13 * ting], |u| self.h * 0.022 * (1.0 - 0.7 * u), self.brass);
            }
        }
        self.cut(&[(0.115, y - 0.05), (0.115, y)], 0, |_| 0.012, self.shade);
        self.cut(&[(0.005, y - tilt), (0.115, y + 0.004), (0.225, y + tilt)], 10, |u| 0.012 + 0.020 * (PI * u).sin().powi(3), self.brass);
        // A mallet at the head, a screwdriver on the bronze.
        let swing = 0.085 * (1.0 - hit);
        let tip = (-0.150 - swing, 0.520 + 0.3 * swing);
        self.cut(&[(-0.225, 0.640), tip], 0, |_| 0.017, self.shade);
        self.pt.circle_filled(self.at(tip.0, tip.1), 0.036 * self.h, if self.here { g.hot } else { self.shade });
        self.arm((-0.05, 0.745), (-0.185, 0.730), (-0.225, 0.640));
        let lift = 0.055 * (1.0 - ting);
        self.cut(&[(0.225, 0.815), (0.160, y + 0.018 + lift)], 0, |_| 0.012, self.shade);
        self.arm((0.05, 0.750), (0.170, 0.725), (0.232, 0.815));
    }
}
