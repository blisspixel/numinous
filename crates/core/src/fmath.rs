//! Deterministic pure-Rust floating-point math (`#559`).
//!
//! Rust documents `f64`/`f32` transcendental methods as having unspecified
//! platform-dependent precision (`glibc` vs `ucrt` vs Apple `libSystem`), which
//! lets chaotic rooms and audio/receipt outputs diverge across machines.
//! Routing every transcendental call in `numinous-core` (and faces where needed)
//! through [`libm`] plus deterministic square-and-multiply integer powers keeps
//! renders, sounds, scorecards, and Encounter Receipts bit-exact across OSes.

/// Sine in radians (`libm::sin`).
#[inline]
#[must_use]
pub fn sin(x: f64) -> f64 {
    libm::sin(x)
}

/// Cosine in radians (`libm::cos`).
#[inline]
#[must_use]
pub fn cos(x: f64) -> f64 {
    libm::cos(x)
}

/// Simultaneous `(sin(x), cos(x))` in radians (`libm::sincos`).
#[inline]
#[must_use]
pub fn sin_cos(x: f64) -> (f64, f64) {
    libm::sincos(x)
}

/// Tangent in radians (`libm::tan`).
#[inline]
#[must_use]
pub fn tan(x: f64) -> f64 {
    libm::tan(x)
}

/// Arcsine in radians (`libm::asin`).
#[inline]
#[must_use]
pub fn asin(x: f64) -> f64 {
    libm::asin(x)
}

/// Arccosine in radians (`libm::acos`).
#[inline]
#[must_use]
pub fn acos(x: f64) -> f64 {
    libm::acos(x)
}

/// Arctangent in radians (`libm::atan`).
#[inline]
#[must_use]
pub fn atan(x: f64) -> f64 {
    libm::atan(x)
}

/// Four-quadrant arctangent `atan2(y, x)` (`libm::atan2`).
#[inline]
#[must_use]
pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}

/// Hyperbolic sine (`libm::sinh`).
#[inline]
#[must_use]
pub fn sinh(x: f64) -> f64 {
    libm::sinh(x)
}

/// Hyperbolic cosine (`libm::cosh`).
#[inline]
#[must_use]
pub fn cosh(x: f64) -> f64 {
    libm::cosh(x)
}

/// Hyperbolic tangent (`libm::tanh`).
#[inline]
#[must_use]
pub fn tanh(x: f64) -> f64 {
    libm::tanh(x)
}

/// Natural exponential `e^x` (`libm::exp`).
#[inline]
#[must_use]
pub fn exp(x: f64) -> f64 {
    libm::exp(x)
}

/// Base-2 exponential `2^x` (`libm::exp2`).
#[inline]
#[must_use]
pub fn exp2(x: f64) -> f64 {
    libm::exp2(x)
}

/// Exponential minus one `e^x - 1` (`libm::expm1`).
#[inline]
#[must_use]
pub fn exp_m1(x: f64) -> f64 {
    libm::expm1(x)
}

/// Natural logarithm `ln(x)` (`libm::log`).
#[inline]
#[must_use]
pub fn ln(x: f64) -> f64 {
    libm::log(x)
}

/// Natural logarithm of `1 + x` (`libm::log1p`).
#[inline]
#[must_use]
pub fn ln_1p(x: f64) -> f64 {
    libm::log1p(x)
}

/// Base-2 logarithm (`libm::log2`).
#[inline]
#[must_use]
pub fn log2(x: f64) -> f64 {
    libm::log2(x)
}

/// Base-10 logarithm (`libm::log10`).
#[inline]
pub fn log10(x: f64) -> f64 {
    libm::log10(x)
}

/// Real power `base^exp` (`libm::pow`).
#[inline]
#[must_use]
pub fn powf(base: f64, exp: f64) -> f64 {
    libm::pow(base, exp)
}

/// Deterministic square-and-multiply integer power `base^exp`.
#[inline]
#[must_use]
pub fn powi(mut base: f64, exp: i32) -> f64 {
    if exp == 0 {
        return 1.0;
    }
    let mut e = exp.unsigned_abs();
    let mut acc = 1.0_f64;
    loop {
        if (e & 1) != 0 {
            acc *= base;
        }
        e >>= 1;
        if e == 0 {
            break;
        }
        base *= base;
    }
    if exp < 0 { 1.0 / acc } else { acc }
}

/// Euclidean hypotenuse `sqrt(x^2 + y^2)` without spurious overflow (`libm::hypot`).
#[inline]
#[must_use]
pub fn hypot(x: f64, y: f64) -> f64 {
    libm::hypot(x, y)
}

/// Cube root (`libm::cbrt`).
#[inline]
#[must_use]
pub fn cbrt(x: f64) -> f64 {
    libm::cbrt(x)
}

/// Single-precision sine in radians (`libm::sinf`).
#[inline]
#[must_use]
pub fn sin_f32(x: f32) -> f32 {
    libm::sinf(x)
}

/// Single-precision cosine in radians (`libm::cosf`).
#[inline]
#[must_use]
pub fn cos_f32(x: f32) -> f32 {
    libm::cosf(x)
}

/// Single-precision simultaneous `(sin(x), cos(x))` (`libm::sincosf`).
#[inline]
#[must_use]
pub fn sin_cos_f32(x: f32) -> (f32, f32) {
    libm::sincosf(x)
}

/// Single-precision tangent (`libm::tanf`).
#[inline]
#[must_use]
pub fn tan_f32(x: f32) -> f32 {
    libm::tanf(x)
}

/// Single-precision arcsine (`libm::asinf`).
#[inline]
#[must_use]
pub fn asin_f32(x: f32) -> f32 {
    libm::asinf(x)
}

/// Single-precision arccosine (`libm::acosf`).
#[inline]
#[must_use]
pub fn acos_f32(x: f32) -> f32 {
    libm::acosf(x)
}

/// Single-precision arctangent (`libm::atanf`).
#[inline]
#[must_use]
pub fn atan_f32(x: f32) -> f32 {
    libm::atanf(x)
}

/// Single-precision four-quadrant arctangent (`libm::atan2f`).
#[inline]
#[must_use]
pub fn atan2_f32(y: f32, x: f32) -> f32 {
    libm::atan2f(y, x)
}

/// Single-precision hyperbolic sine (`libm::sinhf`).
#[inline]
#[must_use]
pub fn sinh_f32(x: f32) -> f32 {
    libm::sinhf(x)
}

/// Single-precision hyperbolic cosine (`libm::coshf`).
#[inline]
#[must_use]
pub fn cosh_f32(x: f32) -> f32 {
    libm::coshf(x)
}

/// Single-precision hyperbolic tangent (`libm::tanhf`).
#[inline]
#[must_use]
pub fn tanh_f32(x: f32) -> f32 {
    libm::tanhf(x)
}

/// Single-precision natural exponential (`libm::expf`).
#[inline]
#[must_use]
pub fn exp_f32(x: f32) -> f32 {
    libm::expf(x)
}

/// Single-precision base-2 exponential (`libm::exp2f`).
#[inline]
#[must_use]
pub fn exp2_f32(x: f32) -> f32 {
    libm::exp2f(x)
}

/// Single-precision exponential minus one (`libm::expm1f`).
#[inline]
#[must_use]
pub fn exp_m1_f32(x: f32) -> f32 {
    libm::expm1f(x)
}

/// Single-precision natural logarithm (`libm::logf`).
#[inline]
#[must_use]
pub fn ln_f32(x: f32) -> f32 {
    libm::logf(x)
}

/// Single-precision natural logarithm of `1 + x` (`libm::log1pf`).
#[inline]
#[must_use]
pub fn ln_1p_f32(x: f32) -> f32 {
    libm::log1pf(x)
}

/// Single-precision base-2 logarithm (`libm::log2f`).
#[inline]
#[must_use]
pub fn log2_f32(x: f32) -> f32 {
    libm::log2f(x)
}

/// Single-precision base-10 logarithm (`libm::log10f`).
#[inline]
#[must_use]
pub fn log10_f32(x: f32) -> f32 {
    libm::log10f(x)
}

/// Single-precision real power (`libm::powf`).
#[inline]
#[must_use]
pub fn powf_f32(base: f32, exp: f32) -> f32 {
    libm::powf(base, exp)
}

/// Deterministic square-and-multiply single-precision integer power.
#[inline]
#[must_use]
pub fn powi_f32(mut base: f32, exp: i32) -> f32 {
    if exp == 0 {
        return 1.0;
    }
    let mut e = exp.unsigned_abs();
    let mut acc = 1.0_f32;
    loop {
        if (e & 1) != 0 {
            acc *= base;
        }
        e >>= 1;
        if e == 0 {
            break;
        }
        base *= base;
    }
    if exp < 0 { 1.0 / acc } else { acc }
}

/// Single-precision Euclidean hypotenuse (`libm::hypotf`).
#[inline]
#[must_use]
pub fn hypot_f32(x: f32, y: f32) -> f32 {
    libm::hypotf(x, y)
}

/// Single-precision cube root (`libm::cbrtf`).
#[inline]
#[must_use]
pub fn cbrt_f32(x: f32) -> f32 {
    libm::cbrtf(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn powi_handles_zero_negative_and_min_exponent() {
        assert_eq!(powi(5.0, 0), 1.0);
        assert_eq!(powi(f64::NAN, 0), 1.0);
        assert_eq!(powi(2.0, 10), 1024.0);
        assert_eq!(powi(2.0, -3), 0.125);
        assert_eq!(powi(-2.0, 3), -8.0);
        assert_eq!(powi(1.0, i32::MIN), 1.0);
        assert_eq!(powi(2.0, i32::MIN), 0.0);
        assert_eq!(powi_f32(2.0, -2), 0.25);
        assert_eq!(powi_f32(-3.0, 3), -27.0);
    }

    #[test]
    fn core_production_sources_do_not_call_std_transcendentals_directly() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        // Method calls on primitives are enforced across the workspace by
        // `clippy.toml` (`disallowed-methods`). Here we additionally audit
        // associated function paths (`f64::*` / `f32::*`) in core production code.
        fn scan_dir(dir: &std::path::Path, violations: &mut Vec<String>) {
            for entry in std::fs::read_dir(dir).expect("read dir") {
                let path = entry.expect("dir entry").path();
                if path.is_dir() {
                    scan_dir(&path, violations);
                } else if path.extension().and_then(|e| e.to_str()) == Some("rs")
                    && !path.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                        n == "fmath.rs" || n == "tests.rs" || n.ends_with("_tests.rs")
                    })
                {
                    let text = std::fs::read_to_string(&path).expect("read rs");
                    let prod = text.split("#[cfg(test)]").next().unwrap_or(&text);
                    for (idx, line) in prod.lines().enumerate() {
                        for prefix in ["f64::", "f32::"] {
                            for name in [
                                "sin(", "cos(", "sin_cos(", "tan(", "asin(", "acos(", "atan(",
                                "atan2(", "sinh(", "cosh(", "tanh(", "exp(", "exp2(", "exp_m1(",
                                "ln(", "ln_1p(", "log2(", "log10(", "powf(", "powi(", "hypot(",
                                "cbrt(",
                            ] {
                                let pat = format!("{prefix}{name}");
                                if line.contains(&pat) {
                                    violations.push(format!(
                                        "{}:{}: {pat}",
                                        path.display(),
                                        idx + 1
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
        let mut violations = Vec::new();
        scan_dir(&root, &mut violations);
        assert!(
            violations.is_empty(),
            "direct std transcendentals found in core production code: {violations:?}"
        );
    }
}
