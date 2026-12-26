//! Paper and scissors: the four palettes, the lettering, and the shapes
//! everything in the editor is cut from. Flat colours and crooked edges, no
//! shadows, no gradients, no outlines.

use egui::{Align2, Color32, FontFamily, FontId, Mesh, Painter, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};
use std::f32::consts::{PI, TAU};
use std::sync::Arc;

/// Lettering with a brush: renamed subsets of two open typefaces
/// (assets/secondbrass-lettering-OFL.txt).
const SCRIPT: &[u8] = include_bytes!("../../assets/secondbrass-script.ttf");
const BRUSH: &[u8] = include_bytes!("../../assets/secondbrass-brush.ttf");
const FACES: [(&str, &[u8]); 2] = [("secondbrass-script", SCRIPT), ("secondbrass-brush", BRUSH)];

const fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

/// The sheets of painted paper on the table. The place they play in sets
/// which.
pub struct Paper {
    /// The page the controls lie on, and a shade darker for holes in it.
    pub page: Color32,
    pub hole: Color32,
    /// Lettering; the names of things, a step behind their values; and what
    /// has no say at the moment.
    pub ink: Color32,
    pub dim: Color32,
    pub faint: Color32,
    /// The house-fronts: trombones, trumpets, tenor, sousaphone, snare,
    /// bass drum, claps. And what stands out on each: leaves, and the sun.
    pub wall: [Color32; 7],
    pub leaf: [Color32; 7],
    pub sun: [Color32; 7],
    /// Lettering on them.
    pub sign: [Color32; 7],
    /// The musicians, and brass.
    pub body: Color32,
    pub brass: [Color32; 7],
    /// What has been taken hold of.
    pub hot: Color32,
    /// Colours of the small sheets behind the controls, and of what is cut
    /// out and laid on them.
    pub sheet: [Color32; 5],
    pub cut: [Color32; 5],
}

const COBALT: Color32 = rgb(0x1F4FA3);
const DEEP: Color32 = rgb(0x17336E);
const SKY: Color32 = rgb(0x8CBFE0);
const JADE: Color32 = rgb(0x1E9A84);
const GRASS: Color32 = rgb(0x2F8A4C);
const OLIVE: Color32 = rgb(0x8E9A35);
const SUN: Color32 = rgb(0xF6BE2C);
const ORANGE: Color32 = rgb(0xEC7A28);
const RED: Color32 = rgb(0xDD3B2A);
const WINE: Color32 = rgb(0x8E1F3C);
const PINK: Color32 = rgb(0xEC7FA3);
const VIOLET: Color32 = rgb(0x6E4BA0);
const CREAM: Color32 = rgb(0xF7F0E0);
const SAND: Color32 = rgb(0xE9D8B4);
const COAL: Color32 = rgb(0x15120F);
const GREY: Color32 = rgb(0xA9B0AC);

pub const PAPERS: [Paper; 4] = [
    // A studio: morning, few colours.
    Paper {
        page: rgb(0xF9F5EA),
        hole: rgb(0xE9E2D0),
        ink: COAL,
        dim: rgb(0x5B5348),
        faint: rgb(0xB9AF9C),
        wall: [COBALT, SAND, SKY, rgb(0xE6A23C), rgb(0xD8694A), rgb(0xBFD0A2), PINK],
        leaf: [SKY, RED, CREAM, COBALT, CREAM, GRASS, CREAM],
        sun: [SUN, COBALT, RED, CREAM, SUN, RED, COBALT],
        sign: [CREAM, COAL, COAL, COAL, COAL, COAL, COAL],
        body: COAL,
        brass: [SUN, rgb(0xE0921F), CREAM, CREAM, SUN, CREAM, COBALT],
        hot: RED,
        sheet: [COBALT, rgb(0xE6A23C), rgb(0xD8694A), rgb(0x9DB97C), SKY],
        cut: [CREAM, COAL, CREAM, COAL, COBALT],
    },
    // A bar, late.
    Paper {
        page: rgb(0x1D1722),
        hole: rgb(0x120E16),
        ink: rgb(0xF7EDD8),
        dim: rgb(0xBDB0A8),
        faint: rgb(0x6A5C6A),
        wall: [rgb(0x54277A), rgb(0xA8213A), rgb(0x0F5B66), rgb(0xD2701C), rgb(0x24357F), WINE, JADE],
        leaf: [PINK, SUN, SUN, rgb(0x54277A), RED, ORANGE, SUN],
        sun: [SUN, PINK, RED, CREAM, SUN, SKY, PINK],
        sign: [CREAM, CREAM, CREAM, COAL, CREAM, CREAM, CREAM],
        body: rgb(0x120D14),
        brass: [SUN, SUN, SUN, CREAM, SUN, SUN, PINK],
        hot: rgb(0xFF5A3C),
        sheet: [rgb(0x54277A), rgb(0xA8213A), rgb(0x0F5B66), rgb(0xD2701C), rgb(0x24357F)],
        cut: [SUN, CREAM, SUN, COAL, PINK],
    },
    // The street, a Sunday.
    Paper {
        page: rgb(0xF8F1DF),
        hole: rgb(0xE7DDC4),
        ink: COAL,
        dim: rgb(0x5E5140),
        faint: rgb(0xBBAE93),
        wall: [COBALT, SUN, PINK, JADE, RED, VIOLET, SKY],
        leaf: [JADE, RED, DEEP, SUN, SUN, PINK, SUN],
        sun: [SUN, COBALT, CREAM, RED, CREAM, SUN, RED],
        sign: [CREAM, COAL, COAL, COAL, CREAM, CREAM, COAL],
        body: COAL,
        brass: [SUN, CREAM, SUN, SUN, SUN, SUN, RED],
        hot: RED,
        sheet: [COBALT, SUN, PINK, JADE, RED],
        cut: [SUN, COAL, CREAM, CREAM, CREAM],
    },
    // Under the interstate: concrete, and what people have painted on it.
    Paper {
        page: rgb(0xDADDD6),
        hole: rgb(0xC3C8C0),
        ink: rgb(0x14171A),
        dim: rgb(0x474E50),
        faint: rgb(0x98A09B),
        wall: [rgb(0x2B4B8A), GREY, ORANGE, rgb(0x4C6A67), OLIVE, rgb(0x30343A), SAND],
        leaf: [ORANGE, COBALT, CREAM, SUN, DEEP, ORANGE, ORANGE],
        sun: [CREAM, ORANGE, DEEP, ORANGE, CREAM, SUN, COBALT],
        sign: [CREAM, COAL, COAL, CREAM, COAL, CREAM, COAL],
        body: rgb(0x14171A),
        brass: [SUN, CREAM, CREAM, SUN, CREAM, SUN, COBALT],
        hot: rgb(0xD8381F),
        sheet: [rgb(0x2B4B8A), ORANGE, rgb(0x4C6A67), OLIVE, rgb(0x30343A)],
        cut: [SUN, COAL, CREAM, COAL, SUN],
    },
];

/// Sizes and colours every drawing needs.
#[derive(Clone, Copy)]
pub struct Look {
    /// The whole window: lettering is kept inside it.
    pub safe: Rect,
    /// Size of the controls, 1 = as drawn.
    pub s: f32,
    pub g: &'static Paper,
    /// The lettering is loaded.
    pub hand: bool,
}

impl Look {
    fn font(&self, face: usize, size: f32) -> FontId {
        if self.hand { FontId::new(size, FontFamily::Name(FACES[face].0.into())) } else { FontId::proportional(0.8 * size) }
    }
    /// The long brush: titles.
    pub fn script(&self, size: f32) -> FontId {
        self.font(0, (size * self.s).max(13.0))
    }
    /// The short one: names and values.
    pub fn brush(&self, size: f32) -> FontId {
        self.font(1, (size * self.s).max(13.0))
    }
}

/// Load the lettering once; it is there from the next pass on.
pub fn load_hand(ctx: &egui::Context) -> bool {
    let family = FontFamily::Name(FACES[0].0.into());
    if ctx.fonts(|f| f.definitions().families.contains_key(&family)) {
        return true;
    }
    let id = egui::Id::new("secondbrass-font");
    if !ctx.data(|d| d.get_temp::<bool>(id)).unwrap_or(false) {
        let mut defs = ctx.fonts(|f| f.definitions().clone());
        for (name, data) in FACES {
            defs.font_data.insert(name.into(), Arc::new(egui::FontData::from_static(data)));
            // Whatever the subset lacks comes from the standard faces.
            let mut chain = vec![name.to_owned()];
            chain.extend(defs.families.get(&FontFamily::Proportional).cloned().unwrap_or_default());
            defs.families.insert(FontFamily::Name(name.into()), chain);
        }
        ctx.set_fonts(defs);
        ctx.data_mut(|d| d.insert_temp(id, true));
        // Lay this very frame out again with the face in place.
        ctx.request_discard("lettering");
    }
    false
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

/// Too much alike for one to be seen on the other.
pub fn near(a: Color32, b: Color32) -> bool {
    let d = |x: u8, y: u8| (i32::from(x) - i32::from(y)).pow(2);
    d(a.r(), b.r()) + d(a.g(), b.g()) + d(a.b(), b.b()) < 100 * 100
}

/// Chance that is the same every time: 0..1.
pub fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B1) ^ 0x5bd1_e995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x85EB_CA77);
    x ^= x >> 13;
    (x & 0xFFFF) as f32 / 65535.0
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn between(a: Pos2, b: Pos2, t: f32) -> Pos2 {
    a + (b - a) * t
}

// ---------------------------------------------------------------------------
// Lettering: always measured, always inside the window.
// ---------------------------------------------------------------------------

/// Text no wider than `room` (cut with an ellipsis), pushed inside the
/// window. Returns its rectangle.
pub fn text(pt: &Painter, k: Look, at: Pos2, align: Align2, s: &str, font: FontId, col: Color32, room: f32) -> Rect {
    let mut job = egui::text::LayoutJob::simple_singleline(s.to_owned(), font, col);
    job.wrap.max_width = room.max(8.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    job.wrap.overflow_character = Some('…');
    let g = pt.layout_job(job);
    let mut r = align.anchor_size(at, g.size());
    let safe = k.safe.shrink(2.0);
    r = r.translate(vec2((safe.left() - r.left()).max(0.0) + (safe.right() - r.right()).min(0.0), (safe.top() - r.top()).max(0.0) + (safe.bottom() - r.bottom()).min(0.0)));
    pt.galley(r.min, g, col);
    r
}

/// A title: the long brush, pressed a little harder.
pub fn title(pt: &Painter, k: Look, at: Pos2, align: Align2, s: &str, size: f32, col: Color32, room: f32) -> Rect {
    let font = fit(pt, s, k.script(size), room);
    let w = 0.018 * font.size;
    // The script sits high in its line: letters without tails look centred.
    let at = at + vec2(0.0, 0.10 * font.size * f32::from(align.y() == egui::Align::Center));
    text(pt, k, at + vec2(w, 0.0), align, s, font.clone(), col, room);
    text(pt, k, at + vec2(0.0, w), align, s, font.clone(), col, room);
    text(pt, k, at, align, s, font, col, room)
}

pub fn width_of(pt: &Painter, s: &str, font: FontId) -> f32 {
    pt.layout_no_wrap(s.to_owned(), font, Color32::WHITE).size().x
}

/// The same lettering, smaller if the words would not fit otherwise. Below
/// 12 points it is cut instead.
pub fn fit(pt: &Painter, s: &str, font: FontId, room: f32) -> FontId {
    let w = width_of(pt, s, font.clone());
    if w <= room { font } else { FontId { size: (font.size * room / w).floor().max(12.0), ..font } }
}

// ---------------------------------------------------------------------------
// Scissors
// ---------------------------------------------------------------------------

/// `n` + 1 points of a curve given over 0..1.
pub fn curve(n: usize, f: impl Fn(f32) -> Pos2) -> Vec<Pos2> {
    (0..=n).map(|i| f(i as f32 / n as f32)).collect()
}

/// The paper between two cuts with as many points each. The cuts are drawn
/// over in the same colour, which smooths them.
pub fn ribbon(pt: &Painter, a: &[Pos2], b: &[Pos2], col: Color32) {
    let n = a.len().min(b.len());
    if n < 2 {
        return;
    }
    let mut m = Mesh::default();
    m.reserve_vertices(2 * n);
    m.reserve_triangles(2 * n);
    for i in 0..n {
        m.colored_vertex(a[i], col);
        m.colored_vertex(b[i], col);
        if i > 0 {
            let k = 2 * i as u32;
            m.add_triangle(k - 2, k - 1, k);
            m.add_triangle(k - 1, k + 1, k);
        }
    }
    pt.add(Shape::mesh(m));
    let edge = Stroke::new(1.0_f32, col);
    pt.add(Shape::line(a[..n].to_vec(), edge));
    pt.add(Shape::line(b[..n].to_vec(), edge));
}

/// A closed shape that can be seen whole from its centre.
pub fn blob(pt: &Painter, c: Pos2, rim: Vec<Pos2>, col: Color32) {
    let mut m = Mesh::default();
    let n = rim.len() as u32;
    m.colored_vertex(c, col);
    for p in &rim {
        m.colored_vertex(*p, col);
    }
    for i in 0..n {
        m.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    pt.add(Shape::mesh(m));
    pt.add(Shape::closed_line(rim, Stroke::new(1.0_f32, col)));
}

/// A limb: paper along a path, as wide as said at each point. What people,
/// horns and leaves are made of.
pub fn limb(pt: &Painter, path: &[Pos2], wide: impl Fn(f32) -> f32, col: Color32) {
    let n = path.len();
    if n < 2 {
        return;
    }
    let (mut a, mut b) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for i in 0..n {
        let d = (path[(i + 1).min(n - 1)] - path[i.saturating_sub(1)]).normalized();
        let w = 0.5 * wide(i as f32 / (n - 1) as f32) * vec2(-d.y, d.x);
        a.push(path[i] + w);
        b.push(path[i] - w);
    }
    ribbon(pt, &a, &b, col);
    // Round ends.
    for (p, u) in [(path[0], 0.0), (path[n - 1], 1.0)] {
        let r = 0.5 * wide(u);
        if r > 0.8 {
            pt.circle_filled(p, r, col);
        }
    }
}

/// A path through three or four points, without corners.
pub fn bend(p: &[Pos2], n: usize) -> Vec<Pos2> {
    // Catmull and Rom, with the ends doubled.
    let k = p.len() - 1;
    curve(n, |u| {
        let x = u * k as f32;
        let i = (x as usize).min(k - 1);
        let t = x - i as f32;
        let at = |j: isize| p[j.clamp(0, k as isize) as usize].to_vec2();
        let i = i as isize;
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        (0.5 * ((2.0 * b) + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t)).to_pos2()
    })
}

/// A sheet of painted paper: a rectangle cut by eye.
pub fn sheet(pt: &Painter, r: Rect, seed: u32, col: Color32) {
    // Off by a few points at most, whatever its size.
    let e = (0.030 * r.width().min(r.height())).clamp(0.8, 4.5);
    let h = |i: u32| (hash(seed * 31 + i) - 0.5) * 2.0 * e;
    let corner = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()];
    let mut p = Vec::with_capacity(12);
    for i in 0..4usize {
        let (a, b) = (corner[i], corner[(i + 1) % 4]);
        p.push(a + vec2(h(i as u32), h(i as u32 + 10)));
        // The scissors are opened again twice on the way.
        for (j, u) in [(0, 0.36), (1, 0.70)] {
            let n = i as u32 * 2 + j;
            p.push(between(a, b, u + 0.04 * hash(seed + n)) + vec2(h(n + 20), h(n + 40)) * 0.55);
        }
    }
    blob(pt, r.center(), p, col);
}

/// A disc cut by eye: a dozen straight cuts and more, never quite round.
pub fn disc(pt: &Painter, c: Pos2, r: f32, seed: u32, col: Color32) {
    let n = 22;
    let rim = (0..n)
        .map(|i| {
            let a = TAU * i as f32 / n as f32;
            c + r * (1.0 + 0.045 * (hash(seed * 7 + i) - 0.5) + 0.022 * (2.0 * a + 6.0 * hash(seed)).sin()) * vec2(a.cos(), a.sin())
        })
        .collect();
    blob(pt, c, rim, col);
}

/// A star of `n` points: `out` and `inn` its radii.
pub fn burst(pt: &Painter, c: Pos2, n: usize, inn: f32, out: impl Fn(usize) -> f32, turn: f32, col: Color32) {
    let rim = (0..2 * n)
        .map(|i| {
            let a = turn + PI * i as f32 / n as f32;
            c + if i % 2 == 0 { out(i / 2) } else { inn } * vec2(a.cos(), a.sin())
        })
        .collect();
    blob(pt, c, rim, col);
}

/// A frond of weed: a stem with fingers on either side, `grown` 0 … 1.
pub fn frond(pt: &Painter, root: Pos2, along: Vec2, wide: f32, fingers: usize, grown: f32, seed: u32, col: Color32) {
    let g = grown.clamp(0.0, 1.0);
    if g < 0.02 {
        return;
    }
    let side = vec2(-along.y, along.x).normalized();
    let lean = 0.22 * (hash(seed + 3) - 0.5);
    let stem = |u: f32| root + along * u * g + side * along.length() * lean * (u * u) * g;
    let thick = 0.16 * wide;
    limb(pt, &curve(10, stem), |u| thick * (1.0 - 0.55 * u), col);
    for i in 0..fingers {
        let u = (i as f32 + 0.6) / (fingers as f32 + 0.15);
        for (j, s) in [-1.0f32, 1.0].into_iter().enumerate() {
            let q = hash(seed * 13 + 2 * i as u32 + j as u32);
            // Fingers open one after the other, from the root.
            let open = ((g * 1.5 - 0.5 * u) * 1.1).clamp(0.0, 1.0);
            let long = 0.5 * wide * (0.70 + 0.45 * q) * (1.0 - 0.45 * (2.0 * u - 0.9).powi(2)) * open;
            if long < 1.0 {
                continue;
            }
            let from = stem(u - 0.03 * s);
            let dir = (s * side + along.normalized() * (0.55 + 0.35 * q)).normalized();
            let tip = from + dir * long;
            let mid = between(from, tip, 0.55) - along.normalized() * 0.10 * long;
            limb(pt, &bend(&[from, mid, tip], 8), |v| thick * (0.75 + 0.75 * (PI * (0.15 + 0.70 * v)).sin()), col);
        }
    }
    // The last finger is the stem's own.
    let tip = stem(1.0);
    pt.circle_filled(tip, 0.42 * thick, col);
}

pub fn chevron(pt: &Painter, c: Pos2, dir: f32, r: f32, col: Color32) {
    let p = |x: f32, y: f32| c + vec2(dir * x * r, y * r);
    ribbon(pt, &[p(-0.75, -1.05), p(0.75, 0.0), p(-0.75, 1.05)], &[p(-0.95, -0.62), p(0.05, 0.0), p(-0.95, 0.62)], col);
}

/// Rectangle by its middle.
pub fn around(c: Pos2, w: f32, h: f32) -> Rect {
    Rect::from_center_size(c, vec2(w, h))
}

/// `u` across and `v` down a rectangle.
pub fn at(r: Rect, u: f32, v: f32) -> Pos2 {
    pos2(lerp(r.left(), r.right(), u), lerp(r.top(), r.bottom(), v))
}
