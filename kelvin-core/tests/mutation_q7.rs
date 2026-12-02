//! Tests for the survivors that cargo-mutants (Q7, 2026-12-03) left in
//! `Fixed::sqrt`, `checked_mul` and `checked_div`.
use kelvin_core::Fixed;

#[test]
fn sqrt_of_negative_is_zero() {
    for raw in [-1i128, -(1 << 64), -(4 << 64), -(1i128 << 100), i128::MIN] {
        assert_eq!(Fixed::from_raw(raw).sqrt(), Fixed::ZERO, "sqrt({raw})");
    }
    // while the same magnitude, positive, is not zero
    assert_eq!(Fixed::from_int(4).sqrt(), Fixed::from_int(2));
}

#[test]
fn checked_mul_reaches_i128_min_and_stops_beyond() {
    let two = Fixed::from_int(2);
    // -(2^126 raw) * 2.0 = -2^127 raw = i128::MIN exactly: fits.
    let a = Fixed::from_raw(-(1i128 << 126));
    assert_eq!(a.checked_mul(two), Some(Fixed::from_raw(i128::MIN)));
    // -(2^126 raw) * 3.0 = -3 * 2^126: does not fit.
    assert_eq!(a.checked_mul(Fixed::from_int(3)), None);
    // positive 2^126 raw * 2.0 = 2^127 raw: does not fit i128.
    assert_eq!(Fixed::from_raw(1i128 << 126).checked_mul(two), None);
    // and just below it does.
    assert_eq!(
        Fixed::from_raw((1i128 << 126) - 1).checked_mul(two),
        Some(Fixed::from_raw(i128::MAX - 1))
    );
}

#[test]
fn checked_div_boundary() {
    // |a| = |b| * 2^63 gives a quotient of exactly 2^127 raw: too large.
    let b = Fixed::from_raw(1);
    assert_eq!(Fixed::from_raw(1i128 << 63).checked_div(b), None);
    // one raw unit less fits and equals the operator.
    let a = Fixed::from_raw((1i128 << 63) - 1);
    assert_eq!(a.checked_div(b), Some(a / b));
    assert_eq!(Fixed::ONE.checked_div(Fixed::ZERO), None);
}

/// `ct_eq` exists only with the `subtle-ct` feature, which cargo-mutants did
/// not enable (the `ct_eq -> Choice::default()` mutant survived).
#[cfg(feature = "subtle-ct")]
#[test]
fn ct_eq_is_equality() {
    use subtle::ConstantTimeEq;
    for (a, b) in [(0i128, 0i128), (5, 5), (-7, -7), (1, 2), (-1, 1), (i128::MAX, i128::MIN)] {
        let eq: bool = Fixed::from_raw(a).ct_eq(&Fixed::from_raw(b)).into();
        assert_eq!(eq, a == b, "{a} vs {b}");
    }
}
