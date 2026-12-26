//! Where to aim. Lips that open outwards play a little above the resonance
//! that holds them, by an amount that depends on the horn, the note and how
//! hard one blows. Real players learn this in the first years; the model
//! learned it from `secondbrass-render tune`, which wrote the table.

use super::mouth::Horn;

/// Strengths the table was made for: from hardly breathing to all there is.
pub const STRENGTHS: [f32; 5] = [-1.0, 0.0, 1.0, 2.0, 3.0];
/// Its lowest key, per horn.
pub const FIRST: [i32; 3] = [50, 33, 23];
pub const FIRST_TENOR: i32 = 42;

include!("tuning_table.rs");

/// The resonance to aim at, against the pitch wanted.
pub fn aim(h: Horn, key: f32, d: f32) -> f32 {
    at(TABLE[h as usize], key - FIRST[h as usize] as f32, d)
}

/// The same for the length of the tenor.
pub fn aim_tenor(key: f32, d: f32) -> f32 {
    at(TENOR, key - FIRST_TENOR as f32, d)
}

fn at(t: &[[f32; STRENGTHS.len()]], x: f32, d: f32) -> f32 {
    let x = x.clamp(0.0, (t.len() - 1) as f32 - 0.001);
    let y = (d - STRENGTHS[0]).clamp(0.0, (STRENGTHS.len() - 1) as f32 - 0.001);
    let (i, j) = (x as usize, y as usize);
    let (u, v) = (x - i as f32, y - j as f32);
    let row = |i: usize| t[i][j] * (1.0 - v) + t[i][j + 1] * v;
    row(i) * (1.0 - u) + row((i + 1).min(t.len() - 1)) * u
}
