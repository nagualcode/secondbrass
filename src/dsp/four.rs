//! Four horns that go through the processor together.
//!
//! The loops of the horns keep too many values alive for the compiler to
//! find the vectors by itself, so this type spells them out: SSE2 on every
//! 64-bit PC, NEON on every ARM, plain arrays anywhere else. Same
//! operations, same order, same rounding on all of them; no fused
//! multiply-add, so a take sounds the same on every machine.

use std::ops::{Add, AddAssign, Div, Mul, Sub};

#[cfg(target_arch = "aarch64")]
use std::arch::aarch64::*;
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

#[cfg(target_arch = "x86_64")]
type Raw = __m128;
#[cfg(target_arch = "aarch64")]
type Raw = float32x4_t;
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
type Raw = [f32; 4];

#[derive(Clone, Copy)]
pub struct F4(Raw);

/// One implementation per kind of processor, chosen when compiling.
/// SAFETY of all of them: the instructions are part of the base set of the
/// architecture, and every pointer comes from a reference to four floats.
macro_rules! per_cpu {
    (x86: $x:expr, arm: $a:expr, plain: $p:expr) => {{
        #[cfg(target_arch = "x86_64")]
        #[allow(unused_unsafe)]
        let r = unsafe { $x };
        #[cfg(target_arch = "aarch64")]
        #[allow(unused_unsafe)]
        let r = unsafe { $a };
        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        let r = $p;
        r
    }};
}

impl Default for F4 {
    fn default() -> Self {
        Self::splat(0.0)
    }
}

impl F4 {
    #[inline(always)]
    pub fn splat(v: f32) -> Self {
        Self(per_cpu!(x86: _mm_set1_ps(v), arm: vdupq_n_f32(v), plain: [v; 4]))
    }

    #[inline(always)]
    pub fn new(v: [f32; 4]) -> Self {
        Self(per_cpu!(x86: _mm_loadu_ps(v.as_ptr()), arm: vld1q_f32(v.as_ptr()), plain: v))
    }

    #[inline(always)]
    pub fn array(self) -> [f32; 4] {
        let mut v = [0.0f32; 4];
        per_cpu!(x86: _mm_storeu_ps(v.as_mut_ptr(), self.0), arm: vst1q_f32(v.as_mut_ptr(), self.0), plain: v = self.0);
        v
    }

    #[inline(always)]
    pub fn max(self, b: Self) -> Self {
        Self(per_cpu!(
            x86: _mm_max_ps(self.0, b.0),
            arm: vmaxq_f32(self.0, b.0),
            plain: std::array::from_fn(|i| if self.0[i] > b.0[i] { self.0[i] } else { b.0[i] })
        ))
    }

    #[inline(always)]
    pub fn min(self, b: Self) -> Self {
        Self(per_cpu!(
            x86: _mm_min_ps(self.0, b.0),
            arm: vminq_f32(self.0, b.0),
            plain: std::array::from_fn(|i| if self.0[i] < b.0[i] { self.0[i] } else { b.0[i] })
        ))
    }

    #[inline(always)]
    pub fn abs(self) -> Self {
        Self(per_cpu!(
            x86: _mm_andnot_ps(_mm_set1_ps(-0.0), self.0),
            arm: vabsq_f32(self.0),
            plain: self.0.map(f32::abs)
        ))
    }

    #[inline(always)]
    pub fn sqrt(self) -> Self {
        Self(per_cpu!(x86: _mm_sqrt_ps(self.0), arm: vsqrtq_f32(self.0), plain: self.0.map(f32::sqrt)))
    }

    /// This, with the sign of `s`.
    #[inline(always)]
    pub fn signed(self, s: Self) -> Self {
        Self(per_cpu!(
            x86: _mm_or_ps(_mm_andnot_ps(_mm_set1_ps(-0.0), self.0), _mm_and_ps(_mm_set1_ps(-0.0), s.0)),
            arm: vbslq_f32(vdupq_n_u32(0x8000_0000), s.0, self.0),
            plain: std::array::from_fn(|i| self.0[i].copysign(s.0[i]))
        ))
    }

    /// `self` in the lanes where `x` is below zero, 0 in the others.
    #[inline(always)]
    pub fn where_negative(self, x: Self) -> Self {
        Self(per_cpu!(
            x86: _mm_and_ps(self.0, _mm_cmplt_ps(x.0, _mm_setzero_ps())),
            arm: vreinterpretq_f32_u32(vandq_u32(vreinterpretq_u32_f32(self.0), vcltzq_f32(x.0))),
            plain: std::array::from_fn(|i| if x.0[i] < 0.0 { self.0[i] } else { 0.0 })
        ))
    }
}

macro_rules! op {
    ($t:ident, $f:ident, $x:ident, $a:ident, $o:tt) => {
        impl $t for F4 {
            type Output = Self;
            #[inline(always)]
            fn $f(self, b: Self) -> Self {
                Self(per_cpu!(x86: $x(self.0, b.0), arm: $a(self.0, b.0), plain: std::array::from_fn(|i| self.0[i] $o b.0[i])))
            }
        }
    };
}
op!(Add, add, _mm_add_ps, vaddq_f32, +);
op!(Sub, sub, _mm_sub_ps, vsubq_f32, -);
op!(Mul, mul, _mm_mul_ps, vmulq_f32, *);
op!(Div, div, _mm_div_ps, vdivq_f32, /);

impl AddAssign for F4 {
    #[inline(always)]
    fn add_assign(&mut self, b: Self) {
        *self = *self + b;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_operation_does_what_the_arrays_say() {
        let (a, b) = ([1.5f32, -2.25, 0.0, 7.0e-3], [-4.0f32, 0.3, 1.0e8, 0.5]);
        let (x, y) = (F4::new(a), F4::new(b));
        let each = |f: fn(f32, f32) -> f32| -> [f32; 4] { std::array::from_fn(|i| f(a[i], b[i])) };
        assert_eq!((x + y).array(), each(|p, q| p + q));
        assert_eq!((x - y).array(), each(|p, q| p - q));
        assert_eq!((x * y).array(), each(|p, q| p * q));
        assert_eq!((x / y).array(), each(|p, q| p / q));
        assert_eq!(x.max(y).array(), each(f32::max));
        assert_eq!(x.min(y).array(), each(f32::min));
        assert_eq!(x.abs().array(), a.map(f32::abs));
        assert_eq!(x.abs().sqrt().array(), a.map(|v| v.abs().sqrt()));
        assert_eq!(x.signed(y).array(), each(f32::copysign));
        assert_eq!(x.where_negative(y).array(), each(|p, q| if q < 0.0 { p } else { 0.0 }));
    }
}
