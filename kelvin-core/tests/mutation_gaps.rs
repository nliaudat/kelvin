//! Tests added after a cargo-mutants run (2026-12-02) showed that the mutants
//! below survived the existing suite. Each test pins behaviour that a one-token
//! change would break.

use kelvin_core::{
    Fixed, OrbitalBody, Vec3, DEFAULT_DT, EJECTION_ENERGY_THRESHOLD, MAX_DT, MIN_DT, MIN_SEPARATION,
};

const SAMPLES: [i128; 14] = [
    0,
    1,
    -1,
    3,
    (1 << 63) - 1,
    1 << 63,
    -(1 << 63),
    1 << 64,
    -(1 << 64),
    3 << 64,
    -(7 << 64) - 12345,
    (1i128 << 90) + 777,
    -(1i128 << 100),
    (1i128 << 120) + 99,
];

#[test]
fn predicates() {
    assert!(Fixed::ZERO.is_zero());
    assert!(!Fixed::ONE.is_zero());
    assert!(!Fixed::from_raw(1).is_zero());
    assert!(!Fixed::from_raw(-1).is_zero());
    assert!(Fixed::from_raw(-1).is_negative());
    assert!(Fixed::from_int(-3).is_negative());
    assert!(!Fixed::ZERO.is_negative());
    assert!(!Fixed::from_raw(1).is_negative());
    assert!(!Fixed::ONE.is_negative());
}

#[test]
fn checked_mul_agrees_with_mul_whenever_the_result_fits() {
    for &a in &SAMPLES {
        for &b in &SAMPLES {
            let (x, y) = (Fixed::from_raw(a), Fixed::from_raw(b));
            // Exact result by 256-bit arithmetic via f64 would be lossy; instead use the
            // wide identity: the true result fits iff |a*b| >> 64 < 2^127.
            let fits = {
                let (ha, la) = (a.unsigned_abs() >> 64, a.unsigned_abs() as u64 as u128);
                let (hb, lb) = (b.unsigned_abs() >> 64, b.unsigned_abs() as u64 as u128);
                // magnitude upper bound check: hi_hi must be < 2^63 for the result to fit.
                let big = ha.checked_mul(hb).is_none_or(|hh| hh >= (1u128 << 63));
                let _ = (la, lb);
                !big
            };
            match x.checked_mul(y) {
                Some(r) => assert_eq!(r, x * y, "{a} * {b}"),
                None => assert!(!fits || a == i128::MIN || b == i128::MIN, "{a} * {b} should fit"),
            }
        }
    }
    assert_eq!(Fixed::from_int(3).checked_mul(Fixed::from_int(4)), Some(Fixed::from_int(12)));
    assert_eq!(Fixed::ONE.checked_mul(Fixed::ONE), Some(Fixed::ONE));
    assert_eq!(Fixed::from_int(-3).checked_mul(Fixed::from_int(4)), Some(Fixed::from_int(-12)));
    assert_eq!(Fixed::from_int(-3).checked_mul(Fixed::from_int(-4)), Some(Fixed::from_int(12)));
    // Rounding is half away from zero, symmetric in sign.
    let half = Fixed::from_raw(1 << 63);
    assert_eq!(Fixed::from_raw(1).checked_mul(half), Some(Fixed::from_raw(1)));
    assert_eq!(Fixed::from_raw(-1).checked_mul(half), Some(Fixed::from_raw(-1)));
    assert_eq!(Fixed::from_raw(1).checked_mul(Fixed::from_raw(1 << 62)), Some(Fixed::ZERO));
    // Overflow of the result is reported.
    assert!(Fixed::from_int(1 << 40).checked_mul(Fixed::from_int(1 << 40)).is_none());
    assert!(Fixed::from_int(-(1 << 40)).checked_mul(Fixed::from_int(1 << 40)).is_none());
}

#[test]
fn checked_div_agrees_with_div_and_rejects_overflow() {
    assert_eq!(Fixed::from_int(12).checked_div(Fixed::from_int(4)), Some(Fixed::from_int(3)));
    assert_eq!(Fixed::from_int(-12).checked_div(Fixed::from_int(4)), Some(Fixed::from_int(-3)));
    assert_eq!(Fixed::ONE.checked_div(Fixed::from_raw(1 << 63)), Some(Fixed::from_int(2)));
    assert_eq!(Fixed::ZERO.checked_div(Fixed::ONE), Some(Fixed::ZERO));
    assert_eq!(Fixed::from_int(1 << 40).checked_div(Fixed::ONE), Some(Fixed::from_int(1 << 40)));
    assert!(Fixed::ONE.checked_div(Fixed::ZERO).is_none());
    // Quotient 2^64 * 2^63 does not fit in Q64.64.
    assert!(Fixed::from_raw(1i128 << 126).checked_div(Fixed::from_raw(1)).is_none());
    for &a in &SAMPLES {
        for &b in SAMPLES.iter().filter(|&&b| b != 0) {
            let (x, y) = (Fixed::from_raw(a), Fixed::from_raw(b));
            if let Some(q) = x.checked_div(y) {
                assert_eq!(q, x / y, "{a} / {b}");
            } else {
                // None only when |a| >= |b| * 2^63 (the quotient needs more than 127 bits).
                let limit = b.unsigned_abs().checked_mul(1u128 << 63);
                assert!(limit.is_some_and(|l| a.unsigned_abs() >= l), "{a} / {b}");
            }
        }
    }
}

#[test]
fn display_prints_six_decimals() {
    assert_eq!(format!("{}", Fixed::from_int(3)), "3.000000");
    assert_eq!(format!("{}", Fixed::from_raw(1 << 63)), "0.500000");
    assert_eq!(format!("{}", Fixed::from_int(-2)), "-2.000000");
}

#[test]
fn vec3_cross_product_known_values() {
    let v = |x: i64, y: i64, z: i64| {
        Vec3::new(Fixed::from_int(x), Fixed::from_int(y), Fixed::from_int(z))
    };
    // Right-handed basis.
    assert_eq!(v(1, 0, 0).cross(v(0, 1, 0)), v(0, 0, 1));
    assert_eq!(v(0, 1, 0).cross(v(0, 0, 1)), v(1, 0, 0));
    assert_eq!(v(0, 0, 1).cross(v(1, 0, 0)), v(0, 1, 0));
    // Generic components (every operand and sign matters).
    assert_eq!(v(2, 3, 5).cross(v(7, 11, 13)), v(3 * 13 - 5 * 11, 5 * 7 - 2 * 13, 2 * 11 - 3 * 7));
    assert_eq!(
        v(7, 11, 13).cross(v(2, 3, 5)),
        v(-(3 * 13 - 5 * 11), -(5 * 7 - 2 * 13), -(2 * 11 - 3 * 7))
    );
    // Parallel vectors.
    assert_eq!(v(2, 4, 6).cross(v(1, 2, 3)), v(0, 0, 0));
}

#[test]
fn vec3_scalar_operators() {
    let v = Vec3::new(Fixed::from_int(6), Fixed::from_int(-9), Fixed::from_int(12));
    let three = Fixed::from_int(3);
    assert_eq!(
        v * three,
        Vec3::new(Fixed::from_int(18), Fixed::from_int(-27), Fixed::from_int(36))
    );
    assert_eq!(v / three, Vec3::new(Fixed::from_int(2), Fixed::from_int(-3), Fixed::from_int(4)));
    assert_ne!(v, Vec3::ZERO);
}

#[test]
fn protocol_constants_are_pinned() {
    // Changing any of these changes every derived key stream.
    assert_eq!(DEFAULT_DT.to_raw(), 1i128 << 54);
    assert_eq!(MIN_DT.to_raw(), 1i128 << 34);
    assert_eq!(MAX_DT.to_raw(), 1i128 << 60);
    assert_eq!(MIN_SEPARATION.to_raw(), 1i128 << 40);
    assert_eq!(EJECTION_ENERGY_THRESHOLD.to_raw(), 1i128 << 20);
}

#[test]
fn body_is_constructible_with_given_fields() {
    let b = OrbitalBody::new(Fixed::ONE, Vec3::ZERO, Vec3::ZERO);
    assert_eq!(b.mass, Fixed::ONE);
}
