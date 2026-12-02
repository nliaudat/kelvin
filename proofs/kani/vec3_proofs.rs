// Integrated into kelvin-core/src/kani_harnesses.rs on 2026-12-02. Of the
// harnesses this template file held, only those that verified in an isolated
// `cargo kani` run (Kani 0.68.0, 900 s limit) and state a property of the code
// are kept; the others were deleted (failing specs, timeouts) and are listed in
// documentation/formal_verification/README.md.
// Kani proof harnesses for Vec3 vector operations.
//
// Proves functional equivalence: Vec3 operations match their
// mathematical specifications within bounded inputs.

use crate::body::Vec3;
use crate::fixed_math::Fixed;

// ── Helpers ──────────────────────────────────────────────────────────────

fn bounded_fixed() -> Fixed {
    // Values in [-1000, 1000] with reasonable precision
    let int: i64 = kani::any();
    kani::assume(int >= -1000 && int <= 1000);
    Fixed::from_int(int)
}

fn bounded_vec3() -> Vec3 {
    Vec3::new(bounded_fixed(), bounded_fixed(), bounded_fixed())
}

// ── Addition ─────────────────────────────────────────────────────────────

#[kani::proof]
fn verify_vec3_add_commutative() {
    let a = bounded_vec3();
    let b = bounded_vec3();
    assert_eq!(a + b, b + a);
}

#[kani::proof]
fn verify_vec3_add_associative() {
    let a = bounded_vec3();
    let b = bounded_vec3();
    let c = bounded_vec3();
    assert_eq!((a + b) + c, a + (b + c));
}

#[kani::proof]
fn verify_vec3_add_identity() {
    let a = bounded_vec3();
    let zero = Vec3::new(Fixed::from_int(0), Fixed::from_int(0), Fixed::from_int(0));
    assert_eq!(a + zero, a);
}

// ── Subtraction ──────────────────────────────────────────────────────────

#[kani::proof]
fn verify_vec3_sub_self_zero() {
    let a = bounded_vec3();
    let zero = Vec3::new(Fixed::from_int(0), Fixed::from_int(0), Fixed::from_int(0));
    assert_eq!(a - a, zero);
}

// ── Negation ─────────────────────────────────────────────────────────────

#[kani::proof]
fn verify_vec3_neg_add_self_zero() {
    let a = bounded_vec3();
    let zero = Vec3::new(Fixed::from_int(0), Fixed::from_int(0), Fixed::from_int(0));
    assert_eq!(a + (-a), zero);
}

// ── Dot Product ──────────────────────────────────────────────────────────

#[kani::proof]
fn verify_vec3_dot_zero() {
    let a = bounded_vec3();
    let zero = Vec3::new(Fixed::from_int(0), Fixed::from_int(0), Fixed::from_int(0));
    assert_eq!(a.dot(zero), Fixed::from_int(0));
}

// ── Cross Product ────────────────────────────────────────────────────────

// ── Length ───────────────────────────────────────────────────────────────

#[kani::proof]
fn verify_vec3_length_nonnegative() {
    let a = bounded_vec3();
    let len = a.length();
    assert!(len >= Fixed::from_int(0) || len.is_zero());
}

#[kani::proof]
fn verify_vec3_length_squared_nonnegative() {
    let a = bounded_vec3();
    let len_sq = a.length_squared();
    assert!(len_sq >= Fixed::from_int(0) || len_sq.is_zero());
}

#[kani::proof]
fn verify_vec3_length_squared_eq_dot() {
    let a = bounded_vec3();
    assert_eq!(a.length_squared(), a.dot(a));
}

// ── Scalar Multiplication ────────────────────────────────────────────────

#[kani::proof]
fn verify_vec3_scale_zero() {
    let a = bounded_vec3();
    let zero = Vec3::new(Fixed::from_int(0), Fixed::from_int(0), Fixed::from_int(0));
    assert_eq!(a * Fixed::from_int(0), zero);
}

#[kani::proof]
fn verify_vec3_scale_one() {
    let a = bounded_vec3();
    assert_eq!(a * Fixed::from_int(1), a);
}

// ── OrbitalBody ──────────────────────────────────────────────────────────

use crate::body::OrbitalBody;

fn bounded_body() -> OrbitalBody {
    OrbitalBody::new(
        bounded_fixed(),   // mass
        bounded_vec3(),    // position
        bounded_vec3(),    // velocity
    )
}

#[kani::proof]
fn verify_orbital_body_zero_velocity_zero_ke() {
    let body = OrbitalBody::new(
        Fixed::from_int(1),
        Vec3::new(Fixed::from_int(0), Fixed::from_int(0), Fixed::from_int(0)),
        Vec3::new(Fixed::from_int(0), Fixed::from_int(0), Fixed::from_int(0)),
    );
    assert_eq!(body.kinetic_energy(), Fixed::from_int(0));
}

