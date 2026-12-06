//! # kelvin-core
//!
//! Fixed-point math and n-body simulation engine for the Kelvin cryptosystem.
//!
//! This crate provides:
//! - `Fixed` — Q32.64 fixed-point arithmetic (deterministic across platforms)
//! - `Vec3` — 3D vector math
//! - `OrbitalBody` — celestial body data structure
//! - Physical constants for AU-scale gravitational simulation
//! - Symplectic Verlet integrator (kick-drift-kick)
//!
//! ## Security
//!
//! **EXPERIMENTAL — NOT FOR PRODUCTION USE.** This is an experimental
//! cryptosystem that has not undergone formal cryptanalysis.
//!
//! ## What This Crate Is Not For
//!
//! This crate is **not** a cryptographic protocol implementation. It provides
//! only the core mathematical primitives (fixed-point arithmetic, n-body
//! simulation, physical constants). If you need to encrypt or decrypt data,
//! use the [`kelvin`] crate which builds protocol-level encryption on top
//! of these primitives.
//!
//! This crate is also **not** a general-purpose simulation library. While it
//! provides Verlet and Euler integrators, these are tuned for bit-exact
//! determinism and cost, not for astrophysical accuracy.
//!
//! The simulation is a **cost parameter** (a sequential work factor), not a
//! security argument: the rounded Verlet step is exactly invertible
//! (`tests/verlet_reversal.rs`), so the integrator is not one-way. Kelvin's
//! security rests on SHAKE256 (128-bit post-quantum); C1-C6 are conjectures
//! or observations.
//!
//! ## no-std support
//!
//! This crate is `no_std` compatible. It has no runtime dependencies.
//!
//! ## References
//!
//! - Goldberg, D. (1991). "What Every Computer Scientist Should Know About
//!   Floating-Point Arithmetic." *ACM Computing Surveys*, 23(1), 5–48.
//! - Verlet, L. (1967). "Computer 'Experiments' on Classical Fluids."
//!   *Physical Review*, 159(1), 98–103.
//! - Hairer, E., Lubich, C., & Wanner, G. (2006). *Geometric Numerical
//!   Integration* (2nd ed.). Springer.
//! - Wisdom, J., & Holman, M. (1991). "Symplectic Maps for the N-Body
//!   Problem." *The Astronomical Journal*, 102(4), 1528–1538.
//! - Murray, C. D., & Dermott, S. F. (1999). *Solar System Dynamics*.
//!   Cambridge University Press.

#![no_std]
#![deny(unsafe_code)]
#![forbid(unsafe_code)]
#![warn(missing_docs, missing_debug_implementations)]

mod body;
mod reference;
mod period_detection;
mod quantum;
mod constants;
mod fixed_math;
mod integrator;
mod stability;

/// Corrected Kani harnesses that live in `proofs/kani/*.rs`.
///
/// Only compiled when Kani sets `cfg(kani)`, so normal builds are unaffected.
#[cfg(kani)]
extern crate alloc;
#[cfg(kani)]
mod kani_harnesses;

/// Integration method for the n-body gravitational simulation.
///
/// - **Verlet** (default): Symplectic Velocity Verlet. Energy-conserving,
///   time-reversible. Provides stable, deterministic chaos.
/// - **Euler**: Explicit Euler integration. Numerical instability amplifies
///   chaos ~10x faster than Verlet, but may cause body ejection in some
///   configurations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IntegrationMethod {
    /// Symplectic Velocity Verlet (default, energy-conserving).
    #[default]
    Verlet,
    /// Explicit Euler (numerically unstable, may cause ejection).
    Euler,
}

pub use body::{OrbitalBody, Vec3};
pub use constants::{
    DEFAULT_DT, DEFAULT_G, DEFAULT_RESEED_INTERVAL, DEFAULT_STEPS, EJECTION_ENERGY_THRESHOLD,
    MAX_BODIES, MAX_DT, MIN_BODIES, MIN_DT, MIN_SEPARATION, MONITOR_INTERVAL, SOFTENING_FACTOR,
    SOLAR_MASS,
};
pub use fixed_math::Fixed;
pub use integrator::{compute_accelerations, euler_step, simulate, verlet_step};
pub use period_detection::{detect_orbital_period, find_cycle, Cycle};
pub use quantum::{quantum_oracle, QUANTUM_QUERY_LOWER_BOUND};
pub use reference::compute_lyapunov_high_prec;
pub use stability::{detect_collapse, gravitational_potential, is_body_ejected, simulate_with_monitoring,
    simulate_with_monitoring_euler, StabilityError};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fixed_basics() {
        assert_eq!(Fixed::ZERO, Fixed::from_int(0));
        assert_eq!(Fixed::ONE, Fixed::from_int(1));
    }

    #[test]
    fn test_vec3_basics() {
        let v = Vec3::ZERO;
        assert_eq!(v.x, Fixed::ZERO);
        assert_eq!(v.y, Fixed::ZERO);
        assert_eq!(v.z, Fixed::ZERO);
    }
}
