//! The editor. Painted paper and a pair of scissors: the band goes past seven
//! house-fronts (see [`picture`]), and under it, on a page written with a
//! brush, every control is a sheet with a shape laid on it.
//!
//! - [`plan`]: what there is, and where it goes in a window of any size;
//! - [`paint`]: the papers, the lettering, the scissors;
//! - [`controls`]: the shapes one can take hold of;
//! - [`picture`]: the band;
//! - [`library`]: the presets;
//! - [`clock`]: when to paint, and when not to.
//!
//! No virtual keyboard: play it from yours.

pub mod clock;
pub mod controls;
pub mod library;
pub mod paint;
pub mod picture;
pub mod plan;

use crate::params::SecondBrassParams;
use crate::params::SecondBrassParamsParamId as P;
use egui::{Align2, CornerRadius, Rect, Sense, Ui, pos2, vec2};
use paint::{Look, PAPERS, load_hand, title};
use plan::{GROUPS, Plan, plan};
use std::sync::Arc;
use truce_core::editor::PluginContext;
use truce_egui::EditorUi;

pub const WINDOW_W: u32 = 1200;
pub const WINDOW_H: u32 = 740;
pub const MIN_W: u32 = if cfg!(target_os = "ios") { 320 } else { 480 };
pub const MIN_H: u32 = if cfg!(target_os = "ios") { 320 } else { 380 };
pub const MAX_W: u32 = 2800;
pub const MAX_H: u32 = 1900;

type Ctx = PluginContext<SecondBrassParams>;

pub fn visuals() -> egui::Visuals {
    let mut v = egui::Visuals::light();
    v.panel_fill = PAPERS[2].page;
    v.window_fill = PAPERS[2].page;
    v
}

/// The plan for this window, made again only when it has changed.
fn planned(ui: &Ui, win: Rect) -> Arc<Plan> {
    let id = egui::Id::new("secondbrass-plan");
    let kept = ui.ctx().data(|d| d.get_temp::<Arc<Plan>>(id)).filter(|p| p.win == win);
    kept.unwrap_or_else(|| {
        let p = Arc::new(plan(win));
        ui.ctx().data_mut(|d| d.insert_temp(id, p.clone()));
        p
    })
}

/// The editor as the framework keeps it: from one opening of the window to
/// the next.
pub struct Window {
    params: Arc<SecondBrassParams>,
    clock: clock::Clock,
    open: bool,
}

impl Window {
    pub fn new(params: Arc<SecondBrassParams>) -> Self {
        Self { params, clock: clock::Clock::default(), open: false }
    }
}

impl EditorUi<SecondBrassParams> for Window {
    fn opened(&mut self, _: &Ctx) {
        // Another window: the clock of the last one is of no use to it.
        self.clock.stop();
        self.open = true;
    }

    fn ui(&mut self, ui: &mut Ui, ctx: &Ctx) {
        let moves = secondbrass_ui(ui, ctx);
        // (Pictures are taken without a window.)
        if self.open {
            self.clock.painted(ui.ctx(), &self.params, moves);
        }
    }
}

/// One frame. Returns whether anything in it moves by itself.
pub fn secondbrass_ui(ui: &mut Ui, ctx: &Ctx) -> bool {
    let win = ui.max_rect();
    let p = planned(ui, win);
    let g = &PAPERS[controls::enum_index(ctx, P::Place, 4)];
    let k = Look { safe: win, s: p.s, g, hand: load_hand(ui.ctx()) };
    ui.painter().rect_filled(win, CornerRadius::ZERO, g.page);
    let moves = picture::picture(ui, ctx, k, p.art);

    // The sheets take their colours in turn, all the way through the page.
    let first: [usize; 4] = std::array::from_fn(|i| GROUPS[..i].iter().map(|g| g.items.len()).sum::<usize>() + i);
    let show = |ui: &mut Ui, placed: &plan::Placed| {
        for (i, &(it, cell)) in placed.cells.iter().enumerate() {
            controls::control(ui, ctx, k, it, cell, first[placed.g] + i);
        }
    };
    if let Some(tabs) = p.tabs {
        let id = egui::Id::new("secondbrass-tab");
        let mut cur: usize = ui.ctx().data(|d| d.get_temp(id)).unwrap_or(1);
        let w = tabs.width() / GROUPS.len() as f32;
        for (i, group) in GROUPS.iter().enumerate() {
            let r = Rect::from_min_size(pos2(tabs.left() + i as f32 * w, tabs.top()), vec2(w, tabs.height()));
            let resp = ui.interact(r, ui.id().with(("tab", i)), Sense::click());
            if resp.clicked() {
                cur = i;
                ui.ctx().data_mut(|d| d.insert_temp(id, i));
            }
            let on = i == cur;
            paint::sheet(ui.painter(), r.shrink2(vec2(3.0, 2.0)), 20 + i as u32, if on { g.sheet[i] } else { g.hole });
            title(
                ui.painter(),
                Look { s: 1.0, ..k },
                r.center(),
                Align2::CENTER_CENTER,
                group.title,
                19.0,
                if on {
                    g.cut[i]
                } else if resp.hovered() {
                    g.ink
                } else {
                    g.dim
                },
                w - 12.0,
            );
        }
        show(ui, &p.groups[cur.min(GROUPS.len() - 1)]);
    } else {
        for placed in &p.groups {
            title(ui.painter(), k, placed.r.min + vec2(9.0 * k.s, 0.42 * p.title_h), Align2::LEFT_CENTER, GROUPS[placed.g].title, 19.5, g.ink, placed.r.width() - 12.0);
        }
        for placed in &p.groups {
            show(ui, placed);
        }
    }

    let shelf = library::shelf(ui, ctx);
    if let Ok(mut shelf) = shelf.lock() {
        library::header(ui, ctx, k, p.header, &mut shelf);
        library::browser(ui, ctx, k, Rect::from_min_max(pos2(win.left(), p.header.bottom()), win.max), &mut shelf);
    }
    moves
}

#[cfg(test)]
pub(crate) mod tests;
