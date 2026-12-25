//! The controls: one sheet of paper for each, and a shape laid on it that
//! shows what it does and what it is set to.
//!
//! Two rules hold for all of them. The red dot can be moved. And every name
//! can be dragged like a knob, up for more, whatever is laid out above it:
//! Shift for fine steps, a double click for the factory setting.

use super::Ctx;
use super::paint::*;
use super::plan::{CELL_H, Item, Kind};
use crate::params::SecondBrassParamsParamId as P;
use egui::{Align2, Color32, Painter, Pos2, Rect, Response, Sense, Ui, Vec2, pos2, vec2};
use std::f32::consts::{PI, TAU};
use truce::prelude::*;
use truce_core::editor::PluginContextReadF32;

// ---------------------------------------------------------------------------
// Parameters
// ---------------------------------------------------------------------------

pub fn enum_index(ctx: &Ctx, id: P, count: usize) -> usize {
    ((ctx.get_param(id) * (count - 1) as f32).round() as usize).min(count - 1)
}

pub fn set_enum(ctx: &Ctx, id: P, idx: usize, count: usize) {
    ctx.automate(id, idx as f64 / (count - 1) as f64);
}

pub fn default_norm(ctx: &Ctx, id: P) -> f64 {
    let raw: u32 = id.into();
    ctx.params().param_infos().into_iter().find(|i| i.id == raw).map_or(0.0, |i| i.range.normalize(i.default_plain))
}

fn same(a: P, b: P) -> bool {
    u32::from(a) == u32::from(b)
}

/// Controls that have no say as things are set.
pub fn asleep(ctx: &Ctx, id: P) -> bool {
    let is = |p: P| same(p, id);
    let on = |p: P| ctx.get_param(p) > 0.5;
    is(P::Split) && enum_index(ctx, P::Role, 7) != 0 || is(P::Octaves) && on(P::Voicing) || is(P::Channels) && on(P::Mpe) || (is(P::DrumTune) || is(P::Muffle) || is(P::Ring)) && !on(P::Drum) || (is(P::SnareTune) || is(P::Wires)) && !on(P::Snare)
}

/// How much of a drag counts, across and up: up is more everywhere, and to
/// the right as well where the shape grows that way.
const UP: Vec2 = vec2(0.35, 1.0);
const ACROSS: Vec2 = vec2(1.0, 1.0);

/// How far the pointer has moved. Taking hold needs a few points of travel
/// before it counts as a drag: they are not lost.
pub fn moved(ui: &Ui, resp: &Response) -> Vec2 {
    if resp.drag_started() { ui.input(|i| i.pointer.press_origin().zip(i.pointer.latest_pos())).map_or(Vec2::ZERO, |(a, b)| b - a) } else { resp.drag_delta() }
}

/// A drag edits `id`: 200 points from one end to the other.
fn drag_param(ui: &Ui, ctx: &Ctx, resp: &Response, id: P, along: Vec2) {
    let raw_id = resp.id.with("raw");
    if resp.drag_started() {
        ctx.begin_edit(id);
        ui.ctx().data_mut(|d| d.insert_temp(raw_id, ctx.get_param(id)));
    }
    if resp.dragged() {
        let full = if ui.input(|i| i.modifiers.shift) { 1200.0 } else { 200.0 };
        let raw: f32 = ui.ctx().data(|d| d.get_temp(raw_id)).unwrap_or_else(|| ctx.get_param(id));
        let d = moved(ui, resp);
        let raw = (raw + (d.x * along.x - d.y * along.y) / full).clamp(0.0, 1.0);
        ui.ctx().data_mut(|d| d.insert_temp(raw_id, raw));
        ctx.set_param(id, f64::from(raw));
    }
    if resp.drag_stopped() {
        ctx.end_edit(id);
    }
    if resp.double_clicked() {
        ctx.automate(id, default_norm(ctx, id));
    }
}

/// One notch of a selector per 24 points of drag.
fn drag_notches(ui: &Ui, ctx: &Ctx, resp: &Response, id: P, count: usize) {
    let acc_id = resp.id.with("acc");
    if resp.dragged() {
        let mut acc: f32 = ui.ctx().data(|d| d.get_temp(acc_id)).unwrap_or(0.0);
        let d = moved(ui, resp);
        acc += d.x + d.y;
        if acc.abs() > 24.0 {
            let cur = enum_index(ctx, id, count) as i32;
            set_enum(ctx, id, (cur + acc.signum() as i32).clamp(0, count as i32 - 1) as usize, count);
            acc = 0.0;
        }
        ui.ctx().data_mut(|d| d.insert_temp(acc_id, acc));
    }
    if resp.drag_stopped() {
        ui.ctx().data_mut(|d| d.insert_temp(acc_id, 0.0f32));
    }
}

/// Something that can be moved: what it sets across and what it sets up or
/// down, with the coordinate of either end of the range.
#[derive(Clone, Copy)]
pub struct Handle {
    pub x: Option<(P, f32, f32)>,
    pub y: Option<(P, f32, f32)>,
    /// Where it stays in a direction it does not move in.
    pub rest: Pos2,
}

impl Handle {
    pub fn pos(&self, ctx: &Ctx) -> Pos2 {
        let on = |v: Option<(P, f32, f32)>, rest: f32| v.map_or(rest, |(p, a, b)| lerp(a, b, ctx.get_param(p)));
        pos2(on(self.x, self.rest.x), on(self.y, self.rest.y))
    }
    pub fn ids(&self) -> impl Iterator<Item = P> + use<> {
        [self.x, self.y].into_iter().flatten().map(|(p, ..)| p)
    }

    /// Follow the pointer of `resp`, relative to where it was taken hold of.
    pub fn follow(&self, ui: &Ui, ctx: &Ctx, resp: &Response) {
        let held = resp.id.with("held");
        let get = |v: Option<(P, f32, f32)>| v.map_or(0.0, |(p, ..)| ctx.get_param(p));
        if resp.drag_started() {
            self.ids().for_each(|p| ctx.begin_edit(p));
            ui.ctx().data_mut(|d| d.insert_temp(held, (get(self.x), get(self.y))));
        }
        if resp.dragged() {
            let (mut x, mut y): (f32, f32) = ui.ctx().data(|d| d.get_temp(held)).unwrap_or((get(self.x), get(self.y)));
            let fine = if ui.input(|i| i.modifiers.shift) { 6.0 } else { 1.0 };
            let d = moved(ui, resp) / fine;
            for (v, raw, d) in [(self.x, &mut x, d.x), (self.y, &mut y, d.y)] {
                if let Some((p, a, b)) = v {
                    *raw = (*raw + d / (b - a)).clamp(0.0, 1.0);
                    ctx.set_param(p, f64::from(*raw));
                }
            }
            ui.ctx().data_mut(|d| d.insert_temp(held, (x, y)));
        }
        if resp.drag_stopped() {
            self.ids().for_each(|p| ctx.end_edit(p));
        }
        if resp.double_clicked() {
            self.ids().for_each(|p| ctx.automate(p, default_norm(ctx, p)));
        }
    }
}

// ---------------------------------------------------------------------------
// Cells
// ---------------------------------------------------------------------------

/// The papers of one control, faded if it has no say at the moment.
#[derive(Clone, Copy)]
struct Tint {
    sheet: Color32,
    cut: Color32,
    /// A second colour on the sheet, a step from it.
    shade: Color32,
    dot: Color32,
    hot: bool,
    off: bool,
}

/// The sheet and the cut of the `n`th control of a group.
fn tint(k: Look, n: usize, hot: bool, off: bool) -> Tint {
    let g = k.g;
    if off {
        return Tint { sheet: g.hole, cut: mix(g.hole, g.faint, 0.7), shade: mix(g.hole, g.faint, 0.35), dot: g.faint, hot: false, off };
    }
    let (sheet, cut) = (g.sheet[n % 5], g.cut[n % 5]);
    // The dot has to be seen on the sheet and on what lies on it: red if it
    // can be.
    let far = |a: Color32, b: Color32| (0..3).map(|i| (i32::from(a[i]) - i32::from(b[i])).abs()).sum::<i32>();
    let seen = |c: Color32| far(c, sheet).min(far(c, cut));
    let dot = [g.hot, g.ink, g.page, g.sun[0], g.cut[0]].into_iter().find(|c| seen(*c) >= 150).unwrap_or(g.hot);
    Tint { sheet, cut, shade: mix(sheet, if sheet.r() as u32 + sheet.g() as u32 + sheet.b() as u32 > 380 { Color32::BLACK } else { Color32::WHITE }, 0.20), dot, hot, off }
}

const CAPTION: f32 = 32.0;

/// Name over value, centred.
fn caption(pt: &Painter, k: Look, r: Rect, name: &str, value: &str, t: Tint) {
    let g = k.g;
    let (a, b) = if t.off { (g.faint, g.faint) } else { (if t.hot { g.ink } else { g.dim }, g.ink) };
    let room = r.width() - 2.0;
    let v = text(pt, k, pos2(r.center().x, r.bottom() + 1.0), Align2::CENTER_BOTTOM, value, fit(pt, value, k.brush(14.5), room), b, room);
    text(pt, k, pos2(r.center().x, v.top() + 3.5), Align2::CENTER_BOTTOM, name, fit(pt, name, k.brush(14.5), room), a, room);
}

/// Sheet and caption of a cell. In a cell much taller than it needs they
/// stay together in the middle.
pub fn split(k: Look, cell: Rect) -> (Rect, Rect) {
    let cell = around(cell.center(), cell.width(), cell.height().min(1.3 * CELL_H * k.s));
    let h = (CAPTION * k.s).max(28.0).min(0.5 * cell.height());
    let y = cell.bottom() - h;
    (Rect::from_min_max(cell.min + vec2(3.0, 2.0), pos2(cell.right() - 3.0, y - 1.0)), Rect::from_min_max(pos2(cell.left(), y), cell.max))
}

pub fn control(ui: &mut Ui, ctx: &Ctx, k: Look, it: &Item, cell: Rect, n: usize) {
    let key = ui.id().with(("control", u32::from(it.ids[0].0)));
    let (d, cap) = split(k, cell);
    match it.kind {
        Kind::Wave => wave(ui, ctx, k, it, d, cap, n, key),
        Kind::Pages => pages(ui, ctx, k, it, cell, n, key),
        Kind::Either => either(ui, ctx, k, it, cell, n, key),
        Kind::Pair | Kind::Stripes | Kind::Hand => switch(ui, ctx, k, it, cell, n, key),
        _ => {
            let (id, name) = it.ids[0];
            let resp = ui.interact(cell, key, Sense::click_and_drag());
            let along = if matches!(it.kind, Kind::Cut | Kind::Shock | Kind::Falling | Kind::Overlap) { ACROSS } else { UP };
            drag_param(ui, ctx, &resp, id, along);
            let t = tint(k, n, resp.hovered() || resp.dragged(), asleep(ctx, id));
            let pt = ui.painter();
            sheet(pt, d, 100 + u32::from(id), t.sheet);
            draw(&pt.with_clip_rect(d.expand(2.0)), k, it.kind, d.shrink(3.0), ctx.get_param(id), t);
            caption(pt, k, cap, name, &ctx.format_param(id), t);
        }
    }
}

/// What can be taken hold of.
pub fn dot(pt: &Painter, k: Look, c: Pos2, col: Color32, hot: bool) {
    let r = (4.8 * k.s).clamp(3.0, 14.0) * if hot { 1.25 } else { 1.0 };
    disc(pt, c, r, 7, col);
}

fn ease(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * u * (10.0 - 15.0 * u + 6.0 * u * u)
}

/// The shapes with a single value.
fn draw(pt: &Painter, k: Look, kind: Kind, d: Rect, v: f32, t: Tint) {
    let (c, w, h) = (d.center(), d.width(), d.height());
    let m = w.min(h);
    let ball = |p: Pos2| dot(pt, k, p, t.dot, t.hot);
    let thick = 0.13 * m;
    match kind {
        Kind::Burst => {
            let r = |i: usize| m * (0.24 + (0.10 + 0.20 * v) * (0.80 + 0.35 * hash(i as u32 * 3 + 1)));
            burst(pt, c, 11, 0.21 * m, r, -PI / 2.0, t.cut);
            ball(c - vec2(0.0, r(0) - 3.0));
        }
        Kind::Tongue => {
            // From a pebble to a wedge.
            let s = ease(v);
            let rim = (0..40)
                .map(|i| {
                    let a = TAU * i as f32 / 40.0;
                    let round = vec2(a.cos(), a.sin()) * 0.30 * m;
                    let q = (a / PI).rem_euclid(2.0);
                    let q = if q > 1.0 { 2.0 - q } else { q };
                    let wedge = vec2(0.42 - 0.84 * q, a.sin().signum() * 0.30 * q.powf(0.8) * f32::from(q < 0.999)) * m;
                    c + round + (wedge - round) * s
                })
                .collect();
            blob(pt, c - vec2(0.05 * m, 0.0), rim, t.cut);
            ball(c + vec2(lerp(0.30, 0.42, s) * m - 3.0, 0.0));
        }
        Kind::Smear => {
            let (l, r) = (d.left() + 0.10 * w, d.right() - 0.10 * w);
            let (lo, hi) = (c.y + 0.26 * h, c.y - 0.26 * h);
            let wide = 0.05 + 0.95 * v;
            let at = |u: f32| {
                let q = ((u - 0.5) / wide + 0.5).clamp(0.0, 1.0);
                pos2(lerp(l, r, u), lerp(lo, hi, q * q * (3.0 - 2.0 * q)))
            };
            limb(pt, &curve(48, at), |_| thick, t.cut);
            ball(at((0.5 + 0.5 * wide).min(0.97)));
        }
        Kind::Dip => {
            let y = d.top() + 0.26 * h;
            let deep = v * 0.56 * h;
            let (l, r) = (d.left() + 0.12 * w, d.right() - 0.08 * w);
            let at = |u: f32| pos2(lerp(l, r, u), y + deep * (1.0 - (1.9 * u).min(1.0)).powi(2));
            limb(pt, &curve(24, at), |u| thick * (0.75 + 0.5 * u), t.cut);
            ball(at(0.0));
        }
        Kind::Falling => {
            let y = d.top() + 0.22 * h;
            let (l, r) = (d.left() + 0.10 * w, d.right() - 0.14 * w);
            let deep = v * 0.58 * h;
            let at = |u: f32| pos2(lerp(l, r, u), y + deep * ((u - 0.35).max(0.0) / 0.65).powf(1.6));
            limb(pt, &curve(24, at), |u| thick * (1.25 - 0.75 * u), t.cut);
            for (u, s) in [(0.62, 1.0f32), (0.80, -1.0)] {
                let p = at(u);
                limb(pt, &[p, p + vec2(-0.10 * m * s, 0.20 * m * v)], |q| 0.6 * thick * (1.0 - 0.5 * q), t.cut);
            }
            ball(at(1.0));
        }
        Kind::Teeth => {
            // A mouth, and what is in it.
            let n = 5;
            let (l, r) = (d.left() + 0.06 * w, d.right() - 0.06 * w);
            let long = (0.07 + 0.36 * v) * h;
            let step = (r - l) / n as f32;
            for i in 0..n {
                let x = l + step * i as f32;
                let q = 0.85 + 0.3 * hash(i as u32 + 5);
                let (top, bottom) = (d.top() + 0.06 * h, d.bottom() - 0.06 * h);
                blob(pt, pos2(x + 0.5 * step, top + 0.3 * long), vec![pos2(x, top), pos2(x + step, top), pos2(x + 0.55 * step, top + long * q)], t.cut);
                if i + 1 < n {
                    blob(pt, pos2(x + step, bottom - 0.3 * long), vec![pos2(x + 0.5 * step, bottom), pos2(x + 1.5 * step, bottom), pos2(x + 1.05 * step, bottom - long * (1.9 - q))], t.cut);
                }
            }
            ball(c + vec2(0.0, 0.42 * h * (0.5 - v)));
        }
        Kind::Swell => {
            // Hit, drop, grow; or none of it.
            let bump = |u: f32, c: f32, w: f32| (-((u - c) / w).powi(2)).exp();
            let half = |u: f32| h * (0.13 + v * (0.20 * bump(u, 0.04, 0.09) - 0.085 * bump(u, 0.36, 0.17) + 0.27 * ease((u - 0.45) / 0.55)));
            let x = |u: f32| lerp(d.left() + 0.08 * w, d.right() - 0.08 * w, u);
            let edge = |s: f32| curve(36, |u| pos2(x(u), c.y + s * half(u)));
            ribbon(pt, &edge(-1.0), &edge(1.0), t.cut);
            ball(pos2(x(0.36), c.y));
        }
        Kind::Scatter => {
            let q = 0.20 * m;
            for i in 0..6u32 {
                let home = c + vec2((i % 3) as f32 - 1.0, (i / 3) as f32 - 0.5) * 0.29 * vec2(w, h).min(vec2(1.4 * m, 1.4 * m));
                let off = vec2(hash(i * 5 + 1) - 0.5, hash(i * 5 + 2) - 0.5) * 0.42 * m * v;
                let turn = (hash(i * 5 + 3) - 0.5) * 2.4 * v;
                let p = home + off;
                let corner = |a: f32| p + 0.70 * q * vec2((a + turn).cos(), (a + turn).sin());
                blob(pt, p, (0..4).map(|j| corner(PI / 4.0 + PI / 2.0 * j as f32)).collect(), if i % 3 == 1 { t.shade } else { t.cut });
                if i == 4 {
                    ball(p);
                }
            }
        }
        Kind::Puff => {
            for (i, (x, y, r)) in [(-0.17f32, 0.05f32, 0.15f32), (0.02, -0.06, 0.20), (0.20, 0.06, 0.14)].into_iter().enumerate() {
                disc(pt, c + vec2(x, y) * m, r * m * (0.55 + 0.45 * v), i as u32 + 3, t.cut);
            }
            for i in 0..14u32 {
                if hash(i * 3 + 11) < v * 1.05 {
                    let a = TAU * i as f32 / 14.0 + hash(i);
                    disc(pt, c + vec2(1.25 * a.cos(), a.sin()) * m * (0.33 + 0.12 * hash(i + 40)), (0.018 + 0.030 * hash(i + 9)) * m, i, t.cut);
                }
            }
            ball(c + vec2(0.02, -0.06) * m);
        }
        Kind::Shock => {
            // Twice as built, and the front stands upright.
            let lean = 0.155 * w * v * 2.0;
            let edge = |u: f32| {
                let s = (TAU * 1.5 * u).sin();
                pos2(lerp(d.left(), d.right(), u) + lean * s * 0.62, c.y - 0.27 * h * s)
            };
            let mut top = curve(60, edge);
            top.iter_mut().for_each(|p| p.x = p.x.clamp(d.left(), d.right()));
            let floor: Vec<Pos2> = top.iter().map(|p| pos2(p.x, d.bottom())).collect();
            ribbon(pt, &top, &floor, t.cut);
            ball(edge(1.0 / 6.0));
        }
        Kind::Bell => {
            let turn = v * PI / 2.0;
            let r = 0.36 * m;
            let (rx, long) = ((r * turn.cos()).max(0.14 * r), 0.62 * m * turn.sin());
            let o = c + vec2(0.30 * long, 0.0);
            let side = |s: f32| curve(16, |u| o + vec2(-long * u, s * r * (1.0 - u).powf(2.6).max(0.13)));
            if long > 2.0 {
                ribbon(pt, &side(-1.0), &side(1.0), t.cut);
            }
            let oval = |f: f32| (0..30).map(|i| TAU * i as f32 / 30.0).map(|a| o + f * vec2(rx * a.cos(), r * a.sin())).collect::<Vec<_>>();
            blob(pt, o, oval(1.0), t.cut);
            blob(pt, o, oval(0.62), t.shade);
            ball(o);
        }
        Kind::Fork => {
            let half = 0.17 * m;
            let (top, bottom) = (d.top() + 0.08 * h, d.bottom() - 0.05 * h);
            let mid = lerp(top, bottom, 0.60);
            let mut u = vec![pos2(c.x - half, top)];
            u.extend(curve(12, |s| pos2(c.x, mid) + half * vec2(-(PI * s).cos(), (PI * s).sin())));
            u.push(pos2(c.x + half, top));
            limb(pt, &u, |_| 0.8 * thick, t.cut);
            limb(pt, &[pos2(c.x, mid + half), pos2(c.x, bottom)], |_| 0.8 * thick, t.cut);
            // 440 has a mark of its own.
            let y = |v: f32| lerp(mid + 0.5 * half, top + 3.0, v);
            let concert = y((440.0 - 415.0) / (466.0 - 415.0));
            for s in [-1.0, 1.0] {
                limb(pt, &[pos2(c.x + s * (half + 0.10 * m), concert), pos2(c.x + s * (half + 0.18 * m), concert)], |_| 2.4, t.cut);
            }
            ball(pos2(c.x + half, y(v)));
        }
        Kind::Drum => {
            let r = lerp(0.47, 0.25, v) * m;
            disc(pt, c, r, 21, t.cut);
            disc(pt, c, 0.80 * r, 22, t.shade);
            ball(c + vec2(0.0, -r));
        }
        Kind::Pillow => {
            let r = 0.42 * m;
            disc(pt, c, r, 23, t.cut);
            // The pillow fills it from below.
            let y = lerp(c.y + r, c.y - 0.62 * r, v);
            let half = |y: f32| (r * r - (y - c.y).powi(2)).max(0.0).sqrt();
            if v > 0.02 {
                let side = |s: f32| {
                    curve(20, |u| {
                        let yy = lerp(y, c.y + r, u);
                        pos2(c.x + s * half(yy) * 0.97, yy)
                    })
                };
                ribbon(pt, &side(-1.0), &side(1.0), t.shade);
            }
            ball(pos2(c.x, y));
        }
        Kind::Snare => {
            // Seen from the side: tight drums are small ones.
            let q = lerp(0.46, 0.34, v);
            let (hw, hh) = (q * w.min(1.5 * h), 0.62 * q * m);
            sheet(pt, Rect::from_center_size(c, vec2(2.0 * hw, 2.0 * hh)), 31, t.cut);
            for s in [-1.0, 1.0] {
                limb(pt, &[c + vec2(-hw * 1.06, s * hh), c + vec2(hw * 1.06, s * hh)], |_| 0.65 * thick, t.shade);
            }
            for i in 0..4 {
                let x = lerp(-0.72, 0.72, i as f32 / 3.0) * hw;
                limb(pt, &[c + vec2(x, -0.62 * hh), c + vec2(x, 0.62 * hh)], |_| 2.2, t.shade);
            }
            ball(c + vec2(0.0, -hh));
        }
        Kind::Wires => {
            let n = 6;
            let (l, r) = (d.left() + 0.08 * w, d.right() - 0.08 * w);
            for i in 0..n {
                let y = lerp(d.top() + 0.13 * h, d.bottom() - 0.13 * h, i as f32 / (n - 1) as f32);
                let loose = 0.060 * h * (1.0 - v).powf(1.4);
                let ph = 6.0 * hash(i as u32 + 60);
                limb(pt, &curve(36, |u| pos2(lerp(l, r, u), y + loose * (TAU * 2.6 * u + ph).sin())), |_| 0.034 * m + 1.0, t.cut);
            }
            ball(pos2(lerp(l, r, 0.5), lerp(d.bottom() - 0.13 * h, d.top() + 0.13 * h, v)));
        }
        Kind::Cymbal => {
            let o = pos2(c.x, d.bottom() - 0.20 * h);
            let rings = 1.0 + 4.0 * v;
            for i in 1..=5 {
                let lit = (rings - i as f32 + 1.0).clamp(0.0, 1.0);
                if lit > 0.05 {
                    let r = (0.14 + 0.125 * i as f32) * h;
                    limb(pt, &curve(20, |u| o + vec2(-1.25 * r * (PI * u).cos(), -r * (PI * (0.10 + 0.80 * u)).sin())), |u| 0.05 * h * lit * (PI * (0.12 + 0.76 * u)).sin(), t.shade);
                }
            }
            let plate = |s: f32| curve(20, |u| o + vec2((2.0 * u - 1.0) * 0.42 * w, s * 0.055 * h * (PI * u).sin() - 0.13 * h * (-((u - 0.5) / 0.10).powi(2)).exp() * f32::from(s < 0.0)));
            ribbon(pt, &plate(-1.0), &plate(1.0), t.cut);
            ball(o - vec2(0.0, (0.14 + 0.125 * rings) * h * 0.95));
        }
        Kind::Arches => {
            let foot = d.bottom() - 0.03 * h;
            let n = 4;
            let lit = 1.0 + (n - 1) as f32 * v;
            for i in (0..n).rev() {
                let q = (lit - i as f32).clamp(0.0, 1.0);
                if q <= 0.02 {
                    continue;
                }
                let r = (0.13 + 0.115 * (i as f32 - 1.0 + q)) * w.min(1.15 * h);
                let tall = r * 1.05;
                let side = |s: f32| {
                    let mut p = vec![pos2(c.x + s * r, foot)];
                    p.extend(curve(12, |u| pos2(c.x + s * r * (0.5 * PI * u).cos(), foot - tall - r * (0.5 * PI * u).sin())));
                    p
                };
                ribbon(pt, &side(-1.0), &side(1.0), if i % 2 == 0 { t.cut } else { t.shade });
            }
            let r = (0.13 + 0.115 * (lit - 1.0)) * w.min(1.15 * h);
            ball(pos2(c.x, foot - 2.05 * r));
        }
        Kind::Road => {
            let (far, near) = (d.top() + 0.24 * h, d.bottom());
            ribbon(pt, &[pos2(c.x - 0.03 * w, far), pos2(d.left() + 0.04 * w, near)], &[pos2(c.x + 0.03 * w, far), pos2(d.right() - 0.04 * w, near)], t.shade);
            // Somebody with a horn, walking off.
            let u = ease(v);
            let y = lerp(near - 0.05 * h, far + 0.04 * h, v);
            let tall = lerp(0.74, 0.17, u) * h;
            let f = pos2(c.x, y);
            limb(pt, &[f + vec2(-0.12 * tall, 0.0), f + vec2(-0.02 * tall, -0.42 * tall)], |_| 0.10 * tall, t.cut);
            limb(pt, &[f + vec2(0.13 * tall, 0.0), f + vec2(0.02 * tall, -0.42 * tall)], |_| 0.10 * tall, t.cut);
            limb(pt, &[f + vec2(0.0, -0.40 * tall), f + vec2(0.0, -0.74 * tall)], |q| (0.18 + 0.10 * q) * tall, t.cut);
            ball(f - vec2(0.0, 0.92 * tall));
        }
        Kind::Overlap => {
            let r = 0.25 * m;
            let apart = lerp(0.30 * m, 0.0, v);
            let (a, b) = (c - vec2(apart, 0.0), c + vec2(apart, 0.0));
            disc(pt, a, r, 41, t.cut);
            disc(pt, b, r, 41, t.shade);
            // Where the two sheets lie on each other.
            if apart < 0.96 * r {
                let half = (r * r - apart * apart).sqrt() * 0.97;
                let side = |s: f32| {
                    curve(20, |u| {
                        let y = (2.0 * u - 1.0) * half;
                        c + vec2(s * ((r * r - y * y).sqrt() - apart).max(0.0), y)
                    })
                };
                ribbon(pt, &side(-1.0), &side(1.0), mix(t.cut, t.shade, 0.5));
            }
            ball(b);
        }
        Kind::Ladder => {
            let n = 7;
            let (top, bottom) = (d.top() + 0.08 * h, d.bottom() - 0.08 * h);
            let y = |i: f32| lerp(bottom, top, i / (n - 1) as f32);
            for i in 0..n {
                // From −24 to +12 dB; nothing added, nothing taken is the
                // long one.
                let zero = i == 4;
                let half = if zero { 0.40 * w } else { (0.18 + 0.025 * i as f32) * w };
                let on = v * (n - 1) as f32 >= i as f32 - 0.02;
                sheet(pt, Rect::from_center_size(pos2(c.x, y(i as f32)), vec2(2.0 * half, 0.085 * h)), 50 + i as u32, if on { t.cut } else { t.shade });
            }
            ball(pos2(c.x, y(v * (n - 1) as f32)));
        }
        Kind::Bow => {
            let half = 0.42 * w;
            let base = d.bottom() - 0.14 * h;
            let up = v * 0.66 * h;
            limb(pt, &curve(24, |u| pos2(c.x + (2.0 * u - 1.0) * half, base - up * 4.0 * u * (1.0 - u))), |u| thick * (0.55 + 0.65 * (PI * u).sin()), t.cut);
            ball(pos2(c.x, base - up));
        }
        Kind::Cut => {
            // Two octaves of keys: to the left of the cut the sousaphone's.
            let r = Rect::from_min_max(at(d, 0.05, 0.16), at(d, 0.95, 0.84));
            let x = lerp(r.left(), r.right(), lerp(0.08, 0.92, v));
            sheet(pt, Rect::from_min_max(r.min, pos2(x, r.bottom())), 61, t.shade);
            sheet(pt, Rect::from_min_max(pos2(x, r.top()), r.max), 62, t.cut);
            let n = 14;
            for i in 0..n {
                if [0, 1, 3, 4, 5].contains(&(i % 7)) {
                    let q = lerp(r.left(), r.right(), (i as f32 + 1.0) / n as f32);
                    limb(pt, &[pos2(q, r.top() + 2.0), pos2(q, r.top() + 0.52 * r.height())], |_| 0.034 * w, if t.off { t.sheet } else { k.g.ink });
                }
            }
            ball(pos2(x, r.bottom() - 2.0));
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Two values on one sheet
// ---------------------------------------------------------------------------

/// Where the crest of the vibrato moves.
pub fn crest(d: Rect) -> Handle {
    let (w, h) = (d.width(), d.height());
    Handle { x: Some((P::Rate, d.left() + 0.44 * w, d.left() + 0.16 * w)), y: Some((P::Vibrato, d.top() + 0.52 * h, d.top() + 0.13 * h)), rest: d.center() }
}

fn wave(ui: &mut Ui, ctx: &Ctx, k: Look, it: &Item, d: Rect, cap: Rect, n: usize, key: egui::Id) {
    // The names first: each has a column of its own.
    let cw = cap.width() / it.ids.len() as f32;
    let mut hot = false;
    for (i, &(id, name)) in it.ids.iter().enumerate() {
        let r = Rect::from_min_size(pos2(cap.left() + i as f32 * cw, cap.top()), vec2(cw, cap.height()));
        let resp = ui.interact(r, key.with(("name", i)), Sense::click_and_drag());
        drag_param(ui, ctx, &resp, id, UP);
        let over = resp.hovered() || resp.dragged();
        hot |= over;
        caption(ui.painter(), k, r, name, &ctx.format_param(id), tint(k, n, over, false));
    }
    let hs = crest(d);
    let resp = ui.interact(d, key, Sense::click_and_drag());
    hs.follow(ui, ctx, &resp);
    let t = tint(k, n, hot || resp.hovered() || resp.dragged(), false);
    let pt = ui.painter();
    sheet(pt, d, 99, t.sheet);
    let top = hs.pos(ctx);
    let mid = d.top() + 0.52 * d.height();
    let long = 4.0 * (top.x - d.left() - 0.04 * d.width());
    let (l, r) = (d.left() + 0.04 * d.width(), d.right() - 0.04 * d.width());
    let path = curve(90, |u| {
        let x = lerp(l, r, u);
        pos2(x, mid - (mid - top.y) * (TAU * (x - l) / long).sin())
    });
    limb(pt, &path, |_| 0.14 * d.height(), t.cut);
    dot(pt, k, top, t.dot, t.hot);
}

// ---------------------------------------------------------------------------
// Switches and choices
// ---------------------------------------------------------------------------

fn switch(ui: &mut Ui, ctx: &Ctx, k: Look, it: &Item, cell: Rect, n: usize, key: egui::Id) {
    let (id, name) = it.ids[0];
    let resp = ui.interact(cell, key, Sense::click());
    let on = ctx.get_param(id) > 0.5;
    if resp.clicked() {
        ctx.automate(id, if on { 0.0 } else { 1.0 });
    }
    let (d, cap) = split(k, cell);
    let t = tint(k, n, resp.hovered(), asleep(ctx, id));
    let g = k.g;
    let pt = ui.painter();
    // Switched off, what is left is the hole it was cut from.
    let lit = on && !t.off;
    sheet(pt, d, 100 + u32::from(id), if lit { t.sheet } else { g.hole });
    let hole = if t.hot { mix(g.hole, g.faint, 0.55) } else { mix(g.hole, g.faint, 0.30) };
    let cut = if lit { t.cut } else { hole };
    let (c, m) = (d.center(), d.width().min(d.height()));
    match it.kind {
        Kind::Pair => {
            disc(pt, c + vec2(-0.12, 0.10) * m, 0.27 * m, 71, cut);
            disc(pt, c + vec2(0.24, -0.20) * m, 0.14 * m, 72, if lit { if t.dot == g.hot { g.hot } else { t.shade } } else { hole });
        }
        Kind::Stripes => {
            for i in 0..6 {
                let x = lerp(d.left(), d.right(), (i as f32 + 0.9) / 6.8);
                let tall = d.height() * (0.60 + 0.24 * hash(i as u32 + 77));
                let col = if lit { [t.cut, g.hot, t.cut, t.shade, t.cut, g.ink][i] } else { hole };
                sheet(pt, Rect::from_center_size(pos2(x, c.y), vec2(0.105 * d.width(), tall)), 80 + i as u32, col);
            }
        }
        _ => {
            let o = c + vec2(0.02, 0.20) * m;
            disc(pt, o, 0.19 * m, 73, cut);
            for (i, (a, long)) in [(-2.72f32, 0.36f32), (-2.02, 0.47), (-1.62, 0.52), (-1.22, 0.48), (-0.62, 0.38)].into_iter().enumerate() {
                let dir = vec2(a.cos(), a.sin());
                limb(pt, &[o + dir * 0.10 * m, o + dir * long * m], |u| m * (0.115 - 0.025 * u), if lit && i == 2 { t.dot } else { cut });
            }
        }
    }
    caption(pt, k, cap, name, &ctx.format_param(id), t);
}

/// This or that, side by side.
fn either(ui: &mut Ui, ctx: &Ctx, k: Look, it: &Item, cell: Rect, n: usize, key: egui::Id) {
    let (id, name) = it.ids[0];
    let voicing = same(id, P::Voicing);
    let names = if voicing { ["Section", "Solo"] } else { ["Slur", "Stack"] };
    let cur = enum_index(ctx, id, 2);
    let (d, cap) = split(k, cell);
    let cell = Rect::from_min_max(pos2(cell.left(), d.top() - 2.0), cap.max);
    let half = 0.5 * cell.width();
    let g = k.g;
    for (i, name) in names.iter().enumerate() {
        let r = Rect::from_min_size(pos2(cell.left() + i as f32 * half, cell.top()), vec2(half, cell.height()));
        let resp = ui.interact(r, key.with(i), Sense::click());
        if resp.clicked() {
            set_enum(ctx, id, i, 2);
        }
        let on = i == cur;
        let t = tint(k, n + i, resp.hovered(), false);
        let pt = ui.painter();
        let s = Rect::from_min_max(pos2(r.left() + 3.0, d.top()), pos2(r.right() - 3.0, d.bottom()));
        sheet(pt, s, 110 + i as u32 + u32::from(id), if on { t.sheet } else { g.hole });
        let cut = if on { t.cut } else { mix(g.hole, g.faint, if resp.hovered() { 0.75 } else { 0.45 }) };
        let (c, m) = (s.center(), s.width().min(s.height()));
        match (voicing, i) {
            // Everybody, or one.
            (true, 0) => (0..5).for_each(|j| disc(pt, c + vec2((j as f32 - 2.0) * 0.17, 0.10 * hash(j as u32 + 5) - 0.05) * m, 0.095 * m, 90 + j as u32, cut)),
            (true, _) => disc(pt, c, 0.15 * m, 96, cut),
            (_, 0) => limb(pt, &bend(&[c + vec2(-0.36, 0.16) * m, c + vec2(-0.02, -0.20) * m, c + vec2(0.36, 0.10) * m], 20), |u| m * (0.05 + 0.10 * (PI * u).sin()), cut),
            _ => (0..3).for_each(|j| sheet(pt, Rect::from_center_size(c + vec2(0.05 * (j as f32 - 1.0), 0.20 * (1.0 - j as f32)) * m, vec2(0.56 - 0.08 * j as f32, 0.15) * m), 120 + j as u32, cut)),
        }
        let col = if on || resp.hovered() { g.ink } else { g.dim };
        text(pt, k, pos2(r.center().x, cap.bottom() + 1.0), Align2::CENTER_BOTTOM, name, fit(pt, name, k.brush(14.5), half - 2.0), col, half - 2.0);
    }
    let pt = ui.painter();
    let v = k.brush(14.5).size * 1.08;
    text(pt, k, pos2(cap.center().x, cap.bottom() + 3.0 - v), Align2::CENTER_BOTTOM, name, k.brush(14.5), g.dim, cap.width());
}

/// One of a few names, written large, and a step either way.
fn pages(ui: &mut Ui, ctx: &Ctx, k: Look, it: &Item, cell: Rect, n: usize, key: egui::Id) {
    let (id, name) = it.ids[0];
    let count = if same(id, P::Role) { 7 } else { 4 };
    let cur = enum_index(ctx, id, count);
    let all = ui.interact(cell, key, Sense::click_and_drag());
    drag_notches(ui, ctx, &all, id, count);
    if all.clicked() {
        set_enum(ctx, id, (cur + 1) % count, count);
    }
    let (d, cap) = split(k, cell);
    let step = (0.15 * cell.width()).clamp(20.0, 34.0);
    let t = tint(k, n + cur, all.hovered(), false);
    let g = k.g;
    sheet(ui.painter(), d, 130 + cur as u32, t.sheet);
    for (key2, x, by, dir) in [("back", d.left(), count - 1, -1.0), ("on", d.right() - step, 1, 1.0)] {
        let r = Rect::from_min_size(pos2(x, cell.top()), vec2(step, cell.height()));
        let resp = ui.interact(r, key.with(key2), Sense::click());
        if resp.clicked() {
            set_enum(ctx, id, (cur + by) % count, count);
        }
        chevron(ui.painter(), pos2(r.center().x, d.center().y), dir, 6.0 * k.s, if resp.hovered() { t.dot } else { t.cut });
    }
    let pt = ui.painter();
    title(pt, k, d.center() - vec2(0.0, 0.02 * d.height()), Align2::CENTER_CENTER, &ctx.format_param(id), 25.0, t.cut, d.width() - 2.0 * step);
    // Where in the book this page is.
    let gap = (9.0 * k.s).min(cap.width() / (count + 2) as f32);
    let y = cap.bottom() - 0.24 * cap.height();
    for i in 0..count {
        let p = pos2(cap.center().x + (i as f32 - 0.5 * (count - 1) as f32) * gap, y);
        disc(pt, p, if i == cur { 3.3 * k.s } else { 1.9 * k.s }, i as u32, if i == cur { g.hot } else { g.faint });
    }
    let v = k.brush(14.5).size * 1.08;
    text(pt, k, pos2(cap.center().x, cap.bottom() + 3.0 - v), Align2::CENTER_BOTTOM, name, k.brush(14.5), if all.hovered() { g.ink } else { g.dim }, cap.width());
}
