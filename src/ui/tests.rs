//! The editor as a hand meets it: pointer events in, parameters out.

use super::controls::{Handle, crest, split};
use super::library::{open_id, shelf};
use super::picture::{Wall, houses};
use super::plan::{Item, Kind, MIN_CELL};
use super::*;
use crate::presets;
use egui::Pos2;
use std::sync::atomic::Ordering;
use truce::prelude::*;
use truce_core::editor::PluginContextReadF32;

/// Opens the preset list in the pictures.
pub(crate) static OPEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

const SIZE: (f32, f32) = (WINDOW_W as f32, WINDOW_H as f32);
const SIZES: [(f32, f32); 15] =
    [SIZE, (480.0, 380.0), (600.0, 1000.0), (900.0, 900.0), (1400.0, 420.0), (820.0, 1180.0), (1180.0, 820.0), (375.0, 812.0), (812.0, 375.0), (375.0, 667.0), (667.0, 375.0), (320.0, 1180.0), (320.0, 320.0), (1920.0, 1080.0), (2800.0, 1900.0)];

fn window((w, h): (f32, f32)) -> Rect {
    Rect::from_min_size(Pos2::ZERO, vec2(w, h))
}

/// Whatever the window, the plan stays inside it, nothing overlaps, and
/// controls keep a size a finger can use.
#[test]
fn the_plan_fits_every_window() {
    for (w, h) in SIZES {
        let win = window((w, h));
        let p = plan(win);
        let inside = win.expand(0.5);
        for (name, r) in [("header", p.header), ("picture", p.art)] {
            assert!(inside.contains_rect(r), "{w}x{h} {name}: {r:?}");
        }
        assert!(p.header.bottom() <= p.art.top() + 0.5, "{w}x{h}");
        for placed in &p.groups {
            assert!(inside.contains_rect(placed.r), "{w}x{h} group {}: {:?}", placed.g, placed.r);
            assert!(p.art.bottom() <= placed.r.top() + 0.5, "{w}x{h} picture over group {}", placed.g);
            let cells = &placed.cells;
            for (i, (it, r)) in cells.iter().enumerate() {
                assert!(placed.r.expand(0.5).contains_rect(*r), "{w}x{h} {:?} leaves its field", it.kind);
                let per = if it.kind == Kind::Wave { 2.0 } else { 1.0 };
                assert!(r.width() / per >= MIN_CELL - 9.0 && r.height() >= 44.0, "{w}x{h} {:?}: {:.0} x {:.0}", it.kind, r.width(), r.height());
                assert!(cells[..i].iter().all(|(_, q)| !q.shrink(0.5).intersects(*r)), "{w}x{h} {:?} over another", it.kind);
            }
        }
        if p.tabs.is_none() {
            for i in 0..p.groups.len() {
                for j in 0..i {
                    assert!(!p.groups[i].r.shrink(1.0).intersects(p.groups[j].r), "{w}x{h}");
                }
            }
        }
        if w >= 480.0 && h >= 380.0 {
            assert!(p.art.height() >= 72.0, "{w}x{h} picture {:.0} high", p.art.height());
        }
    }
}

/// The band fits its picture: seven walls that do not overlap, everybody on
/// one of them, and large enough to be touched.
#[test]
fn the_band_fits_every_window() {
    for (w, h) in SIZES {
        let art = plan(window((w, h))).art;
        let hs = houses(art);
        if art.height() < 24.0 {
            assert!(hs.is_empty());
            continue;
        }
        assert_eq!(hs.len(), 7, "{w}x{h}");
        for (i, a) in hs.iter().enumerate() {
            assert!(art.expand(0.5).contains_rect(a.r), "{w}x{h} {:?}", a.wall);
            assert!(hs[..i].iter().all(|b| !b.r.shrink(0.5).intersects(a.r)), "{w}x{h} {:?} over another", a.wall);
            for s in 0..a.spots.len() {
                let t = a.touch(s);
                assert!(t.width() >= 9.0 && t.height() >= 0.5 * a.tall, "{w}x{h} {:?} {s}: {t:?}", a.wall);
            }
        }
    }
}

/// An editor context that writes into `params`, as a host would.
fn live(params: &Arc<SecondBrassParams>) -> Ctx {
    let (a, b, c, d) = (params.clone(), params.clone(), params.clone(), params.clone());
    PluginContext::from_closures(
        truce_core::editor::ClosureBridge {
            begin_edit: Box::new(|_| {}),
            set_param: Box::new(move |id, v| a.set_normalized(id, v)),
            end_edit: Box::new(|_| {}),
            request_resize: Box::new(|_, _| false),
            get_param: Box::new(move |id| b.get_normalized(id).unwrap_or(0.5)),
            get_param_plain: Box::new(move |id| c.get_plain(id).unwrap_or(0.0)),
            format_param: Box::new(move |id| d.format_value(id, d.get_plain(id).unwrap_or(0.0)).unwrap_or_default()),
            get_meter: Box::new(|_| 0.0),
            get_state: Box::new(Vec::new),
            set_state: Box::new(|_| {}),
            transport: Box::new(|| None),
        },
        params.clone() as Arc<dyn Params>,
    )
    .with_params(params.clone())
}

/// One frame of the editor with these events.
fn frame(egui: &egui::Context, ctx: &Ctx, size: (f32, f32), events: Vec<egui::Event>) {
    let input = egui::RawInput { screen_rect: Some(window(size)), events, focused: true, ..Default::default() };
    let _ = egui.run_ui(input, |ui| {
        secondbrass_ui(ui, ctx);
    });
}

fn button(pos: Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::default() }
}

fn click(egui: &egui::Context, ctx: &Ctx, size: (f32, f32), at: Pos2) {
    frame(egui, ctx, size, vec![egui::Event::PointerMoved(at)]);
    frame(egui, ctx, size, vec![button(at, true)]);
    frame(egui, ctx, size, vec![button(at, false)]);
    frame(egui, ctx, size, vec![]);
}

/// Press at `from`, move by `by` in steps, let go.
fn drag(egui: &egui::Context, ctx: &Ctx, size: (f32, f32), from: Pos2, by: egui::Vec2) {
    frame(egui, ctx, size, vec![egui::Event::PointerMoved(from)]);
    frame(egui, ctx, size, vec![button(from, true)]);
    for i in 1..=8 {
        frame(egui, ctx, size, vec![egui::Event::PointerMoved(from + by * (i as f32 / 8.0))]);
    }
    frame(egui, ctx, size, vec![button(from + by, false)]);
    frame(egui, ctx, size, vec![]);
}

/// Where the control of `id` is in a window, and its item.
fn find(size: (f32, f32), id: P) -> (&'static Item, Rect, Look) {
    let win = window(size);
    let p = plan(win);
    let k = Look { safe: win, s: p.s, g: &PAPERS[2], hand: true };
    let want: u32 = id.into();
    let &(it, r) = p.groups.iter().flat_map(|g| &g.cells).find(|(it, _)| it.ids.iter().any(|(i, _)| u32::from(*i) == want)).expect("a control for every parameter");
    (it, r, k)
}

fn editor() -> (Arc<SecondBrassParams>, Ctx, egui::Context) {
    let params = Arc::new(SecondBrassParams::new());
    let ctx = live(&params);
    let egui = egui::Context::default();
    frame(&egui, &ctx, SIZE, vec![]);
    frame(&egui, &ctx, SIZE, vec![]);
    (params, ctx, egui)
}

/// The preset the controls are set to.
fn current(egui: &egui::Context, ctx: &Ctx) -> Option<usize> {
    let mut cur = None;
    let _ = egui.run_ui(egui::RawInput::default(), |ui| cur = shelf(ui, ctx).lock().unwrap().cur);
    cur
}

/// The preset list opens, loads what is touched, silences the band and
/// closes; the veil closes it without loading anything.
#[test]
fn the_preset_list_answers() {
    let (params, ctx, egui) = editor();
    let open = |e: &egui::Context| e.data(|d| d.get_temp::<bool>(open_id())).unwrap_or(false);
    // The name in the middle of the header.
    let name = pos2(0.5 * SIZE.0, 20.0);
    click(&egui, &ctx, SIZE, name);
    assert!(open(&egui), "the list did not open");
    let epoch = params.ui.preset_epoch.load(Ordering::Relaxed);
    let before = current(&egui, &ctx);
    // Down the list until a line answers: not every spot is one.
    let mut y = 90.0;
    while open(&egui) {
        assert!(y < 400.0, "nothing in the list answers");
        click(&egui, &ctx, SIZE, pos2(0.5 * SIZE.0, y));
        y += 9.0;
    }
    assert_eq!(params.ui.preset_epoch.load(Ordering::Relaxed), epoch + 1, "the band not silenced");
    let cur = current(&egui, &ctx).expect("a preset is loaded");
    assert_ne!(Some(cur), before);
    // Next, with the arrow at the right of the name.
    let mut x = 0.5 * SIZE.0 + 150.0;
    while current(&egui, &ctx) == Some(cur) {
        assert!(x < SIZE.0 - 90.0, "no arrow answers");
        click(&egui, &ctx, SIZE, pos2(x, 20.0));
        if open(&egui) {
            click(&egui, &ctx, SIZE, pos2(x, 20.0));
        }
        x += 8.0;
    }
    assert_eq!(current(&egui, &ctx), Some((cur + 1) % presets::library().len()));
    // Open again and touch the veil at the edge.
    click(&egui, &ctx, SIZE, name);
    assert!(open(&egui));
    click(&egui, &ctx, SIZE, pos2(6.0, SIZE.1 - 6.0));
    assert!(!open(&egui));
    assert_eq!(current(&egui, &ctx), Some((cur + 1) % presets::library().len()), "the veil changed the preset");
}

/// Every name can be dragged like a knob, up for more; a double click
/// restores the factory setting. Switches and choices answer a click.
#[test]
fn every_control_answers() {
    for g in &GROUPS {
        for it in g.items {
            for (i, &(id, name)) in it.ids.iter().enumerate() {
                let (params, ctx, egui) = editor();
                let (_, cell, k) = find(SIZE, id);
                let factory = ctx.get_param(id);
                let (d, cap) = split(k, cell);
                match it.kind {
                    Kind::Pair | Kind::Stripes | Kind::Hand => {
                        click(&egui, &ctx, SIZE, cell.center());
                        assert_ne!(ctx.get_param(id), factory, "{name} does not switch");
                    }
                    Kind::Either => {
                        for (j, u) in [(1, 0.75), (0, 0.25)] {
                            click(&egui, &ctx, SIZE, pos2(cell.left() + u * cell.width(), d.center().y));
                            assert_eq!(ctx.get_param(id), j as f32, "{name} {j}");
                        }
                    }
                    Kind::Pages => {
                        params.set_normalized(id.into(), 0.0);
                        click(&egui, &ctx, SIZE, pos2(d.right() - 8.0, d.center().y));
                        let one = ctx.get_param(id);
                        assert!(one > 0.0, "the arrow of {name}");
                        click(&egui, &ctx, SIZE, pos2(d.left() + 8.0, d.center().y));
                        assert_eq!(ctx.get_param(id), 0.0, "the arrow back of {name}");
                        drag(&egui, &ctx, SIZE, d.center(), vec2(60.0, 0.0));
                        assert!(ctx.get_param(id) > one, "dragging {name}");
                    }
                    _ => {
                        params.set_normalized(id.into(), 0.4);
                        let w = cap.width() / it.ids.len() as f32;
                        let at = pos2(cap.left() + (i as f32 + 0.5) * w, cap.center().y);
                        drag(&egui, &ctx, SIZE, at, vec2(0.0, -50.0));
                        let up = ctx.get_param(id);
                        assert!((up - 0.65).abs() < 0.04, "{name}: 0.4 dragged up by 50 is {up}");
                        for _ in 0..2 {
                            frame(&egui, &ctx, SIZE, vec![egui::Event::PointerMoved(at)]);
                            frame(&egui, &ctx, SIZE, vec![button(at, true)]);
                            frame(&egui, &ctx, SIZE, vec![button(at, false)]);
                        }
                        assert!((ctx.get_param(id) - factory).abs() < 1e-3, "{name} was not restored");
                    }
                }
            }
        }
    }
}

/// What can be moved follows the pointer exactly, and sets what it is on:
/// the crest of the vibrato, the discs on the walls, the cymbal's star.
#[test]
fn handles_follow_the_pointer() {
    let (_, cell, k) = find(SIZE, P::Vibrato);
    let mut hs: Vec<(String, Handle)> = vec![("vibrato".into(), crest(split(k, cell).0))];
    for h in houses(plan(window(SIZE)).art) {
        hs.push((h.name().into(), h.sun));
        hs.extend(h.star().map(|s| ("cymbal".into(), s)));
    }
    assert_eq!(hs.len(), 9);
    for (name, h) in hs {
        let (params, ctx, egui) = editor();
        for id in h.ids() {
            params.set_normalized(id.into(), 0.4);
        }
        let from = h.pos(&ctx);
        // A little further along each range that it has.
        let by = |v: Option<(P, f32, f32)>| v.map_or(0.0, |(_, a, b)| 0.3 * (b - a));
        let by = vec2(by(h.x), by(h.y));
        drag(&egui, &ctx, SIZE, from, by);
        let to = h.pos(&ctx);
        assert!(to.distance(from + by) < 1.5, "{name}: dragged to {:?}, went to {to:?}", from + by);
        for id in h.ids() {
            assert!((ctx.get_param(id) - 0.7).abs() < 0.03, "{name}: {}", ctx.get_param(id));
        }
    }
}

/// Touch somebody and he goes home; touch the hole he left and he is back.
#[test]
fn musicians_come_and_go() {
    for h in houses(plan(window(SIZE)).art) {
        let (_, ctx, egui) = editor();
        let (crew, most) = h.crew();
        let count = |c: &Ctx| (c.get_param(crew) * most as f32).round() as usize;
        let was = count(&ctx);
        assert!(was > 0);
        // At the feet, out of the way of the disc.
        let feet = |i: usize| h.spots[i] - vec2(0.0, 0.12 * h.tall);
        click(&egui, &ctx, SIZE, feet(0));
        assert_eq!(count(&ctx), was - 1, "{}", h.name());
        click(&egui, &ctx, SIZE, feet(most - 1));
        assert_eq!(count(&ctx), was, "{}", h.name());
    }
}

/// The tabs of a small window change the group.
#[test]
fn tabs_answer() {
    let params = Arc::new(SecondBrassParams::new());
    let ctx = live(&params);
    let egui = egui::Context::default();
    let size = (480.0, 380.0);
    frame(&egui, &ctx, size, vec![]);
    let p = plan(window(size));
    let tabs = p.tabs.expect("tabs in a small window");
    click(&egui, &ctx, size, pos2(tabs.left() + 0.875 * tabs.width(), tabs.center().y));
    // The place is up: drag the room.
    let before = ctx.get_param(P::Room);
    let (_, cell, _) = find(size, P::Room);
    drag(&egui, &ctx, size, cell.center(), vec2(0.0, -40.0));
    let after = ctx.get_param(P::Room);
    assert!(after > before + 0.1, "room {before} -> {after}");
}

/// Every parameter has a place in the editor, and only one.
#[test]
fn every_parameter_has_a_control() {
    let mut ids: Vec<u32> = GROUPS.iter().flat_map(|g| g.items).flat_map(|i| i.ids).map(|(p, _)| (*p).into()).collect();
    for h in houses(plan(window(SIZE)).art) {
        let (level, pan) = h.mix();
        ids.extend([h.crew().0, level, pan].map(u32::from));
        if h.wall == Wall::Bass {
            ids.push(P::LvCymbal.into());
        }
    }
    ids.sort_unstable();
    let mut all: Vec<u32> = SecondBrassParams::new().param_infos().iter().map(|i| i.id).collect();
    all.sort_unstable();
    assert_eq!(ids, all);
}

/// What a frame costs before it reaches the graphics card.
/// `cargo test --release --lib --no-default-features editor_cost -- --ignored --nocapture`
#[test]
#[ignore = "a measurement"]
fn editor_cost() {
    use crate::params::store_f32;
    let (params, ctx, egui) = editor();
    for (name, sounding) in [("at rest", false), ("everybody playing", true)] {
        let mut best = f64::MAX;
        let mut size = (0, 0);
        for round in 0..200 {
            if sounding {
                for s in 0..params.ui.horns.len() {
                    store_f32(&params.ui.horns[s], 6.0 + (round % 7) as f32);
                    store_f32(&params.ui.notes[s], 58.0);
                }
                params.ui.drums.iter().for_each(|d| store_f32(d, 9.0));
            }
            let input = egui::RawInput { screen_rect: Some(window(SIZE)), time: Some(f64::from(round) / 30.0), focused: true, ..Default::default() };
            let t = std::time::Instant::now();
            let out = egui.run_ui(input, |ui| {
                secondbrass_ui(ui, &ctx);
            });
            let shapes = egui.tessellate(out.shapes, 2.0);
            best = best.min(t.elapsed().as_secs_f64());
            size = shapes.iter().fold((0, 0), |a, p| match &p.primitive {
                egui::epaint::Primitive::Mesh(m) => (a.0 + m.vertices.len(), a.1 + m.indices.len() / 3),
                egui::epaint::Primitive::Callback(_) => a,
            });
        }
        println!("{name}: {:.2} ms a frame, {} vertices, {} triangles", 1e3 * best, size.0, size.1);
    }
}
