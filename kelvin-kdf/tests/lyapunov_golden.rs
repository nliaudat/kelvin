//! Golden values for `LyapunovEstimator::estimate` (Q7, mutation testing).
//!
//! cargo-mutants left 61 survivors in `estimate`: no test pinned its numbers.
//! The rows below were recorded from the current implementation on 2026-12-03
//! (release build, x86_64); they are a characterisation, not an independent
//! derivation, so they catch changes in behaviour, not an error that was
//! already there. They cover both integration methods, the "no detectable
//! divergence" early return (`lyapunov_steps = u64::MAX`), a ratio below and
//! above 10 (the Padé-only and the divide-by-10 paths), and the confidence
//! thresholds at 999/1000 and 9999/10000 shadow steps.
use kelvin_core::{Fixed, IntegrationMethod, OrbitalBody, Vec3, DEFAULT_DT, DEFAULT_G};
use kelvin_kdf::{LyapunovConfidence, LyapunovError, LyapunovEstimator};

fn five() -> Vec<OrbitalBody> {
    let v = |x: i64, y: i64, z: i64| {
        Vec3::new(Fixed::from_int(x), Fixed::from_int(y), Fixed::from_int(z))
    };
    vec![
        OrbitalBody::new(Fixed::ONE, Vec3::ZERO, Vec3::ZERO),
        OrbitalBody::new(Fixed::from_raw(1 << 54), v(1, 0, 0), v(0, 6, 0)),
        OrbitalBody::new(Fixed::from_raw(1 << 53), v(0, 2, 0), v(-4, 0, 0)),
        OrbitalBody::new(Fixed::from_raw(1 << 52), v(-1, -1, 0), v(3, -2, 0)),
        OrbitalBody::new(Fixed::from_raw(1 << 51), v(2, -1, 1), v(-2, 3, 0)),
    ]
}

use IntegrationMethod::{Euler, Verlet};
use LyapunovConfidence::{High, Low, Medium};

#[test]
fn estimate_matches_recorded_values() {
    #[rustfmt::skip]
    let rows: [(IntegrationMethod, u64, u64, u64, u64, LyapunovConfidence); 20] = [
        (Verlet, 1, 10000, u64::MAX, 2, Low),
        (Verlet, 100, 777, u64::MAX, 101, Low),
        (Verlet, 250, 10000, u64::MAX, 251, Low),
        (Verlet, 300, 5, 9703, 421, Low),
        (Verlet, 400, 10000, 653, 23, Low),
        (Verlet, 600, 10000, 697, 18, Low),
        (Verlet, 999, 40000, 942, 27, Low),
        (Verlet, 1000, 10000, 941, 27, Medium),
        (Verlet, 1500, 40000, 947, 23, Medium),
        (Verlet, 3000, 40000, 1158, 25, Medium),
        (Verlet, 9999, 40000, 781, 16, Medium),
        (Verlet, 10000, 40000, 781, 16, High),
        (Euler, 1, 10000, u64::MAX, 2, Low),
        (Euler, 250, 10000, u64::MAX, 251, Low),
        (Euler, 300, 5, 18113, 787, Low),
        (Euler, 400, 10000, 679, 25, Low),
        (Euler, 600, 10000, 709, 19, Low),
        (Euler, 1000, 10000, 142, 2, Medium),
        (Euler, 3000, 40000, 302, 4, Medium),
        (Euler, 10000, 40000, 838, 12, High),
    ];
    let bodies = five();
    let soft = Fixed::from_raw(1 << 44);
    for (m, s, mx, steps, min_chaos, conf) in rows {
        let r = LyapunovEstimator::new(&bodies, DEFAULT_DT, soft, DEFAULT_G, m)
            .estimate(s, mx)
            .unwrap();
        assert_eq!(
            (r.lyapunov_steps, r.min_chaos_steps, r.confidence, r.shadow_count),
            (steps, min_chaos, conf, 3),
            "{m:?} shadow_steps={s} max_steps={mx}"
        );
    }
}

#[test]
fn estimate_rejects_degenerate_input() {
    let bodies = five();
    let soft = Fixed::from_raw(1 << 44);
    let est = LyapunovEstimator::new(&bodies[..1], DEFAULT_DT, soft, DEFAULT_G, Verlet);
    assert!(matches!(est.estimate(10, 10), Err(LyapunovError::TooFewBodies)));
    let est = LyapunovEstimator::new(&bodies[..2], DEFAULT_DT, soft, DEFAULT_G, Verlet);
    assert!(matches!(est.estimate(0, 10), Err(LyapunovError::ZeroSteps)));
    // Exactly two bodies is enough.
    assert!(est.estimate(1, 10).is_ok());
}

#[test]
fn error_and_debug_text_are_not_empty() {
    assert!(!format!("{}", LyapunovError::TooFewBodies).is_empty());
    assert!(!format!("{}", LyapunovError::ZeroSteps).is_empty());
    assert_ne!(
        format!("{}", LyapunovError::TooFewBodies),
        format!("{}", LyapunovError::ZeroSteps)
    );
    let bodies = five();
    let est = LyapunovEstimator::new(&bodies, DEFAULT_DT, Fixed::ONE, DEFAULT_G, Euler);
    let d = format!("{est:?}");
    assert!(d.contains("LyapunovEstimator") && d.contains("Euler"), "{d}");
}

/// A configuration found by a random search whose Lyapunov time is under one
/// step: the estimate must clamp it to 1 rather than 0 (the `raw > 0` branch;
/// cargo-mutants showed `>=` survived). Raw Q32.64 values, five bodies.
#[test]
fn lyapunov_time_below_one_step_is_clamped_to_one() {
    #[rustfmt::skip]
    let raw: [[i128; 7]; 5] = [
        [18446744073709551616, -11295027865445203968, -10556437526556442624, -612489549322387456, -3386706919782612992, -2215771016666284032, 504403158265495552],
        [2199023255552, 111725299555807264768, -126064760769354924032, -9259400833873739776, -3404721318292094976, 2323857407723175936, -108086391056891904],
        [562949953421312, -10628495120594370560, -11006797489293492224, -828662331436171264, -2648116580893851648, -3098476543630901248, -306244774661193728],
        [17592186044416, -45288197852837707776, -48981149547281514496, 432345564227567616, -1044835113549955072, 3296634927235203072, 774619135907725312],
        [70368744177664, 34713745927771783168, -106645239176133345280, 12898309332789100544, -828662331436171264, 1891511843495608320, 90071992547409920],
    ];
    let f = Fixed::from_raw;
    let bodies: Vec<OrbitalBody> = raw
        .iter()
        .map(|r| {
            OrbitalBody::new(f(r[0]), Vec3::new(f(r[1]), f(r[2]), f(r[3])), Vec3::new(f(r[4]), f(r[5]), f(r[6])))
        })
        .collect();
    let soft = Fixed::from_raw(1 << 44);
    for m in [Euler, Verlet] {
        let r = LyapunovEstimator::new(&bodies, DEFAULT_DT, soft, DEFAULT_G, m)
            .estimate(5, 1000)
            .unwrap();
        assert_eq!((r.lyapunov_steps, r.min_chaos_steps), (1, 1), "{m:?}");
    }
}
