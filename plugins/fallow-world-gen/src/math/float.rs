//! The float functions that `std` has and `core` does not, from `libm`.

/// The methods of `f64` and `f32` that need `std`, with the same names.
#[cfg_attr(
    not(target_arch = "wasm32"),
    allow(dead_code, reason = "natively the floats of `std` are there")
)]
pub(crate) trait Float {
    fn floor(self) -> Self;
    fn ceil(self) -> Self;
    fn sqrt(self) -> Self;
    fn sin(self) -> Self;
    fn cos(self) -> Self;
    fn ln(self) -> Self;
    fn powf(self, to: Self) -> Self;
    fn rem_euclid(self, by: Self) -> Self;
}

macro_rules! float {
    ($type:ty, $floor:ident, $ceil:ident, $sqrt:ident, $sin:ident, $cos:ident,
     $ln:ident, $pow:ident, $rem:ident) => {
        impl Float for $type {
            fn floor(self) -> Self {
                libm::$floor(self)
            }
            fn ceil(self) -> Self {
                libm::$ceil(self)
            }
            fn sqrt(self) -> Self {
                roots::$sqrt(self)
            }
            fn sin(self) -> Self {
                libm::$sin(self)
            }
            fn cos(self) -> Self {
                libm::$cos(self)
            }
            fn ln(self) -> Self {
                libm::$ln(self)
            }
            fn powf(self, to: Self) -> Self {
                libm::$pow(self, to)
            }
            fn rem_euclid(self, by: Self) -> Self {
                let rest = libm::$rem(self, by);
                if rest < 0.0 { rest + by.abs() } else { rest }
            }
        }
    };
}

/// `core` has no `sqrt` method, and `libm` computes it in software in WebAssembly. These
/// compile to the instruction `f64.sqrt` or `f32.sqrt`, which rounds as IEEE 754 says, so
/// the result is that of `libm` bit for bit.
#[cfg(target_arch = "wasm32")]
mod roots {
    use core::arch::wasm32 as arch;

    #[target_feature(enable = "simd128")]
    pub(super) fn sqrt(x: f64) -> f64 {
        arch::f64x2_extract_lane::<0>(arch::f64x2_sqrt(arch::f64x2_splat(x)))
    }

    #[target_feature(enable = "simd128")]
    pub(super) fn sqrtf(x: f32) -> f32 {
        arch::f32x4_extract_lane::<0>(arch::f32x4_sqrt(arch::f32x4_splat(x)))
    }
}

// Natively `std` has its own `sqrt`, and only the unused trait below needs a name.
#[cfg(not(target_arch = "wasm32"))]
use libm as roots;

float!(f64, floor, ceil, sqrt, sin, cos, log, pow, fmod);
float!(f32, floorf, ceilf, sqrtf, sinf, cosf, logf, powf, fmodf);
