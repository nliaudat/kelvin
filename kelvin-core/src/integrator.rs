//! Symplectic Verlet integrator for n-body gravitational simulation.
//!
//! Uses the kick-drift-kick (position Verlet) formulation:
//! 1. Kick:   v ← v + a * dt/2
//! 2. Drift:  x ← x + v * dt
//! 3. Kick:   v ← v + a' * dt/2
//!
//! This is symplectic (energy-conserving) and time-reversible.
//!
//! ## References
//!
//! - Verlet, L. (1967). "Computer 'Experiments' on Classical Fluids. I.
//!   Thermodynamical Properties of Lennard-Jones Molecules." *Physical
//!   Review*, 159(1), 98–103. doi:10.1103/PhysRev.159.98
//!   — Original Verlet (leapfrog) integration method.
//! - Hairer, E., Lubich, C., & Wanner, G. (2006). *Geometric Numerical
//!   Integration: Structure-Preserving Algorithms for Ordinary Differential
//!   Equations* (2nd ed.). Springer.
//!   — Theoretical foundation for symplectic integrators.
//! - Wisdom, J., & Holman, M. (1991). "Symplectic Maps for the N-Body
//!   Problem." *The Astronomical Journal*, 102(4), 1528–1538.
//!   doi:10.1086/115978
//!   — Symplectic integration for n-body gravitational systems.

extern crate alloc;
use alloc::vec;
use alloc::vec::Vec;

use crate::body::{OrbitalBody, Vec3};
use crate::Fixed;

/// Smallest `dist_cubed` used for a pair, so that neither `G / dist_cubed` nor
/// that quotient times either mass exceeds `i128`.
///
/// `g_mass` is `G` times the larger of the two masses and one. It must itself
/// fit in Q32.64.
#[inline]
fn min_dist_cubed(g_mass: Fixed) -> Fixed {
    // g_mass_raw * 2^64 / dc < 2^127  <=  dc > |g_mass_raw| / 2^63.
    let floor = (g_mass.to_raw().unsigned_abs() >> 63) + 1;
    Fixed::from_raw(floor.min(i128::MAX as u128) as i128)
}

/// Magnitude product with the rounding of `Fixed::mul`:
/// `(a * b + 2^63) >> 64`, keeping the low 128 bits, and whether the exact
/// result is `>= 2^127` (does not fit in a non-negative `i128`).
///
/// For `a, b < 2^127` and no overflow, the value equals the raw result of
/// `Fixed::from_raw(a) * Fixed::from_raw(b)` (same limbs, same rounding).
/// No data-dependent branch.
#[inline]
pub(crate) fn mul_mag(a: u128, b: u128) -> (u128, bool) {
    let (a_hi, a_lo) = (a >> 64, a as u64 as u128);
    let (b_hi, b_lo) = (b >> 64, b as u64 as u128);
    let hi_hi = a_hi * b_hi; // each factor < 2^64: no overflow
    let hi_lo = a_hi * b_lo;
    let lo_hi = a_lo * b_hi;
    let lo_lo = a_lo * b_lo; // <= 2^128 - 2^65 + 1, so + 2^63 cannot carry
    let (r, c1) = (hi_hi << 64).overflowing_add(hi_lo);
    let (r, c2) = r.overflowing_add(lo_hi);
    let (r, c3) = r.overflowing_add((lo_lo + (1 << 63)) >> 64);
    (r, (hi_hi >> 64 != 0) | c1 | c2 | c3 | (r >> 127 != 0))
}

/// Divisor for one pair in `compute_accelerations`, without branches:
///
/// * `far`: `i128::MAX` (the caller then masks the factor to zero);
/// * otherwise the largest of `dist_cubed`, `floor` (`min_dist_cubed`) and
///   `(gmx >> shift) + 1`, where `gmx = (G·H·|dx|_max, overflowed)` from
///   `mul_mag`; an overflowed `gmx` saturates that term to `i128::MAX`.
///
/// For `dist_cubed, floor < 2^127` and `shift >= 1` the result is in
/// `1..=i128::MAX` (Kani `verify_select_divisor`; Lean `accel_component_fits`
/// takes it from there).
#[inline]
pub(crate) fn select_divisor(
    dist_cubed: u128,
    floor: u128,
    gmx: (u128, bool),
    shift: u32,
    far: bool,
) -> u128 {
    let floor_acc = ((gmx.0 >> shift) + 1) | (0u128.wrapping_sub(gmx.1 as u128) >> 1);
    let far_mask = 0u128.wrapping_sub(far as u128);
    (dist_cubed.max(floor).max(floor_acc) & !far_mask) | (far_mask >> 1)
}

/// Largest body count for which the per-pair budget below is proved
/// (`2^k > n - 1` with `k <= 28`).
const MAX_BODY_BITS: u32 = 28;

/// Compute gravitational accelerations for all bodies.
///
/// For each pair (i, j), computes:
///   a_i += G * m_j * (r_j - r_i) / (|r_ij|² + ε²)^(3/2)
///
/// where ε is the softening factor.
///
/// ## Overflow (TODO item 9)
///
/// Every intermediate and every sum fits in `i128` whenever `G` times each
/// mass fits in Q32.64 (checked by `OrbitalConfig::validate`) and there are at
/// most `2^28` bodies, for any positions. Two rules make this hold:
///
/// * **Far pairs get no force.** If `r_j - r_i`, a squared component, the
///   squared length plus `ε²`, or `dist_cubed` does not fit in `i128` (for the
///   default softening: a separation of about `2^21` AU, two million AU, or
///   more), the pair contributes nothing. The true acceleration there is below
///   `G·m / 2^42`, about `2^-30` AU/yr² for the default `G` and masses up to
///   100. Before this rule those intermediates wrapped, a wrapped `dist_cubed`
///   met the floor, and bodies millions of AU apart received the largest
///   possible force, which overflowed the sum (TODO item 9, 2026-12-03).
/// * **Each pair's contribution is bounded.** The divisor is the largest of
///   `dist_cubed`, `G·H / 2^63` (so `G / D` and its product with either mass
///   fit, Lean `floor_mul_fits`) and `G·H·|dx|_max / 2^s` with `s = 62 - k`,
///   `2^k > n - 1` (`H` the heavier mass of the pair, at least 1). Then every
///   component of one pair's acceleration is below `2^(127-k)` raw and every
///   partial sum of `n - 1` of them fits (Lean `pair_accel_le`,
///   `sum_natAbs_lt`). The third term only binds when one pair would give an
///   acceleration component above about `2^(62-k)` AU/yr²; with the default
///   softening and masses up to 100 a pair stays below about `2^47`.
///
/// Outputs are identical to the former code for every input where the former
/// code did not overflow and the third term does not bind (tested in
/// `tests/accel_overflow.rs`). Selection uses masks and `max`, with no
/// data-dependent branch.
///
/// Complexity: O(n²) where n = number of bodies.
pub fn compute_accelerations(bodies: &[OrbitalBody], softening: Fixed, g: Fixed) -> Vec<Vec3> {
    let n = bodies.len();
    let mut accelerations = vec![Vec3::ZERO; n];
    if n < 2 {
        return accelerations;
    }

    let soft = softening.to_raw().unsigned_abs();
    let (softening_sq, soft_ovf) = mul_mag(soft, soft);
    // 2^k > n - 1; the per-pair budget is 2^(127 - k) raw.
    let k = 128 - ((n - 1) as u128).leading_zeros();
    debug_assert!(k <= MAX_BODY_BITS, "more than 2^28 bodies");
    let shift = 62 - k.min(MAX_BODY_BITS);

    for i in 0..n {
        for j in (i + 1)..n {
            let (pi, pj) = (bodies[i].position, bodies[j].position);
            let (dx, ox) = pj.x.to_raw().overflowing_sub(pi.x.to_raw());
            let (dy, oy) = pj.y.to_raw().overflowing_sub(pi.y.to_raw());
            let (dz, oz) = pj.z.to_raw().overflowing_sub(pi.z.to_raw());
            let (ax, ay, az) = (dx.unsigned_abs(), dy.unsigned_abs(), dz.unsigned_abs());

            // |r_ij|² + ε², summed in the order of `Vec3::dot`.
            let (sx, fx) = mul_mag(ax, ax);
            let (sy, fy) = mul_mag(ay, ay);
            let (sz, fz) = mul_mag(az, az);
            let (dist_sq, c1) = sx.overflowing_add(sy);
            let (dist_sq, c2) = dist_sq.overflowing_add(sz);
            let (dist_sq, c3) = dist_sq.overflowing_add(softening_sq);
            let sq_ovf = fx | fy | fz | c1 | c2 | c3 | (dist_sq >> 127 != 0);

            // (|r_ij|² + ε²)^(3/2) = dist³. A wrapped (negative) `dist_sq`
            // gives sqrt 0; that pair is far and masked below.
            let dist = Fixed::from_raw(dist_sq as i128).sqrt();
            let (dist_cubed, dc_ovf) = mul_mag(dist_sq, dist.to_raw() as u128);

            let far = ox | oy | oz | soft_ovf | sq_ovf | dc_ovf;

            // Floors: G·H / 2^63 (quotient and mass product fit) and
            // G·H·|dx|_max / 2^shift (saturated at i128::MAX; one pair's
            // acceleration stays within the budget).
            let heavier = bodies[i].mass.max(bodies[j].mass).max(Fixed::ONE);
            let g_mass = g * heavier;
            let floor = min_dist_cubed(g_mass).to_raw() as u128;
            let gmx = mul_mag(g_mass.to_raw().unsigned_abs(), ax.max(ay).max(az));
            let divisor = select_divisor(dist_cubed, floor, gmx, shift, far);

            // Far pairs: divisor i128::MAX, then the factor is masked to 0.
            let factor = g / Fixed::from_raw(divisor as i128);
            let factor = Fixed::from_raw(factor.to_raw() & !(0i128.wrapping_sub(far as i128)));

            let diff = Vec3::new(Fixed::from_raw(dx), Fixed::from_raw(dy), Fixed::from_raw(dz));

            // a_i += G * m_j * (r_j - r_i) / dist³
            let acc_i = diff.scale(factor * bodies[j].mass);
            accelerations[i] += acc_i;

            // a_j -= G * m_i * (r_j - r_i) / dist³
            let acc_j = diff.scale(factor * bodies[i].mass);
            accelerations[j] -= acc_j;
        }
    }

    accelerations
}

/// Perform one explicit Euler integration step.
///
/// 1. Compute accelerations a from current positions
/// 2. Update positions:  x ← x + v * dt       (using OLD velocity)
/// 3. Update velocities: v ← v + a * dt
///
/// ## Why true explicit Euler?
///
/// True explicit Euler updates position **before** velocity, using the old
/// velocity for the position update. This is **not** symplectic — energy
/// drift amplifies chaos ~10x faster than Verlet, making it preferred for
/// cryptographic entropy generation.
///
/// In contrast, semi-implicit (symplectic) Euler updates velocity first,
/// then uses the new velocity for the position update. That form conserves
/// energy and is NOT what we want for entropy generation.
///
/// ## Why Euler for cryptography?
///
/// - **Numerical instability** = More entropy per step (energy drift amplifies chaos)
/// - **Chaos amplification** = Lyapunov time ~10x shorter than Verlet
/// - **Reversibility** = NOT shown to be hard: measurements (TODO item 12) invert both integrators from enough position snapshots; one-wayness must come from output hashing/truncation
/// - **Faster divergence** = Same number of steps produces more trajectory divergence
///
/// Verlet remains the default for backward compatibility. Use `--euler` to opt in.
pub fn euler_step(bodies: &mut [OrbitalBody], dt: Fixed, softening: Fixed, g: Fixed) {
    // Step 1: Compute accelerations from current positions
    let acc = compute_accelerations(bodies, softening, g);

    // Step 2: Update positions using OLD velocity (true explicit Euler).
    // This is NOT symplectic — energy drift amplifies chaos ~10x faster
    // than semi-implicit (symplectic) Euler. The numerical instability
    // is a feature for entropy generation.
    for (body, a) in bodies.iter_mut().zip(acc.iter()) {
        // Save old velocity before updating position
        let v_old = body.velocity;
        // Update position using OLD velocity (explicit Euler)
        body.position += v_old.scale(dt);
        // Update velocity using current acceleration
        body.velocity += a.scale(dt);
    }
}

/// Perform one symplectic Verlet step (kick-drift-kick).
///
/// 1. Kick:   v ← v + a * dt/2
/// 2. Drift:  x ← x + v * dt
/// 3. Compute new accelerations a'
/// 4. Kick:   v ← v + a' * dt/2
pub fn verlet_step(bodies: &mut [OrbitalBody], dt: Fixed, softening: Fixed, g: Fixed) {
    let half_dt = dt / Fixed::from_int(2);

    // Step 1: Kick (half step)
    let accelerations = compute_accelerations(bodies, softening, g);
    for (body, acc) in bodies.iter_mut().zip(accelerations.iter()) {
        body.velocity += acc.scale(half_dt);
    }

    // Step 2: Drift (full step)
    for body in bodies.iter_mut() {
        body.position += body.velocity.scale(dt);
    }

    // Step 3: Compute new accelerations
    let new_accelerations = compute_accelerations(bodies, softening, g);

    // Step 4: Kick (half step)
    for (body, acc) in bodies.iter_mut().zip(new_accelerations.iter()) {
        body.velocity += acc.scale(half_dt);
    }
}

/// Run the simulation for a given number of steps.
///
/// This is the main simulation loop. It modifies the bodies in-place.
pub fn simulate(bodies: &mut [OrbitalBody], steps: u64, dt: Fixed, softening: Fixed, g: Fixed) {
    for _ in 0..steps {
        verlet_step(bodies, dt, softening, g);
    }
}

/// Compute total energy of the system.
///
/// E = KE + PE
/// KE = Σ 0.5 * m_i * v_i²
/// PE = -Σ_{i<j} G * m_i * m_j / |r_ij|
#[allow(dead_code)]
pub fn total_energy(bodies: &[OrbitalBody], g: Fixed) -> Fixed {
    let mut kinetic = Fixed::ZERO;
    let mut potential = Fixed::ZERO;

    for body in bodies {
        kinetic += body.kinetic_energy();
    }

    for i in 0..bodies.len() {
        for j in (i + 1)..bodies.len() {
            let diff = bodies[j].position - bodies[i].position;
            let dist = diff.length();
            if dist > Fixed::ZERO {
                potential -= g * bodies[i].mass * bodies[j].mass / dist;
            }
        }
    }

    kinetic + potential
}

/// Compute total linear momentum of the system.
#[allow(dead_code)]
pub fn total_momentum(bodies: &[OrbitalBody]) -> Vec3 {
    let mut p = Vec3::ZERO;
    for body in bodies {
        p += body.momentum();
    }
    p
}

/// Compute center of mass position.
#[allow(dead_code)]
pub fn center_of_mass(bodies: &[OrbitalBody]) -> Vec3 {
    let mut total_mass = Fixed::ZERO;
    let mut weighted_pos = Vec3::ZERO;

    for body in bodies {
        total_mass += body.mass;
        weighted_pos += body.position.scale(body.mass);
    }

    if total_mass > Fixed::ZERO {
        weighted_pos / total_mass
    } else {
        Vec3::ZERO
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Fixed, DEFAULT_G};

    fn two_body_system() -> Vec<OrbitalBody> {
        let sun = OrbitalBody::new(Fixed::ONE, Vec3::ZERO, Vec3::ZERO);
        let planet = OrbitalBody::new(
            Fixed::from_raw(1 << 54), // ~1e-6 solar masses
            Vec3::new(Fixed::ONE, Fixed::ZERO, Fixed::ZERO),
            Vec3::new(Fixed::ZERO, Fixed::from_int(6), Fixed::ZERO),
        );
        vec![sun, planet]
    }

    #[test]
    fn test_compute_accelerations() {
        let bodies = two_body_system();
        let accs = compute_accelerations(&bodies, Fixed::from_raw(1 << 44), DEFAULT_G);
        assert_eq!(accs.len(), 2);
        // Sun should be attracted toward planet
        assert!(accs[0].x > Fixed::ZERO);
        // Planet should be attracted toward sun
        assert!(accs[1].x < Fixed::ZERO);
    }

    #[test]
    fn test_verlet_step_conserves_momentum() {
        let mut bodies = two_body_system();
        let initial_momentum = total_momentum(&bodies);

        for _ in 0..100 {
            verlet_step(&mut bodies, Fixed::from_raw(1 << 44), Fixed::from_raw(1 << 44), DEFAULT_G);
        }

        let final_momentum = total_momentum(&bodies);
        let diff = (final_momentum - initial_momentum).length();
        assert!(diff < Fixed::from_raw(1 << 40), "Momentum not conserved: {}", diff.to_f64());
    }

    #[test]
    fn test_verlet_step_energy_stability() {
        let mut bodies = two_body_system();
        let initial_energy = total_energy(&bodies, DEFAULT_G);

        for _ in 0..1000 {
            verlet_step(&mut bodies, Fixed::from_raw(1 << 44), Fixed::from_raw(1 << 44), DEFAULT_G);
        }

        let final_energy = total_energy(&bodies, DEFAULT_G);
        let energy_diff = (final_energy - initial_energy).abs();
        let relative_diff = energy_diff / initial_energy.abs();
        assert!(
            relative_diff.to_f64() < 0.01,
            "Energy drift too large: {}",
            relative_diff.to_f64()
        );
    }

    #[test]
    fn test_simulate_runs() {
        let mut bodies = two_body_system();
        simulate(&mut bodies, 100, Fixed::from_raw(1 << 44), Fixed::from_raw(1 << 44), DEFAULT_G);
        // Bodies should have moved
        assert!(
            bodies[0].position.length() > Fixed::ZERO || bodies[1].position.length() > Fixed::ZERO
        );
    }

    #[test]
    fn test_center_of_mass() {
        let bodies = two_body_system();
        let com = center_of_mass(&bodies);
        // COM should be near the sun (since sun is much more massive)
        assert!(com.length() < Fixed::from_int(1));
    }

    #[test]
    fn test_total_energy_negative() {
        let bodies = two_body_system();
        let energy = total_energy(&bodies, DEFAULT_G);
        // Bound orbit should have negative total energy
        assert!(energy < Fixed::ZERO);
    }

    #[test]
    fn test_three_body_symmetry() {
        // Three equal masses at vertices of equilateral triangle
        let mass = Fixed::from_raw(1 << 56); // ~1/256 solar masses
        let bodies = vec![
            OrbitalBody::new(
                mass,
                Vec3::new(Fixed::from_int(1), Fixed::ZERO, Fixed::ZERO),
                Vec3::ZERO,
            ),
            OrbitalBody::new(
                mass,
                Vec3::new(Fixed::from_int(-1), Fixed::ZERO, Fixed::ZERO),
                Vec3::ZERO,
            ),
            OrbitalBody::new(
                mass,
                Vec3::new(Fixed::ZERO, Fixed::from_int(1), Fixed::ZERO),
                Vec3::ZERO,
            ),
        ];

        let accs = compute_accelerations(&bodies, Fixed::from_raw(1 << 44), DEFAULT_G);
        assert_eq!(accs.len(), 3);
        // All accelerations should be non-zero
        for acc in &accs {
            assert!(acc.length() > Fixed::ZERO);
        }
    }

    #[test]
    fn test_single_body_no_acceleration() {
        let body = OrbitalBody::new(Fixed::ONE, Vec3::ZERO, Vec3::ZERO);
        let accs = compute_accelerations(&[body], Fixed::from_raw(1 << 44), DEFAULT_G);
        assert_eq!(accs.len(), 1);
        assert_eq!(accs[0], Vec3::ZERO);
    }

    #[test]
    fn test_verlet_step_single_body() {
        let mut bodies = [OrbitalBody::new(
            Fixed::ONE,
            Vec3::new(Fixed::from_int(1), Fixed::ZERO, Fixed::ZERO),
            Vec3::new(Fixed::from_int(1), Fixed::ZERO, Fixed::ZERO),
        )];
        let initial_pos = bodies[0].position;
        verlet_step(&mut bodies, Fixed::from_int(1), Fixed::from_raw(1 << 44), DEFAULT_G);
        // Single body should drift at constant velocity
        assert!(bodies[0].position.x > initial_pos.x);
    }
}

#[cfg(test)]
mod close_encounter_tests {
    use super::*;
    use crate::{OrbitalBody, Vec3};

    #[test]
    fn close_pair_attracts() {
        let mk =
            |mass, x| OrbitalBody::new(mass, Vec3::new(x, Fixed::ZERO, Fixed::ZERO), Vec3::ZERO);
        // 1.25 is the largest generated sun mass; 100 is well beyond it.
        let masses = [Fixed::ONE, Fixed::from_raw(5 << 62), Fixed::from_int(100)];
        // From one raw unit up to ~2^-18 AU.
        let separations = [1i128, 1 << 44, 1 << 45, 1 << 46];
        for m0 in masses {
            for m1 in masses {
                for d in separations {
                    let b = [mk(m0, Fixed::ZERO), mk(m1, Fixed::from_raw(d))];
                    let a = compute_accelerations(&b, crate::SOFTENING_FACTOR, crate::DEFAULT_G);
                    assert!(
                        a[0].x > Fixed::ZERO && a[1].x < Fixed::ZERO,
                        "masses {:?} {:?}, separation {}",
                        m0,
                        m1,
                        d
                    );
                }
            }
        }
    }

    #[test]
    fn center_of_mass_weights_positions_by_mass() {
        let b = |m: i64, x: i64, y: i64| {
            OrbitalBody::new(
                Fixed::from_int(m),
                Vec3::new(Fixed::from_int(x), Fixed::from_int(y), Fixed::ZERO),
                Vec3::ZERO,
            )
        };
        // (1*0 + 3*8) / 4 = 6 ; (1*4 + 3*0) / 4 = 1
        let c = center_of_mass(&[b(1, 0, 4), b(3, 8, 0)]);
        assert_eq!(c, Vec3::new(Fixed::from_int(6), Fixed::from_int(1), Fixed::ZERO));
        // Zero total mass (and no bodies) give the origin, not a division by zero.
        assert_eq!(center_of_mass(&[]), Vec3::ZERO);
        let massless = OrbitalBody::new(Fixed::ZERO, Vec3::new(Fixed::ONE, Fixed::ONE, Fixed::ONE), Vec3::ZERO);
        assert_eq!(center_of_mass(&[massless]), Vec3::ZERO);
    }
}

/// Tests for the energy and momentum helpers (cargo-mutants, Q7, 2026-12-03:
/// 13 survivors in `total_energy` and `total_momentum`).
#[cfg(test)]
mod energy_momentum_tests {
    use super::*;

    fn v(x: i64, y: i64, z: i64) -> Vec3 {
        Vec3::new(Fixed::from_int(x), Fixed::from_int(y), Fixed::from_int(z))
    }

    #[test]
    fn total_energy_two_bodies_exact() {
        // KE = 0.5 * 2 * 2^2 = 4 and 0 for the resting body; the bodies are
        // 5 apart (3-4-5), so PE = -g * 2 * 3 / 5 with g = 1.
        let bodies = [
            OrbitalBody::new(Fixed::from_int(2), Vec3::ZERO, v(2, 0, 0)),
            OrbitalBody::new(Fixed::from_int(3), v(3, 4, 0), Vec3::ZERO),
        ];
        let pe = Fixed::from_int(6) / Fixed::from_int(5);
        assert_eq!(total_energy(&bodies, Fixed::ONE), Fixed::from_int(4) - pe);
        // G scales the potential only.
        let g2 = Fixed::from_int(2);
        assert_eq!(total_energy(&bodies, g2), Fixed::from_int(4) - Fixed::from_int(12) / Fixed::from_int(5));
    }

    #[test]
    fn total_energy_three_bodies_counts_every_pair_once() {
        let bodies = [
            OrbitalBody::new(Fixed::ONE, Vec3::ZERO, Vec3::ZERO),
            OrbitalBody::new(Fixed::ONE, v(3, 4, 0), Vec3::ZERO),
            OrbitalBody::new(Fixed::ONE, v(0, 12, 0), Vec3::ZERO),
        ];
        // distances: 5, 12, and between bodies 1 and 2: (-3, 8) -> sqrt(73)
        let d12 = (Fixed::from_int(73)).sqrt();
        let expected = -(Fixed::ONE / Fixed::from_int(5))
            - Fixed::ONE / Fixed::from_int(12)
            - Fixed::ONE / d12;
        assert_eq!(total_energy(&bodies, Fixed::ONE), expected);
    }

    #[test]
    fn total_energy_ignores_coincident_pairs() {
        // Zero distance contributes no potential (and must not divide by zero).
        let bodies = [
            OrbitalBody::new(Fixed::from_int(2), Vec3::ZERO, v(1, 0, 0)),
            OrbitalBody::new(Fixed::from_int(2), Vec3::ZERO, v(0, 1, 0)),
        ];
        assert_eq!(total_energy(&bodies, Fixed::ONE), Fixed::from_int(2));
    }

    #[test]
    fn total_momentum_sums_mass_times_velocity() {
        let bodies = [
            OrbitalBody::new(Fixed::from_int(2), Vec3::ZERO, v(1, 2, 3)),
            OrbitalBody::new(Fixed::from_int(3), v(1, 0, 0), v(-1, 0, 4)),
        ];
        assert_eq!(total_momentum(&bodies), v(-1, 4, 18));
        assert_eq!(total_momentum(&[]), Vec3::ZERO);
    }
}

// ── Kani: the dist_cubed floor (TODO item 9, Q8) ─────────────────────────
//
// Ties the Lean theorem floor_mul_fits (QuotientRange.lean) to the Rust code:
// for masses in [1, 100] and the default G, the divisor used by
// `compute_accelerations` gives G/dc and (G/dc)*m without overflow (the quotient
// is non-negative, since a wrap would flip its sign, and each product fits, as
// checked by `mul_fits`). Softening and positions reach this code only through
// dist_cubed.
//
// `verify_dist_cubed_floor_no_overflow` is the full-width statement (any
// masses in [1, 100], any positive dist_cubed). CBMC has not finished it (over
// 35 h), so it is NOT in docker/run-kani.sh and is not claimed as proved. The
// narrow harnesses below check the same expressions on inputs CBMC finishes:
// fixed mass pairs (100, 100) and (100, 1) with any positive dist_cubed, and
// concrete worst cases. With symbolic masses CBMC did not finish within 30 min,
// even for the floor alone (no division). The full-width statement is the Lean
// theorem; see TODO item 9 for which part is proved where.
#[cfg(kani)]
mod kani_proofs {
    use super::*;
    use crate::constants::DEFAULT_G;

    /// Exactly the expressions in compute_accelerations for one pair. `Mul`
    /// wraps, so each product is also checked to fit with `mul_fits`.
    fn check_pair(m1: Fixed, m2: Fixed, dist_cubed: Fixed) {
        let heavier = m1.max(m2).max(Fixed::ONE);
        assert!(mul_fits(DEFAULT_G, heavier));
        let g_mass = DEFAULT_G * heavier;
        let factor = DEFAULT_G / dist_cubed.max(min_dist_cubed(g_mass));
        assert!(factor.to_raw() >= 0);
        assert!(mul_fits(factor, m1));
        assert!((factor * m1).to_raw() >= 0);
        assert!(mul_fits(factor, m2));
        assert!((factor * m2).to_raw() >= 0);
    }

    fn any_mass() -> Fixed {
        let one = Fixed::ONE.to_raw();
        let raw: i128 = kani::any();
        kani::assume(raw >= one && raw <= 100 * one);
        Fixed::from_raw(raw)
    }

    /// Full width: any masses in [1, 100], any positive dist_cubed.
    #[kani::proof]
    #[kani::unwind(129)]
    fn verify_dist_cubed_floor_no_overflow() {
        let dc_raw: i128 = kani::any();
        kani::assume(dc_raw > 0);
        check_pair(any_mass(), any_mass(), Fixed::from_raw(dc_raw));
    }

    /// Concrete worst cases: masses at the ends of [1, 100], dist_cubed at the
    /// floor (the largest quotient), one raw unit, and 1.0.
    #[kani::proof]
    #[kani::unwind(129)]
    fn verify_dist_cubed_floor_concrete_cases() {
        let one = Fixed::ONE;
        let hundred = Fixed::from_int(100);
        for (m1, m2) in [(one, one), (hundred, hundred), (hundred, one), (one, hundred)] {
            let floor = min_dist_cubed(DEFAULT_G * m1.max(m2).max(one));
            for dc in [Fixed::from_raw(1), floor, one] {
                check_pair(m1, m2, dc);
            }
        }
    }

    /// Masses (100, 100), any positive dist_cubed.
    #[kani::proof]
    #[kani::unwind(129)]
    fn verify_dist_cubed_floor_any_dc_heavy_pair() {
        let dc_raw: i128 = kani::any();
        kani::assume(dc_raw > 0);
        let hundred = Fixed::from_int(100);
        check_pair(hundred, hundred, Fixed::from_raw(dc_raw));
    }

    /// Masses (100, 1), any positive dist_cubed.
    #[kani::proof]
    #[kani::unwind(129)]
    fn verify_dist_cubed_floor_any_dc_mixed_pair() {
        let dc_raw: i128 = kani::any();
        kani::assume(dc_raw > 0);
        check_pair(Fixed::from_int(100), Fixed::ONE, Fixed::from_raw(dc_raw));
    }

    /// Whether the rounded Q32.64 product has magnitude below 2^127, i.e.
    /// whether `Fixed::mul` (which wraps) returns it exactly.
    fn mul_fits(a: Fixed, b: Fixed) -> bool {
        let (a, b) = (a.to_raw().unsigned_abs(), b.to_raw().unsigned_abs());
        let m = u128::from(u64::MAX);
        let (ah, al, bh, bl) = (a >> 64, a & m, b >> 64, b & m);
        let hh = ah * bh;
        if hh >= (1u128 << 63) {
            return false;
        }
        let r = (hh << 64)
            .checked_add(ah * bl)
            .and_then(|x| x.checked_add(al * bh))
            .and_then(|x| x.checked_add((al * bl + (1 << 63)) >> 64));
        matches!(r, Some(v) if v < (1u128 << 127))
    }
}

#[cfg(test)]
mod q11_tests {
    use super::*;

    /// `mul_mag` equals `Fixed::checked_mul` on magnitudes below `2^127`:
    /// same raw result when it fits, overflow flag exactly when it does not.
    #[test]
    fn mul_mag_matches_checked_mul() {
        let mut s = 0x6d75_6c5fu64;
        let mut next = || {
            s ^= s >> 12;
            s ^= s << 25;
            s ^= s >> 27;
            s.wrapping_mul(0x2545_F491_4F6C_DD1D)
        };
        let mut seen = [0usize; 2];
        for _ in 0..200_000 {
            let mut v = [0u128; 2];
            for x in v.iter_mut() {
                let bits = (next() % 128) as u32;
                let r = (next() as u128) << 64 | next() as u128;
                *x = if bits == 0 { 0 } else { r >> (128 - bits) };
            }
            let (a, b) = (v[0], v[1]);
            let (r, ovf) = mul_mag(a, b);
            match Fixed::from_raw(a as i128).checked_mul(Fixed::from_raw(b as i128)) {
                Some(p) => {
                    assert!(!ovf, "{a:#x} * {b:#x}: flag set but fits");
                    assert_eq!(p.to_raw(), r as i128, "{a:#x} * {b:#x}");
                }
                None => assert!(ovf, "{a:#x} * {b:#x}: overflow not flagged"),
            }
            seen[ovf as usize] += 1;
        }
        assert!(seen[0] > 10_000 && seen[1] > 10_000, "coverage {seen:?}");
        // Boundaries.
        let m = i128::MAX as u128;
        assert_eq!(mul_mag(m, 1 << 64), (m, false));
        assert!(mul_mag(m, (1 << 64) + 1).1);
        assert!(mul_mag(m, m).1);
        assert_eq!(mul_mag(0, m), (0, false));
    }

    #[test]
    fn select_divisor_cases() {
        let max = i128::MAX as u128;
        assert_eq!(select_divisor(5, 3, (0, false), 40, true), max);
        assert_eq!(select_divisor(5, 3, (0, false), 40, false), 5);
        assert_eq!(select_divisor(5, 9, (0, false), 40, false), 9);
        assert_eq!(select_divisor(5, 3, (1 << 50, false), 40, false), (1 << 10) + 1);
        assert_eq!(select_divisor(5, 3, (7, true), 40, false), max);
    }
}

#[cfg(kani)]
mod q11_kani {
    use super::*;

    /// The divisor selection of `compute_accelerations` (Q11) for all inputs
    /// with `dist_cubed, floor < 2^127` and the shifts the code uses.
    #[kani::proof]
    fn verify_select_divisor() {
        let dist_cubed: u128 = kani::any();
        let floor: u128 = kani::any();
        let gmx: u128 = kani::any();
        let ovf: bool = kani::any();
        let shift: u32 = kani::any();
        let far: bool = kani::any();
        let max = i128::MAX as u128;
        kani::assume(dist_cubed <= max && floor <= max);
        kani::assume((62 - MAX_BODY_BITS..=61).contains(&shift));
        let d = select_divisor(dist_cubed, floor, (gmx, ovf), shift, far);
        assert!(d >= 1 && d <= max);
        if far || ovf {
            assert!(d == max);
        } else {
            let acc = (gmx >> shift) + 1;
            assert!(d == dist_cubed.max(floor).max(acc));
        }
        assert!(d >= dist_cubed || far);
        assert!(d >= floor);
    }

    /// `mul_mag` equals `Fixed::mul` (narrow: one factor below `2^16`; the
    /// full width is covered by the random unit test and Lean `mulMag`).
    #[kani::proof]
    fn verify_mul_mag_matches_fixed_mul_narrow() {
        let a: u128 = kani::any();
        let b: u128 = kani::any();
        kani::assume(a <= i128::MAX as u128 && b < 1 << 16);
        let (r, ovf) = mul_mag(a, b);
        assert!(!ovf);
        assert!((Fixed::from_raw(a as i128) * Fixed::from_raw(b as i128)).to_raw() == r as i128);
    }

    /// Reference for `mul_mag`: the exact 256-bit product from eight 32-bit
    /// limbs (schoolbook, different split from `mul_mag`'s 64-bit limbs),
    /// plus `2^63`, shifted right by 64. Returns the low 128 bits and whether
    /// the shifted value is `>= 2^127`.
    fn mul_mag_reference(a: u128, b: u128) -> (u128, bool) {
        let al = [a as u32 as u64, (a >> 32) as u32 as u64, (a >> 64) as u32 as u64, (a >> 96) as u32 as u64];
        let bl = [b as u32 as u64, (b >> 32) as u32 as u64, (b >> 64) as u32 as u64, (b >> 96) as u32 as u64];
        // 8 limbs of 32 bits, little endian; carries propagate limb by limb.
        let mut p = [0u64; 8];
        let mut i = 0;
        while i < 4 {
            let mut carry = 0u64;
            let mut j = 0;
            while j < 4 {
                // al*bl <= (2^32-1)^2, + p + carry < 2^64
                let t = al[i] * bl[j] + p[i + j] + carry;
                p[i + j] = t & 0xFFFF_FFFF;
                carry = t >> 32;
                j += 1;
            }
            p[i + 4] += carry; // p[i+4] was 0 here
            i += 1;
        }
        // + 2^63 (bit 31 of limb 1)
        let mut carry = 1u64 << 31;
        let mut k = 1;
        while k < 8 {
            let t = p[k] + carry;
            p[k] = t & 0xFFFF_FFFF;
            carry = t >> 32;
            k += 1;
        }
        // The sum is below 2^256 + 2^63 only if the product is; the product is
        // at most (2^128-1)^2 = 2^256 - 2^129 + 1, so carry == 0 here.
        assert!(carry == 0);
        // >> 64: limbs 2..8 -> low 128 bits are limbs 2..6, limbs 6,7 are high.
        let r = (p[2] as u128) | (p[3] as u128) << 32 | (p[4] as u128) << 64 | (p[5] as u128) << 96;
        let high = p[6] != 0 || p[7] != 0;
        (r, high || (r >> 127) != 0)
    }

    /// `mul_mag` equals the independent 32-bit-limb reference for ALL
    /// `u128` pairs (full width; the flag and the low 128 bits).
    #[kani::proof]
    #[kani::unwind(9)]
    fn verify_mul_mag_matches_reference_full_width() {
        let a: u128 = kani::any();
        let b: u128 = kani::any();
        assert!(mul_mag(a, b) == mul_mag_reference(a, b));
    }
}
