//! The plan: what is on the page, and where everything goes in a window of
//! a given size. Nothing here has a fixed place.

use crate::params::SecondBrassParamsParamId as P;
use egui::{Rect, pos2, vec2};

/// How a control looks and what one does with it. Those of several
/// parameters are drawn as one thing with several handles.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    // The keyboard.
    /// One of a few names, with a step either way.
    Pages,
    /// This or that.
    Either,
    /// The keyboard, cut in two.
    Cut,
    Bow,
    /// Big and small.
    Pair,
    /// A band of stripes.
    Stripes,
    Hand,
    // How they play.
    Burst,
    Tongue,
    /// From a step to a smear.
    Smear,
    Dip,
    Falling,
    /// Vibrato: how far, how fast.
    Wave,
    Teeth,
    /// Hit, drop, grow.
    Swell,
    /// Squares in a row, or not.
    Scatter,
    Puff,
    /// A wave that leans until it breaks.
    Shock,
    Bell,
    Fork,
    // The drums.
    Drum,
    Pillow,
    Snare,
    Wires,
    Cymbal,
    // Where.
    Arches,
    Road,
    /// Two sheets into one.
    Overlap,
    Ladder,
}

pub struct Item {
    pub kind: Kind,
    /// Cells it takes, side by side.
    pub span: usize,
    pub ids: &'static [(P, &'static str)],
}

const fn item(kind: Kind, span: usize, ids: &'static [(P, &'static str)]) -> Item {
    Item { kind, span, ids }
}

pub struct Group {
    pub title: &'static str,
    pub items: &'static [Item],
}

/// Everything but the band itself: who is out, how loud and where they
/// stand is for the picture to say.
pub const GROUPS: [Group; 4] = [
    Group {
        title: "Keys",
        items: &[
            item(Kind::Pages, 3, &[(P::Role, "Keyboard")]),
            item(Kind::Either, 2, &[(P::Voicing, "Voicing")]),
            item(Kind::Either, 2, &[(P::Overlap, "Overlap")]),
            item(Kind::Pair, 1, &[(P::Octaves, "Octaves")]),
            item(Kind::Cut, 1, &[(P::Split, "Split")]),
            item(Kind::Bow, 1, &[(P::BendRange, "Bend")]),
            item(Kind::Stripes, 1, &[(P::Channels, "Channels")]),
            item(Kind::Hand, 1, &[(P::Mpe, "MPE")]),
        ],
    },
    Group {
        title: "Playing",
        items: &[
            item(Kind::Burst, 1, &[(P::Blow, "Blow")]),
            item(Kind::Tongue, 1, &[(P::Tongue, "Tongue")]),
            item(Kind::Smear, 1, &[(P::Slide, "Slide")]),
            item(Kind::Dip, 1, &[(P::Scoop, "Scoop")]),
            item(Kind::Falling, 1, &[(P::Fall, "Fall")]),
            item(Kind::Wave, 2, &[(P::Vibrato, "Vibrato"), (P::Rate, "Rate")]),
            item(Kind::Teeth, 1, &[(P::Growl, "Growl")]),
            item(Kind::Swell, 1, &[(P::Swell, "Swell")]),
            item(Kind::Scatter, 1, &[(P::Loose, "Loose")]),
            item(Kind::Puff, 1, &[(P::Air, "Air")]),
            item(Kind::Shock, 1, &[(P::Edge, "Brass")]),
            item(Kind::Bell, 1, &[(P::Aim, "Aim")]),
            item(Kind::Fork, 1, &[(P::A4, "Pitch")]),
        ],
    },
    Group {
        title: "Drums",
        items: &[item(Kind::Drum, 1, &[(P::DrumTune, "Bass")]), item(Kind::Pillow, 1, &[(P::Muffle, "Muffle")]), item(Kind::Snare, 1, &[(P::SnareTune, "Snare")]), item(Kind::Wires, 1, &[(P::Wires, "Wires")]), item(Kind::Cymbal, 1, &[(P::Ring, "Cymbal")])],
    },
    Group {
        title: "Place",
        items: &[item(Kind::Pages, 3, &[(P::Place, "Place")]), item(Kind::Arches, 1, &[(P::Room, "Room")]), item(Kind::Road, 1, &[(P::Far, "Distance")]), item(Kind::Overlap, 1, &[(P::Glue, "Glue")]), item(Kind::Ladder, 1, &[(P::Output, "Output")])],
    },
];

pub const GAP: f32 = 10.0;
/// Free paint at either end of a line of controls.
const MARGIN: f32 = 6.0;
const HEADER: f32 = 46.0;
const CELL_W: f32 = 56.0;
pub const CELL_H: f32 = 94.0;
pub const TITLE_H: f32 = 28.0;
/// A cell is never narrower than this: a finger, and the longest name.
pub const MIN_CELL: f32 = 48.0;
const MIN_S: f32 = 0.87;

/// Break a group into `rows` lines, in order, as evenly as it goes. Returns
/// where each line starts, and the widest of them in cells.
pub fn lines(g: usize, rows: usize) -> (Vec<usize>, usize) {
    let span: Vec<usize> = GROUPS[g].items.iter().map(|i| i.span).collect();
    let n = span.len();
    let rows = rows.min(n);
    let sum = |a: usize, b: usize| span[a..b].iter().sum::<usize>();
    // best[r][j]: (widest line, sum of squares) of the first j items in r lines.
    let none = (usize::MAX, usize::MAX);
    let mut best = vec![vec![(none, 0usize); n + 1]; rows + 1];
    best[0][0].0 = (0, 0);
    for r in 1..=rows {
        for j in r..=n {
            for i in r - 1..j {
                let ((w, q), _) = best[r - 1][i];
                if w == usize::MAX {
                    continue;
                }
                let s = sum(i, j);
                let c = (w.max(s), q + s * s);
                if c < best[r][j].0 {
                    best[r][j] = (c, i);
                }
            }
        }
    }
    let mut starts = vec![0; rows];
    let mut j = n;
    for r in (1..=rows).rev() {
        j = best[r][j].1;
        starts[r - 1] = j;
    }
    (starts, best[rows][n].0.0)
}

/// A group with a place, and the places of its controls.
pub struct Placed {
    pub g: usize,
    pub r: Rect,
    pub cells: Vec<(&'static Item, Rect)>,
}

impl Placed {
    /// Group `g` in `r`: under `title_h` for its name, `rows` lines of
    /// `row_h`. Lines with room to spare share it out.
    fn new(g: usize, r: Rect, title_h: f32, rows: usize, row_h: f32) -> Self {
        let items = GROUPS[g].items;
        let (starts, _) = lines(g, rows);
        let mut cells = Vec::with_capacity(items.len());
        for (l, &a) in starts.iter().enumerate() {
            let b = starts.get(l + 1).copied().unwrap_or(items.len());
            let unit = (r.width() - 2.0 * MARGIN) / items[a..b].iter().map(|i| i.span).sum::<usize>() as f32;
            let mut x = r.left() + MARGIN;
            let y = r.top() + title_h + l as f32 * row_h;
            for it in &items[a..b] {
                let w = unit * it.span as f32;
                cells.push((it, Rect::from_min_size(pos2(x, y), vec2(w, row_h - 2.0))));
                x += w;
            }
        }
        Self { g, r, cells }
    }
}

pub struct Plan {
    /// The window this was made for.
    pub win: Rect,
    pub header: Rect,
    /// The picture; may be empty in very small windows.
    pub art: Rect,
    pub tabs: Option<Rect>,
    /// All groups share one place when they are behind tabs.
    pub groups: Vec<Placed>,
    pub s: f32,
    pub title_h: f32,
}

/// Bands of groups, and how many lines of controls each of them gets.
const SHAPES: [&[(&[usize], usize)]; 9] = [
    &[(&[1, 2], 1), (&[0, 3], 1)],
    &[(&[1], 1), (&[0, 2, 3], 1)],
    &[(&[0, 1, 2, 3], 1)],
    &[(&[1, 2], 2), (&[0, 3], 2)],
    &[(&[0, 1, 2, 3], 2)],
    &[(&[1], 2), (&[0], 2), (&[2, 3], 1)],
    &[(&[1, 2], 3), (&[0, 3], 3)],
    &[(&[1], 1), (&[0], 1), (&[2, 3], 1)],
    &[(&[1], 2), (&[2, 3], 2), (&[0], 2)],
];

/// Of all the arrangements and sizes that fit, the one that balances large
/// controls against a large picture. If none fits, one group at a time.
/// It takes a while to look at them all: keep the result until the window
/// changes.
pub fn plan(win: Rect) -> Plan {
    let head_h = HEADER.min(0.13 * win.height()).max(36.0);
    let header = Rect::from_min_size(win.min, vec2(win.width(), head_h));
    let inner = Rect::from_min_max(pos2(win.left() + GAP, header.bottom()), pos2(win.right() - GAP, win.bottom() - GAP));
    let (w, h) = (inner.width(), inner.height());
    // Width that is not controls, for `n` groups side by side.
    let around = |n: usize| 2.0 * MARGIN * n as f32 + GAP * (n - 1) as f32;
    let band = |rows: usize, s: f32| (TITLE_H + rows as f32 * CELL_H) * s + GAP;
    let mut best: Option<(f32, usize, f32)> = None;
    let mut s = MIN_S;
    while s < 1.8 {
        for (i, shape) in SHAPES.iter().enumerate() {
            let mut tall = 0.0;
            let mut fits = true;
            for (gs, rows) in *shape {
                let cols: usize = gs.iter().map(|&g| lines(g, *rows).1).sum();
                fits &= cols as f32 * CELL_W * s + around(gs.len()) <= w;
                tall += band(*rows, s);
            }
            let art = h - tall;
            if !fits || art < 130.0 || art < 0.30 * h {
                continue;
            }
            // A picture much taller than it is wide says no more.
            let score = s.min(1.5) * (0.55 + (art / h).min(0.62 * w / h));
            if best.is_none_or(|b| score > b.0) {
                best = Some((score, i, s));
            }
        }
        s += 0.02;
    }
    if let Some((_, i, s)) = best {
        let tall: f32 = SHAPES[i].iter().map(|(_, rows)| band(*rows, s)).sum();
        let art = Rect::from_min_max(pos2(win.left(), inner.top()), pos2(win.right(), inner.bottom() - tall));
        let mut y = art.bottom() + GAP;
        let mut groups = Vec::new();
        for (gs, rows) in SHAPES[i] {
            let ph = band(*rows, s) - GAP;
            let cols: Vec<usize> = gs.iter().map(|&g| lines(g, *rows).1).collect();
            let unit = (w - around(gs.len())) / cols.iter().sum::<usize>() as f32;
            let mut x = inner.left();
            for (&g, &c) in gs.iter().zip(&cols) {
                let pw = unit * c as f32 + 2.0 * MARGIN;
                groups.push(Placed::new(g, Rect::from_min_size(pos2(x, y), vec2(pw, ph)), TITLE_H * s, *rows, CELL_H * s));
                x += pw + GAP;
            }
            y += ph + GAP;
        }
        return Plan { win, header, art, tabs: None, groups, s, title_h: TITLE_H * s };
    }
    // Tabs: the tab is the title. As few lines as the width allows; the
    // picture gets what the largest group leaves.
    let tab_h = 34.0;
    let need = |s: f32| (0..4).map(|g| (1..=6).find(|&r| lines(g, r).1 as f32 * (CELL_W * s).max(MIN_CELL) + 2.0 * MARGIN <= w).unwrap_or(6)).collect::<Vec<_>>();
    let mut pick: Option<(f32, f32)> = None;
    let mut s = MIN_S;
    while s < 1.7 {
        let rows = need(s).into_iter().max().unwrap_or(1);
        let art = h - tab_h - GAP - rows as f32 * CELL_H * s;
        if art >= 72.0 {
            let score = s.min(1.4) * (0.5 + art / h);
            if pick.is_none_or(|p| score > p.0) {
                pick = Some((score, s));
            }
        }
        s += 0.02;
    }
    let s = pick.map_or(MIN_S, |p| p.1);
    let rows = need(s);
    let most = rows.iter().copied().max().unwrap_or(1) as f32;
    // Too small for a picture as well: squeeze the lines.
    let row_h = (CELL_H * s).min((h - tab_h - GAP) / most);
    let tall = tab_h + GAP + most * row_h;
    let art = Rect::from_min_max(pos2(win.left(), inner.top()), pos2(win.right(), (inner.bottom() - tall).max(inner.top())));
    let tabs = Rect::from_min_size(pos2(inner.left(), art.bottom() + 2.0), vec2(w, tab_h));
    let body = Rect::from_min_max(pos2(inner.left(), tabs.bottom() + 4.0), inner.max);
    // Fewer controls than on the fullest page: more lines, so that each has
    // more room, as long as the lines stay as high as they were.
    let groups = (0..4)
        .map(|g| {
            let room = |r: usize| (body.width() / lines(g, r).1 as f32).min(body.height() / r as f32 - 0.33 * CELL_H * s);
            let rows = (rows[g]..=6).filter(|&r| body.height() / r as f32 >= 0.99 * row_h).max_by(|a, b| room(*a).total_cmp(&room(*b))).unwrap_or(rows[g]);
            Placed::new(g, body, 0.0, rows, body.height() / rows as f32)
        })
        .collect();
    Plan { win, header, art, tabs: Some(tabs), groups, s, title_h: 0.0 }
}
