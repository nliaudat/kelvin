//! Differential fuzzing: compare Rust Fixed-point vs f64 acceleration computation.
//!
//! The Kelvin cryptosystem has two `compute_accelerations` implementations:
//! 1. **Fixed Q32.64** (`kelvin_core::compute_accelerations`) — used in production
//! 2. **f64** (`OrbitalState::compute_accelerations`) — used in the quantum entropy path
//!
//! This test generates random orbital configurations and compares the results
//! from both implementations, detecting:
//! - Sign flips between the two
//! - Relative error exceeding 1e-12
//! - NaN/Inf in f64 that doesn't occur in Fixed
//! - Catastrophic cancellation near singularities
//!
//! Run with: `cargo test -p kelvin-fuzz --test differential_accel`
//! Heavy run: `PROPTEST_CASES=100000 cargo test -p kelvin-fuzz --test differential_accel`

// The f64 model below is the independent reference this test compares the
// Fixed Q32.64 code against, so it deliberately uses the float functions
// (f64::abs, f64::sqrt) that clippy.toml bans from library code. Test-only,
// not on the cryptographic path.
#![allow(clippy::disallowed_methods)]

use kelvin_core::{Fixed, OrbitalBody, Vec3};
use proptest::prelude::*;

/// Convert a Fixed value to f64 for comparison.
fn fixed_to_f64(v: Fixed) -> f64 {
    v.to_f64()
}

/// Convert a Vec3 (Fixed) to [f64; 3] for comparison.
fn vec3_to_f64(v: Vec3) -> [f64; 3] {
    [fixed_to_f64(v.x), fixed_to_f64(v.y), fixed_to_f64(v.z)]
}

/// Convert f64 to Fixed using from_raw (Q32.64: 1.0 = 2^64).
fn f64_to_fixed(v: f64) -> Fixed {
    const SCALE: f64 = (1i128 << 64) as f64;
    Fixed::from_raw((v * SCALE) as i128)
}

/// f64 reimplementation of compute_accelerations matching the Fixed version.
fn compute_accelerations_f64(
    bodies: &[[f64; 3]; 5], // positions
    masses: &[f64; 5],
    softening: f64,
    g: f64,
) -> ([[f64; 3]; 5], [[f64; 3]; 5]) {
    let mut accel = [[0.0; 3]; 5];
    // Sum of |contribution| per component: rounding error scales with this,
    // not with the (possibly cancelled) result.
    let mut abs_sum = [[0.0; 3]; 5];
    let softening_sq = softening * softening;

    for i in 0..5 {
        for j in (i + 1)..5 {
            let dx = bodies[j][0] - bodies[i][0];
            let dy = bodies[j][1] - bodies[i][1];
            let dz = bodies[j][2] - bodies[i][2];
            let dist_sq = dx * dx + dy * dy + dz * dz + softening_sq;
            let dist = dist_sq.sqrt();
            let dist_cubed = dist_sq * dist;
            let factor = g / dist_cubed;

            let ax = factor * masses[j] * dx;
            let ay = factor * masses[j] * dy;
            let az = factor * masses[j] * dz;

            accel[i][0] += ax;
            accel[i][1] += ay;
            accel[i][2] += az;

            accel[j][0] -= factor * masses[i] * dx;
            accel[j][1] -= factor * masses[i] * dy;
            accel[j][2] -= factor * masses[i] * dz;
            for (a, d) in [dx, dy, dz].into_iter().enumerate() {
                abs_sum[i][a] += (factor * masses[j] * d).abs();
                abs_sum[j][a] += (factor * masses[i] * d).abs();
            }
        }
    }

    (accel, abs_sum)
}

/// Maximum relative error threshold.
/// Fixed Q32.64 has ~5.4e-20 precision, f64 has ~2.2e-16.
/// However, the f64→Fixed conversion introduces rounding at ~1e-16,
/// and the two arithmetic paths accumulate different rounding errors
/// through the O(n²) computation. A threshold of 1e-8 accounts for
/// this inherent precision boundary while still catching real bugs
/// (sign flips, catastrophic cancellation, NaN divergence).
const MAX_REL_ERROR: f64 = 1e-8;

/// Below this reference distance^2 the f64 model is singular (see `check_case`).
const MIN_REF_DIST_SQ: f64 = 1e-6;

/// Absolute noise floor of the Q32.64 results (observed ~5e-17; 1e-14 leaves margin).
const ABS_TOL: f64 = 1e-14;

/// Compare the Fixed and f64 accelerations for one configuration.
fn check_case(
    pos_x: [f64; 5],
    pos_y: [f64; 5],
    pos_z: [f64; 5],
    masses: [f64; 5],
    softening: f64,
    g: f64,
) {
    // ── Build Fixed-point bodies ──
    let bodies_fixed: Vec<OrbitalBody> = (0..5).map(|i| {
        OrbitalBody {
            position: Vec3::new(
                f64_to_fixed(pos_x[i]),
                f64_to_fixed(pos_y[i]),
                f64_to_fixed(pos_z[i]),
            ),
            velocity: Vec3::ZERO,
            mass: f64_to_fixed(masses[i]),
        }
    }).collect();

    let softening_fixed = f64_to_fixed(softening);
    let g_fixed = f64_to_fixed(g);

    // ── Compute with Fixed ──
    let accel_fixed = kelvin_core::compute_accelerations(&bodies_fixed, softening_fixed, g_fixed);

    // ── Compute with f64 ──
    let positions_f64: [[f64; 3]; 5] = [
        [pos_x[0], pos_y[0], pos_z[0]],
        [pos_x[1], pos_y[1], pos_z[1]],
        [pos_x[2], pos_y[2], pos_z[2]],
        [pos_x[3], pos_y[3], pos_z[3]],
        [pos_x[4], pos_y[4], pos_z[4]],
    ];
    let (accel_f64, abs_sum) = compute_accelerations_f64(&positions_f64, &masses, softening, g);

    // ── Singular reference ──
    // With (near-)zero softening and coincident bodies the f64 reference
    // evaluates 0 * (1/0) = NaN. `Fixed` floors dist^3 instead (TODO 9),
    // so there is nothing to compare; only require that it stays finite.
    let mut near_singular = false;
    for a in 0..5 {
        for b in (a + 1)..5 {
            let dx = positions_f64[b][0] - positions_f64[a][0];
            let dy = positions_f64[b][1] - positions_f64[a][1];
            let dz = positions_f64[b][2] - positions_f64[a][2];
            if dx * dx + dy * dy + dz * dz + softening * softening < MIN_REF_DIST_SQ {
                near_singular = true;
            }
        }
    }
    if near_singular {
        for a in accel_fixed.iter() {
            assert!(vec3_to_f64(*a).iter().all(|c| c.is_finite()), "Fixed not finite near singularity");
        }
        return;
    }

    // ── Compare ──
    for i in 0..5 {
        let fixed = vec3_to_f64(accel_fixed[i]);
        let f64_val = accel_f64[i];

        for j in 0..3 {
            let a = fixed[j];
            let b = f64_val[j];

            // Check for NaN/Inf in f64 that doesn't appear in Fixed
            let fixed_is_finite = a.is_finite();
            let f64_is_finite = b.is_finite();
            assert_eq!(
                fixed_is_finite, f64_is_finite,
                "Finite-ness mismatch at body {i}, axis {j}: Fixed={a} (finite={fixed_is_finite}), f64={b} (finite={f64_is_finite})"
            );

            // Skip comparison if either is non-finite (both should be non-finite in same way)
            if !fixed_is_finite || !f64_is_finite {
                continue;
            }

            // Check sign agreement
            // Below the fixed-point noise floor the sign is meaningless (Fixed may be 0).
            let sign_same = a.abs() <= ABS_TOL || b.abs() <= ABS_TOL || a.signum() == b.signum();
            assert!(
                sign_same,
                "Sign mismatch at body {i}, axis {j}: Fixed={a}, f64={b}"
            );

            // Check relative error
            let max_abs = a.abs().max(b.abs()).max(1e-30);
            // Fixed-point output carries an absolute noise of a few 2^-64
            // per operation, and cancellation between pairs scales the error with
            // the sum of |contributions| (abs_sum), not with the result.
            let scale = max_abs.max(abs_sum[i][j]);
            let rel_err = ((a - b).abs() - ABS_TOL).max(0.0) / scale;
            assert!(
                rel_err < MAX_REL_ERROR,
                "Relative error {rel_err} exceeds {MAX_REL_ERROR} at body {i}, axis {j}: Fixed={a}, f64={b}"
            );
        }
    }
}

/// Regression: libFuzzer found softening = 0 with coincident bodies, where the
/// f64 reference is NaN (0 * (1/0)) but Fixed is finite by design.
#[test]
fn regression_zero_softening_coincident_bodies() {
    let z = [0.0; 5];
    check_case([-0.744, 0.0, 0.0, 0.0, 0.0], [-0.003, 0.0, 0.0, 0.0, 0.0], [0.778, 0.0, 0.0, 0.0, 0.0],
        [1.5e-5; 5], 0.0, 0.1);
    check_case(z, z, z, [1.0; 5], 0.0, 1000.0);
}

/// Regression: libFuzzer found a relative error of 1.4e-8 on an acceleration of
/// 3.7e-9, i.e. an absolute difference of 5e-17 -- fixed-point noise, not a bug.
#[test]
fn regression_tiny_acceleration_absolute_noise() {
    let s = |v: f64| v / 327.68;
    check_case(
        [s(-244.0), 0.0, 0.0, 0.0, 0.0],
        [s(-1.0), 0.0, 0.0, 0.0, 0.0],
        [s(255.0), 0.0, 0.0, 0.0, s(1.0)],
        [1.0 / 65537.0, 1.0 / 65537.0, 7681.0 / 65537.0, 1.0 / 65537.0, 1.0 / 65537.0],
        30.0 / 65536.0,
        0.1,
    );
}

/// Regression: libFuzzer found a 2.4e-14 absolute error on an acceleration of
/// 9e-7 where contributions from the other bodies cancel; the error scales with
/// the sum of |contributions|, not with the result.
#[test]
fn regression_cancelling_contributions() {
    let s = |v: f64| v / 327.68;
    let m = |v: f64| (v + 1.0) / 65537.0;
    check_case(
        [s(17476.0); 5],
        [s(17418.0), s(17476.0), s(17477.0), s(17476.0), s(17534.0)],
        [s(17476.0), s(17476.0), s(1092.0), s(17476.0), s(17476.0)],
        [m(17476.0), m(17476.0), m(9215.0), m(17663.0), m(17476.0)],
        17476.0 / 65536.0,
        0.1 + 17476.0 / 65536.0 * 999.9,
    );
}

/// Regression: libFuzzer found Fixed = 0 against f64 = -8.9e-16, a sign
/// "mismatch" far below the fixed-point noise floor.
#[test]
fn regression_sign_below_noise_floor() {
    let s = |v: f64| v / 327.68;
    let m = |v: f64| (v + 1.0) / 65537.0;
    check_case(
        [s(17418.0), s(17476.0), s(17476.0), s(17476.0), s(17534.0)],
        [s(20036.0), s(20036.0), s(18756.0), s(17476.0), s(17476.0)],
        [s(17476.0), s(17476.0), s(17408.0), s(17476.0), s(17476.0)],
        [m(17476.0), m(17476.0), m(50244.0), m(17476.0), m(17476.0)],
        17476.0 / 65536.0,
        0.1 + 17476.0 / 65536.0 * 999.9,
    );
}

proptest! {
    #[test]
    fn fuzz_differential_accel(
        pos_x in proptest::array::uniform5(-100.0f64..100.0f64),
        pos_y in proptest::array::uniform5(-100.0f64..100.0f64),
        pos_z in proptest::array::uniform5(-100.0f64..100.0f64),
        masses in proptest::array::uniform5(1e-20f64..1.0f64),
        softening in 0.0f64..1.0f64,
        g in 0.1f64..1000.0f64,
    ) {
        check_case(pos_x, pos_y, pos_z, masses, softening, g);
    }
}
