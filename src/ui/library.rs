//! The preset line in the header, and the list behind it.

use super::Ctx;
use super::paint::*;
use super::plan::GAP;
use crate::params::SecondBrassParamsParamId as P;
use crate::presets::{self, Preset};
use egui::{Align2, Color32, CornerRadius, Rect, Sense, Ui, pos2, vec2};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use truce::prelude::*;
use truce_core::editor::PluginContextReadF32;

const CREAM: Color32 = Color32::from_rgb(0xF7, 0xF0, 0xE0);

/// Preset key (parameter field name) → parameter.
pub(crate) fn key_id(key: &str) -> Option<P> {
    Some(match key {
        "role" => P::Role,
        "voicing" => P::Voicing,
        "overlap" => P::Overlap,
        "octaves" => P::Octaves,
        "split" => P::Split,
        "bend_range" => P::BendRange,
        "channels" => P::Channels,
        "mpe" => P::Mpe,
        "trumpets" => P::Trumpets,
        "trombones" => P::Trombones,
        "tenor" => P::Tenor,
        "sousaphone" => P::Sousaphone,
        "snare" => P::Snare,
        "drum" => P::Drum,
        "claps" => P::Claps,
        "lv_trumpets" => P::LvTrumpets,
        "lv_trombones" => P::LvTrombones,
        "lv_tenor" => P::LvTenor,
        "lv_sousaphone" => P::LvSousaphone,
        "lv_snare" => P::LvSnare,
        "lv_drum" => P::LvDrum,
        "lv_cymbal" => P::LvCymbal,
        "lv_claps" => P::LvClaps,
        "pan_trumpets" => P::PanTrumpets,
        "pan_trombones" => P::PanTrombones,
        "pan_tenor" => P::PanTenor,
        "pan_sousaphone" => P::PanSousaphone,
        "pan_snare" => P::PanSnare,
        "pan_drum" => P::PanDrum,
        "pan_claps" => P::PanClaps,
        "blow" => P::Blow,
        "tongue" => P::Tongue,
        "slide" => P::Slide,
        "scoop" => P::Scoop,
        "fall" => P::Fall,
        "vibrato" => P::Vibrato,
        "rate" => P::Rate,
        "growl" => P::Growl,
        "swell" => P::Swell,
        "loose" => P::Loose,
        "air" => P::Air,
        "edge" => P::Edge,
        "aim" => P::Aim,
        "a4" => P::A4,
        "drum_tune" => P::DrumTune,
        "muffle" => P::Muffle,
        "snare_tune" => P::SnareTune,
        "wires" => P::Wires,
        "ring" => P::Ring,
        "place" => P::Place,
        "room" => P::Room,
        "far" => P::Far,
        "glue" => P::Glue,
        "output" => P::Output,
        _ => return None,
    })
}

/// The factory presets as the host sees them (0..1), and which of them the
/// controls are set to. Comparing takes a while, so it is only done again
/// when a control has moved.
pub(crate) struct Shelf {
    values: Vec<Vec<(P, f32)>>,
    all: Vec<P>,
    seen: u64,
    pub cur: Option<usize>,
    /// The last one that was current.
    pub last: Option<usize>,
}

impl Shelf {
    pub fn new(infos: &[ParamInfo]) -> Self {
        let norm = |key: &str, plain: f64| {
            let id = key_id(key)?;
            let raw: u32 = id.into();
            infos.iter().find(|i| i.id == raw).map(|i| (id, i.range.normalize(plain) as f32))
        };
        let values: Vec<Vec<(P, f32)>> = presets::library().iter().map(|p| p.values.iter().filter_map(|(k, v)| norm(k, *v)).collect()).collect();
        let all = values.first().map(|v| v.iter().map(|(id, _)| *id).collect()).unwrap_or_default();
        Self { values, all, seen: 0, cur: None, last: None }
    }

    pub fn look(&mut self, ctx: &Ctx) {
        let sum = self.all.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, id| (h ^ u64::from(ctx.get_param(*id).to_bits())).wrapping_mul(0x0100_0000_01b3));
        if sum == self.seen {
            return;
        }
        self.seen = sum;
        self.cur = self.values.iter().position(|p| p.iter().all(|(id, v)| (ctx.get_param(*id) - v).abs() < 2e-3));
        self.last = self.cur.or(self.last);
    }

    fn load(&self, ctx: &Ctx, i: usize) {
        for (id, v) in &self.values[i] {
            ctx.automate(*id, f64::from(*v));
        }
        silence(ctx);
    }
}

/// Another band, or none: nobody plays on.
fn silence(ctx: &Ctx) {
    ctx.params().ui.preset_epoch.fetch_add(1, Ordering::Relaxed);
}

/// The shelf of this editor, up to date.
pub(crate) fn shelf(ui: &Ui, ctx: &Ctx) -> Arc<Mutex<Shelf>> {
    let id = egui::Id::new("secondbrass-shelf");
    let kept = ui.ctx().data(|d| d.get_temp::<Arc<Mutex<Shelf>>>(id));
    let shelf = kept.unwrap_or_else(|| {
        let s = Arc::new(Mutex::new(Shelf::new(&ctx.params().param_infos())));
        ui.ctx().data_mut(|d| d.insert_temp(id, s.clone()));
        s
    });
    if let Ok(mut s) = shelf.lock() {
        s.look(ctx);
    }
    shelf
}

pub(crate) fn open_id() -> egui::Id {
    egui::Id::new("secondbrass-presets-open")
}

pub(crate) fn header(ui: &mut Ui, ctx: &Ctx, k: Look, r: Rect, shelf: &mut Shelf) {
    let g = k.g;
    let k = Look { s: 1.0, ..k };
    let cy = r.center().y;
    let h = r.height();
    // Right side first: what is left goes to the name and the presets.
    let mut right = r.right() - GAP;
    {
        let font = k.brush(18.0);
        let lw = width_of(ui.painter(), "Panic", font.clone()) + 24.0;
        let b = Rect::from_center_size(pos2(right - 0.5 * lw, cy), vec2(lw, (h - 14.0).clamp(24.0, 32.0)));
        let resp = ui.interact(b.expand(4.0), ui.id().with("panic"), Sense::click());
        if resp.clicked() {
            silence(ctx);
        }
        let hot = resp.hovered() || resp.is_pointer_button_down_on();
        sheet(ui.painter(), b, 77, if hot { g.ink } else { g.hot });
        text(ui.painter(), k, b.center(), Align2::CENTER_CENTER, "Panic", font, if hot { g.page } else { CREAM }, lw);
        right = b.left() - 14.0;
    }
    let mut left = r.left() + GAP + 2.0;
    let size = 30.0f32.min(0.66 * h);
    if right - left - width_of(ui.painter(), "Second Brass", k.script(size)) > 250.0 {
        let t = title(ui.painter(), k, pos2(left, cy), Align2::LEFT_CENTER, "Second Brass", size, g.ink, 400.0);
        left = t.right() + 14.0;
    }

    // Presets: back, name, on.
    let lib = presets::library();
    let side = 34.0;
    let w = (right - left).min(420.0 + 2.0 * side);
    // Centred in the window when the neighbours allow it.
    let x0 = (r.center().x - 0.5 * w).clamp(left, (right - w).max(left));
    for (key, x, by, dir) in [("prev", x0, lib.len().max(1) - 1, -1.0), ("next", x0 + w - side, 1, 1.0)] {
        let b = Rect::from_min_size(pos2(x, r.top()), vec2(side, h));
        let resp = ui.interact(b, ui.id().with(key), Sense::click());
        if resp.clicked() && !lib.is_empty() {
            shelf.load(ctx, shelf.last.map_or(0, |c| (c + by) % lib.len()));
            shelf.look(ctx);
        }
        chevron(ui.painter(), b.center(), dir, 7.0, if resp.hovered() { g.hot } else { g.ink });
    }
    let line_box = Rect::from_min_max(pos2(x0 + side + 2.0, r.top() + 5.0), pos2(x0 + w - side - 2.0, r.bottom() - 5.0));
    let resp = ui.interact(line_box, ui.id().with("presets"), Sense::click());
    let open: bool = ui.ctx().data(|d| d.get_temp(open_id())).unwrap_or(false);
    if resp.clicked() {
        ui.ctx().data_mut(|d| d.insert_temp(open_id(), !open));
    }
    let pt = ui.painter();
    sheet(pt, line_box, 78, if resp.hovered() || open { mix(g.hole, g.faint, 0.35) } else { g.hole });
    let (cat, name) = shelf.last.map_or(("", "—"), |i| (lib[i].category.as_str(), lib[i].name.as_str()));
    let name = if shelf.cur.is_none() && shelf.last.is_some() { format!("{name}, changed") } else { name.to_owned() };
    let mut x = line_box.left() + 12.0;
    if line_box.width() > 240.0 {
        x = text(pt, k, pos2(x, cy), Align2::LEFT_CENTER, cat, k.brush(16.0), g.dim, 0.35 * line_box.width()).right() + 10.0;
    }
    text(pt, k, pos2(0.5 * (x + line_box.right() - 26.0), cy), Align2::CENTER_CENTER, &name, k.brush(21.0), g.ink, line_box.right() - 30.0 - x);
    let c = pos2(line_box.right() - 16.0, cy);
    blob(pt, c, vec![c + vec2(-6.0, -3.5), c + vec2(6.0, -3.0), c + vec2(0.5, 5.0)], if resp.hovered() || open { g.hot } else { g.ink });
}

/// The preset list over everything below the header while it is open.
pub(crate) fn browser(ui: &mut Ui, ctx: &Ctx, k: Look, below: Rect, shelf: &mut Shelf) {
    #[cfg(test)]
    if super::tests::OPEN.load(Ordering::Relaxed) {
        ui.ctx().data_mut(|d| d.insert_temp(open_id(), true));
    }
    if !ui.ctx().data(|d| d.get_temp(open_id())).unwrap_or(false) {
        return;
    }
    let g = k.g;
    let k = Look { s: k.s.clamp(0.95, 1.25), ..k };
    let lib: &[Preset] = presets::library();
    // Register the veil first: widgets added later win the click.
    let veil = ui.interact(below, ui.id().with("veil"), Sense::click_and_drag());
    let mut close = veil.clicked();
    ui.painter().rect_filled(below, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(g.page.r(), g.page.g(), g.page.b(), 190));
    let mut cats: Vec<&str> = Vec::new();
    for p in lib {
        if !cats.contains(&p.category.as_str()) {
            cats.push(&p.category);
        }
    }
    let row = (26.0 * k.s).max(25.0);
    let head = (42.0 * k.s).max(36.0);
    let cols = ((below.width() - 48.0) / 178.0).floor().clamp(1.0, cats.len().max(1) as f32) as usize;
    // Each category goes to the shortest column so far.
    let mut tall = vec![0.0f32; cols];
    let mut place = Vec::new();
    for c in &cats {
        let i = (0..cols).min_by(|a, b| tall[*a].total_cmp(&tall[*b])).unwrap_or(0);
        place.push((i, tall[i]));
        tall[i] += head + row * lib.iter().filter(|p| p.category == *c).count() as f32 + 10.0;
    }
    let content = tall.iter().copied().fold(0.0, f32::max);
    // The comment of the preset under the pointer; two lines if it must.
    let tip_h = if below.width() < 900.0 { 52.0 } else { 38.0 };
    let cw = ((below.width() - 48.0) / cols as f32).min(236.0);
    let size = vec2(cw * cols as f32 + 36.0, (content + 26.0 + tip_h).min(below.height() - 14.0));
    let card = Rect::from_min_size(pos2(below.center().x - 0.5 * size.x, below.top() + 6.0), size);
    ui.interact(card, ui.id().with("card"), Sense::click_and_drag());
    sheet(ui.painter(), card, 5, g.hole);
    let area = Rect::from_min_max(card.min + vec2(18.0, 12.0), pos2(card.right() - 18.0, card.bottom() - tip_h));
    let mut tip = shelf.cur.map_or("", |i| lib[i].comment.as_str());
    ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
        ui.set_clip_rect(area);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let (space, _) = ui.allocate_exact_size(vec2(area.width(), content), Sense::hover());
            for (ci, (cat, (col, y))) in cats.iter().zip(&place).enumerate() {
                let o = space.min + vec2(*col as f32 * cw, *y);
                let kk = Look { safe: area.expand(400.0), ..k };
                sheet(ui.painter(), Rect::from_min_size(o + vec2(0.0, 0.12 * head), vec2(cw - 12.0, 0.72 * head)), 90 + ci as u32, g.sheet[ci % 5]);
                title(ui.painter(), kk, o + vec2(12.0, 0.46 * head), Align2::LEFT_CENTER, cat, 18.0, g.cut[ci % 5], cw - 34.0);
                for (r, (i, p)) in lib.iter().enumerate().filter(|(_, p)| p.category == *cat).enumerate() {
                    let b = Rect::from_min_size(o + vec2(0.0, head + r as f32 * row), vec2(cw - 12.0, row));
                    let resp = ui.interact(b, ui.id().with(("preset", i)), Sense::click());
                    let on = shelf.cur == Some(i);
                    if resp.hovered() {
                        sheet(ui.painter(), b.shrink2(vec2(0.0, 1.0)), 300 + i as u32, mix(g.hole, g.faint, 0.45));
                    }
                    if on {
                        disc(ui.painter(), pos2(b.left() + 12.0, b.center().y), 4.6, i as u32, g.hot);
                    }
                    text(ui.painter(), kk, pos2(b.left() + 24.0, b.center().y), Align2::LEFT_CENTER, &p.name, k.brush(17.0), g.ink, b.width() - 26.0);
                    if resp.hovered() {
                        tip = &p.comment;
                    }
                    if resp.clicked() {
                        shelf.load(ctx, i);
                        shelf.look(ctx);
                        close = true;
                    }
                }
            }
        });
    });
    let mut job = egui::text::LayoutJob::simple(tip.to_owned(), k.brush(16.0), g.dim, card.width() - 48.0);
    job.wrap.max_rows = if tip_h > 40.0 { 2 } else { 1 };
    job.wrap.overflow_character = Some('…');
    let pt = ui.painter();
    let galley = pt.layout_job(job);
    pt.galley(pos2(card.left() + 24.0, card.bottom() - 0.5 * (tip_h + galley.size().y) - 2.0), galley, g.dim);
    if close {
        ui.ctx().data_mut(|d| d.insert_temp(open_id(), false));
    }
}
