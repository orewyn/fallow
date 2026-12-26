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
                libm::$sqrt(self)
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

float!(f64, floor, ceil, sqrt, sin, cos, log, pow, fmod);
float!(f32, floorf, ceilf, sqrtf, sinf, cosf, logf, powf, fmodf);
