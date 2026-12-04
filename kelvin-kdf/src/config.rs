//! Orbital configuration — the shared secret format.
//!
//! The `OrbitalConfig` defines the initial conditions for the n-body
//! simulation. It is the shared secret between communicating parties.
//!
//! All non-trivial parameters are part of the config — there are no
//! hidden constants that could cause two parties to diverge.

use alloc::vec::Vec;

use kelvin_core::{
    Fixed, OrbitalBody, Vec3, EJECTION_ENERGY_THRESHOLD, MAX_BODIES, MAX_DT, MIN_BODIES, MIN_DT,
    MIN_SEPARATION, MONITOR_INTERVAL,
};
use zeroize::Zeroize;

/// Size of the extra binary fields beyond the core body + simulation data.
///
/// Layout: min_separation(16) + ejection_energy_threshold(16) + monitor_interval(8)
///         + min_bodies(4) + max_bodies(4) + min_dt(16) + max_dt(16)
///         + min_g(16) + max_g(16) + expansion_factor(8) + max_bytes_per_key(8)
///         = 128 bytes
const BINARY_EXTRA_SIZE: usize = 16 + 16 + 8 + 4 + 4 + 16 + 16 + 16 + 16 + 8 + 8;

/// Orbital configuration — the shared secret.
///
/// Contains:
/// - Initial positions, velocities, and masses of all bodies
/// - Simulation parameters (steps, dt, softening, G)
/// - Stability thresholds (min_separation, ejection_energy, monitor_interval)
/// - Validation bounds (min/max bodies, dt, G)
///
/// Every non-trivial parameter is part of the config so that two parties
/// with different compiled versions still derive identical keystreams.
#[derive(Clone)]
pub struct OrbitalConfig {
    /// Initial orbital bodies.
    pub bodies: Vec<OrbitalBody>,
    /// Total number of simulation steps.
    pub total_steps: u64,
    /// Steps between key schedule reseeds.
    pub reseed_interval: u64,
    /// Time step in years.
    pub dt: Fixed,
    /// Softening factor in AU.
    pub softening: Fixed,
    /// Gravitational constant G.
    pub g: Fixed,

    // ── Stability thresholds (part of the key) ──
    /// Minimum allowed separation between any two bodies (in AU).
    /// If any pair comes closer, the system is considered collapsed.
    /// Default: ~6e-8 AU ≈ 9 km.
    pub min_separation: Fixed,
    /// Energy threshold for detecting unbound (ejected) bodies.
    /// A body with total specific energy >= this threshold is ejected.
    /// Default: ~1.9e-6 (relative energy).
    pub ejection_energy_threshold: Fixed,
    /// Steps between stability checks during simulation.
    /// Default: 10,000 (1% of a standard simulation).
    pub monitor_interval: u64,

    // ── Validation bounds (part of the key) ──
    /// Minimum number of bodies required.
    /// Default: 5.
    pub min_bodies: usize,
    /// Maximum number of bodies supported.
    /// Default: 100.
    pub max_bodies: usize,
    /// Minimum allowed time step in years.
    /// Default: ~1e-8 yr (0.315 seconds).
    pub min_dt: Fixed,
    /// Maximum allowed time step in years.
    /// Default: ~1e-1 yr (36.5 days).
    pub max_dt: Fixed,
    /// Minimum allowed gravitational constant.
    /// Default: 1.0.
    pub min_g: Fixed,
    /// Maximum allowed gravitational constant.
    /// Default: 1000.0.
    pub max_g: Fixed,

    // ── Key schedule expansion ──
    /// Multiplier for the virtual step budget (safe_steps).
    ///
    /// Each key schedule reseed consumes `reseed_interval` virtual steps.
    /// The total virtual budget is `min_chaos_steps × expansion_factor`.
    /// Default: 1 (no expansion). Max: 10,000.
    ///
    /// Cryptographically safe: HKDF-SHA512 can derive millions of keys
    /// from a single 2048-byte seed. The expansion factor only affects
    /// the exhaustion limit, not the key derivation itself.
    pub expansion_factor: u64,
    /// Maximum safe bytes per key before automatic rotation.
    ///
    /// Default: 4 GiB (1 << 32). Max: 256 GiB (RFC 8439 ChaCha20 limit).
    /// Larger values reduce key rotation frequency at the cost of
    /// increased exposure if a key is compromised.
    pub max_bytes_per_key: u64,
}

/// Secret material is omitted from the output.
impl core::fmt::Debug for OrbitalConfig {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("OrbitalConfig")
            .field("body_count", &self.bodies.len())
            .field("total_steps", &self.total_steps)
            .field("reseed_interval", &self.reseed_interval)
            .field("monitor_interval", &self.monitor_interval)
            .finish_non_exhaustive()
    }
}

impl OrbitalConfig {
    /// Create a new orbital configuration.
    ///
    /// Returns an error if validation fails.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        bodies: Vec<OrbitalBody>,
        total_steps: u64,
        reseed_interval: u64,
        dt: Fixed,
        softening: Fixed,
        g: Fixed,
    ) -> Result<Self, ConfigError> {
        // Use defaults for all stability/validation fields
        OrbitalConfig::new_full(
            bodies,
            total_steps,
            reseed_interval,
            dt,
            softening,
            g,
            MIN_SEPARATION,
            EJECTION_ENERGY_THRESHOLD,
            MONITOR_INTERVAL,
            MIN_BODIES,
            MAX_BODIES,
            MIN_DT,
            MAX_DT,
            Fixed::from_int(1),
            Fixed::from_int(1000),
        )
    }

    /// Create a new orbital configuration with all parameters specified.
    ///
    /// Every non-trivial parameter is explicit — no hidden constants.
    #[allow(clippy::too_many_arguments)]
    pub fn new_full(
        bodies: Vec<OrbitalBody>,
        total_steps: u64,
        reseed_interval: u64,
        dt: Fixed,
        softening: Fixed,
        g: Fixed,
        min_separation: Fixed,
        ejection_energy_threshold: Fixed,
        monitor_interval: u64,
        min_bodies: usize,
        max_bodies: usize,
        min_dt: Fixed,
        max_dt: Fixed,
        min_g: Fixed,
        max_g: Fixed,
    ) -> Result<Self, ConfigError> {
        OrbitalConfig::new_full_ext(
            bodies,
            total_steps,
            reseed_interval,
            dt,
            softening,
            g,
            min_separation,
            ejection_energy_threshold,
            monitor_interval,
            min_bodies,
            max_bodies,
            min_dt,
            max_dt,
            min_g,
            max_g,
            1,       // default expansion_factor
            1 << 32, // default max_bytes_per_key (4 GiB)
        )
    }

    /// Create a new orbital configuration with all parameters including
    /// key schedule expansion settings.
    ///
    /// `expansion_factor` multiplies the virtual step budget (default: 1, max: 10,000).
    /// `max_bytes_per_key` sets the safe byte limit per key (default: 4 GiB, max: 256 GiB).
    #[allow(clippy::too_many_arguments)]
    pub fn new_full_ext(
        bodies: Vec<OrbitalBody>,
        total_steps: u64,
        reseed_interval: u64,
        dt: Fixed,
        softening: Fixed,
        g: Fixed,
        min_separation: Fixed,
        ejection_energy_threshold: Fixed,
        monitor_interval: u64,
        min_bodies: usize,
        max_bodies: usize,
        min_dt: Fixed,
        max_dt: Fixed,
        min_g: Fixed,
        max_g: Fixed,
        expansion_factor: u64,
        max_bytes_per_key: u64,
    ) -> Result<Self, ConfigError> {
        let config = OrbitalConfig {
            bodies,
            total_steps,
            reseed_interval,
            dt,
            softening,
            g,
            min_separation,
            ejection_energy_threshold,
            monitor_interval,
            min_bodies,
            max_bodies,
            min_dt,
            max_dt,
            min_g,
            max_g,
            expansion_factor,
            max_bytes_per_key,
        };
        config.validate()?;
        Ok(config)
    }

    /// Validate the configuration.
    ///
    /// Checks:
    /// - Number of bodies is within [min_bodies, max_bodies]
    /// - All masses are positive
    /// - dt is within [min_dt, max_dt]
    /// - softening is positive
    /// - total_steps > 0
    /// - reseed_interval > 0 and <= total_steps
    /// - G is within [min_g, max_g]
    /// - min_separation > 0
    /// - ejection_energy_threshold > 0
    /// - monitor_interval > 0
    /// - min_bodies >= 2 (need at least 2 for any dynamics)
    /// - max_bodies >= min_bodies
    /// - min_dt > 0, max_dt >= min_dt
    /// - min_g > 0, max_g >= min_g
    ///
    /// Bodyguard checks (reject bad systems at creation time):
    /// - No two bodies at identical positions (zero distance)
    /// - No body already on escape trajectory at step 0
    /// - No two bodies already closer than min_separation at step 0
    pub fn validate(&self) -> Result<(), ConfigError> {
        // ── Validation bound sanity ──
        if self.min_bodies < 2 {
            return Err(ConfigError::InvalidMinBodies(self.min_bodies));
        }
        if self.max_bodies < self.min_bodies {
            return Err(ConfigError::InvalidMaxBodies {
                max: self.max_bodies,
                min: self.min_bodies,
            });
        }
        if self.min_dt <= Fixed::ZERO {
            return Err(ConfigError::InvalidMinDt(self.min_dt));
        }
        if self.max_dt < self.min_dt {
            return Err(ConfigError::InvalidMaxDt { max: self.max_dt, min: self.min_dt });
        }
        if self.min_g <= Fixed::ZERO {
            return Err(ConfigError::InvalidMinG(self.min_g));
        }
        if self.max_g < self.min_g {
            return Err(ConfigError::InvalidMaxG { max: self.max_g, min: self.min_g });
        }

        // ── Body count ──
        if self.bodies.len() < self.min_bodies {
            return Err(ConfigError::TooFewBodies {
                count: self.bodies.len(),
                min: self.min_bodies,
            });
        }
        if self.bodies.len() > self.max_bodies {
            return Err(ConfigError::TooManyBodies {
                count: self.bodies.len(),
                max: self.max_bodies,
            });
        }

        // ── Masses ──
        for (i, body) in self.bodies.iter().enumerate() {
            if body.mass <= Fixed::ZERO {
                return Err(ConfigError::NonPositiveMass { body_index: i });
            }
        }

        // ── Simulation parameters ──
        if self.dt < self.min_dt || self.dt > self.max_dt {
            return Err(ConfigError::InvalidDt {
                dt: self.dt,
                min_dt: self.min_dt,
                max_dt: self.max_dt,
            });
        }
        if self.softening <= Fixed::ZERO {
            return Err(ConfigError::InvalidSoftening);
        }
        if self.total_steps == 0 {
            return Err(ConfigError::ZeroSteps);
        }
        if self.reseed_interval == 0 || self.reseed_interval > self.total_steps {
            return Err(ConfigError::InvalidReseedInterval);
        }
        if self.g < self.min_g || self.g > self.max_g {
            return Err(ConfigError::InvalidG { g: self.g, min_g: self.min_g, max_g: self.max_g });
        }

        // ── G times each mass must fit in Q32.64 ──
        // `compute_accelerations` floors `dist_cubed` from `G * mass`; that
        // floor keeps the force factor in range only if this product itself
        // fits (`floor_mul_fits` in proofs/lean/src/KelvinProofs/QuotientRange.lean).
        for (i, body) in self.bodies.iter().enumerate() {
            if !q64_product_fits(self.g, body.mass) {
                return Err(ConfigError::GravityMassOverflow { body_index: i });
            }
        }

        // ── Stability thresholds ──
        if self.min_separation <= Fixed::ZERO {
            return Err(ConfigError::InvalidMinSeparation(self.min_separation));
        }
        if self.ejection_energy_threshold <= Fixed::ZERO {
            return Err(ConfigError::InvalidEjectionThreshold(self.ejection_energy_threshold));
        }
        if self.monitor_interval == 0 {
            return Err(ConfigError::InvalidMonitorInterval);
        }

        // ── Key schedule expansion ──
        if self.expansion_factor < 1 {
            return Err(ConfigError::InvalidExpansionFactor(self.expansion_factor));
        }
        if self.expansion_factor > 10_000 {
            return Err(ConfigError::InvalidExpansionFactor(self.expansion_factor));
        }
        if self.max_bytes_per_key < 1 {
            return Err(ConfigError::InvalidMaxBytesPerKey(self.max_bytes_per_key));
        }
        // Max 256 GiB (RFC 8439 ChaCha20 limit: 2^32 - 1 blocks × 64 bytes)
        let max_allowed_bytes: u64 = (1u64 << 32).saturating_sub(1) * 64;
        if self.max_bytes_per_key > max_allowed_bytes {
            return Err(ConfigError::InvalidMaxBytesPerKey(self.max_bytes_per_key));
        }

        // ── Bodyguard: reject bad systems at creation time ──

        // 1. Check for identical positions (zero distance)
        for i in 0..self.bodies.len() {
            for j in (i + 1)..self.bodies.len() {
                let diff = self.bodies[j].position - self.bodies[i].position;
                if diff.length_squared() == Fixed::ZERO {
                    return Err(ConfigError::IdenticalPositions { body_i: i, body_j: j });
                }
            }
        }

        // 2. Check for initial collapse (bodies already too close)
        for i in 0..self.bodies.len() {
            for j in (i + 1)..self.bodies.len() {
                let diff = self.bodies[j].position - self.bodies[i].position;
                let dist = diff.length();
                if dist < self.min_separation {
                    return Err(ConfigError::InitialCollapse {
                        body_i: i,
                        body_j: j,
                        distance: dist,
                        min_separation: self.min_separation,
                    });
                }
            }
        }

        // 3. Check for initial ejection (body already on escape trajectory)
        for i in 0..self.bodies.len() {
            if kelvin_core::is_body_ejected(
                i,
                &self.bodies,
                self.g,
                self.softening,
                self.ejection_energy_threshold,
            ) {
                return Err(ConfigError::InitialEjection { body_index: i });
            }
        }

        Ok(())
    }

    /// Format: [n_bodies: u32][body_data: n × 112 bytes][total_steps: u64]
    ///         [reseed_interval: u64][dt: i128][softening: i128][g: i128]
    ///         [min_separation: i128][ejection_energy_threshold: i128]
    ///         [monitor_interval: u64][min_bodies: u32][max_bodies: u32]
    ///         [min_dt: i128][max_dt: i128][min_g: i128][max_g: i128]
    ///         [expansion_factor: u64][max_bytes_per_key: u64]
    pub fn to_binary(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(
            4 + self.bodies.len() * 112 + 8 + 8 + 16 + 16 + 16 + BINARY_EXTRA_SIZE,
        );

        // Number of bodies (u32)
        buf.extend_from_slice(&(self.bodies.len() as u32).to_le_bytes());

        // Body data
        for body in &self.bodies {
            buf.extend_from_slice(&body.mass.to_raw().to_le_bytes());
            buf.extend_from_slice(&body.position.x.to_raw().to_le_bytes());
            buf.extend_from_slice(&body.position.y.to_raw().to_le_bytes());
            buf.extend_from_slice(&body.position.z.to_raw().to_le_bytes());
            buf.extend_from_slice(&body.velocity.x.to_raw().to_le_bytes());
            buf.extend_from_slice(&body.velocity.y.to_raw().to_le_bytes());
            buf.extend_from_slice(&body.velocity.z.to_raw().to_le_bytes());
        }

        // Simulation parameters
        buf.extend_from_slice(&self.total_steps.to_le_bytes());
        buf.extend_from_slice(&self.reseed_interval.to_le_bytes());
        buf.extend_from_slice(&self.dt.to_raw().to_le_bytes());
        buf.extend_from_slice(&self.softening.to_raw().to_le_bytes());
        buf.extend_from_slice(&self.g.to_raw().to_le_bytes());

        // Stability thresholds
        buf.extend_from_slice(&self.min_separation.to_raw().to_le_bytes());
        buf.extend_from_slice(&self.ejection_energy_threshold.to_raw().to_le_bytes());
        buf.extend_from_slice(&self.monitor_interval.to_le_bytes());

        // Validation bounds
        buf.extend_from_slice(&(self.min_bodies as u32).to_le_bytes());
        buf.extend_from_slice(&(self.max_bodies as u32).to_le_bytes());
        buf.extend_from_slice(&self.min_dt.to_raw().to_le_bytes());
        buf.extend_from_slice(&self.max_dt.to_raw().to_le_bytes());
        buf.extend_from_slice(&self.min_g.to_raw().to_le_bytes());
        buf.extend_from_slice(&self.max_g.to_raw().to_le_bytes());

        // Key schedule expansion
        buf.extend_from_slice(&self.expansion_factor.to_le_bytes());
        buf.extend_from_slice(&self.max_bytes_per_key.to_le_bytes());

        buf
    }

    /// Deserialize from binary format.
    ///
    /// Returns an error if:
    /// - The data is too short for the declared header
    /// - Trailing bytes remain after parsing (rejects malformed data)
    /// - The parsed configuration fails validation
    pub fn from_binary(data: &[u8]) -> Result<Self, ConfigError> {
        let mut offset = 0;

        if data.len() < 4 {
            return Err(ConfigError::InvalidBinary("data too short".into()));
        }

        let n_bodies = u32::from_le_bytes([
            data[offset],
            data[offset + 1],
            data[offset + 2],
            data[offset + 3],
        ]) as usize;
        offset += 4;

        let body_size = 112; // 7 × i128
        let header_size = 4 + n_bodies * body_size + 8 + 8 + 16 + 16 + 16 + BINARY_EXTRA_SIZE;

        if data.len() < header_size {
            return Err(ConfigError::InvalidBinary("data too short for bodies".into()));
        }

        let mut bodies = Vec::with_capacity(n_bodies);
        for _ in 0..n_bodies {
            let mass = Fixed::from_raw(i128::from_le_bytes(
                data[offset..offset + 16]
                    .try_into()
                    .map_err(|_| ConfigError::InvalidBinary("body mass read failed".into()))?,
            ));
            offset += 16;

            let px = Fixed::from_raw(i128::from_le_bytes(
                data[offset..offset + 16].try_into().map_err(|_| {
                    ConfigError::InvalidBinary("body position x read failed".into())
                })?,
            ));
            offset += 16;
            let py = Fixed::from_raw(i128::from_le_bytes(
                data[offset..offset + 16].try_into().map_err(|_| {
                    ConfigError::InvalidBinary("body position y read failed".into())
                })?,
            ));
            offset += 16;
            let pz = Fixed::from_raw(i128::from_le_bytes(
                data[offset..offset + 16].try_into().map_err(|_| {
                    ConfigError::InvalidBinary("body position z read failed".into())
                })?,
            ));
            offset += 16;

            let vx = Fixed::from_raw(i128::from_le_bytes(
                data[offset..offset + 16].try_into().map_err(|_| {
                    ConfigError::InvalidBinary("body velocity x read failed".into())
                })?,
            ));
            offset += 16;
            let vy = Fixed::from_raw(i128::from_le_bytes(
                data[offset..offset + 16].try_into().map_err(|_| {
                    ConfigError::InvalidBinary("body velocity y read failed".into())
                })?,
            ));
            offset += 16;
            let vz = Fixed::from_raw(i128::from_le_bytes(
                data[offset..offset + 16].try_into().map_err(|_| {
                    ConfigError::InvalidBinary("body velocity z read failed".into())
                })?,
            ));
            offset += 16;

            bodies.push(OrbitalBody::new(mass, Vec3::new(px, py, pz), Vec3::new(vx, vy, vz)));
        }

        let total_steps = u64::from_le_bytes(
            data[offset..offset + 8]
                .try_into()
                .map_err(|_| ConfigError::InvalidBinary("total_steps read failed".into()))?,
        );
        offset += 8;

        let reseed_interval = u64::from_le_bytes(
            data[offset..offset + 8]
                .try_into()
                .map_err(|_| ConfigError::InvalidBinary("reseed_interval read failed".into()))?,
        );
        offset += 8;

        let dt = Fixed::from_raw(i128::from_le_bytes(
            data[offset..offset + 16]
                .try_into()
                .map_err(|_| ConfigError::InvalidBinary("dt read failed".into()))?,
        ));
        offset += 16;

        let softening = Fixed::from_raw(i128::from_le_bytes(
            data[offset..offset + 16]
                .try_into()
                .map_err(|_| ConfigError::InvalidBinary("softening read failed".into()))?,
        ));
        offset += 16;

        let g = Fixed::from_raw(i128::from_le_bytes(
            data[offset..offset + 16]
                .try_into()
                .map_err(|_| ConfigError::InvalidBinary("g read failed".into()))?,
        ));
        offset += 16;

        // Stability thresholds
        let min_separation = Fixed::from_raw(i128::from_le_bytes(
            data[offset..offset + 16]
                .try_into()
                .map_err(|_| ConfigError::InvalidBinary("min_separation read failed".into()))?,
        ));
        offset += 16;

        let ejection_energy_threshold =
            Fixed::from_raw(i128::from_le_bytes(data[offset..offset + 16].try_into().map_err(
                |_| ConfigError::InvalidBinary("ejection_energy_threshold read failed".into()),
            )?));
        offset += 16;

        let monitor_interval = u64::from_le_bytes(
            data[offset..offset + 8]
                .try_into()
                .map_err(|_| ConfigError::InvalidBinary("monitor_interval read failed".into()))?,
        );
        offset += 8;

        // Validation bounds
        let min_bodies = u32::from_le_bytes([
            data[offset],
            data[offset + 1],
            data[offset + 2],
            data[offset + 3],
        ]) as usize;
        offset += 4;

        let max_bodies = u32::from_le_bytes([
            data[offset],
            data[offset + 1],
            data[offset + 2],
            data[offset + 3],
        ]) as usize;
        offset += 4;

        let min_dt = Fixed::from_raw(i128::from_le_bytes(
            data[offset..offset + 16]
                .try_into()
                .map_err(|_| ConfigError::InvalidBinary("min_dt read failed".into()))?,
        ));
        offset += 16;

        let max_dt = Fixed::from_raw(i128::from_le_bytes(
            data[offset..offset + 16]
                .try_into()
                .map_err(|_| ConfigError::InvalidBinary("max_dt read failed".into()))?,
        ));
        offset += 16;

        let min_g = Fixed::from_raw(i128::from_le_bytes(
            data[offset..offset + 16]
                .try_into()
                .map_err(|_| ConfigError::InvalidBinary("min_g read failed".into()))?,
        ));
        offset += 16;

        let max_g = Fixed::from_raw(i128::from_le_bytes(
            data[offset..offset + 16]
                .try_into()
                .map_err(|_| ConfigError::InvalidBinary("max_g read failed".into()))?,
        ));
        offset += 16;

        // Key schedule expansion
        let expansion_factor = u64::from_le_bytes(
            data[offset..offset + 8]
                .try_into()
                .map_err(|_| ConfigError::InvalidBinary("expansion_factor read failed".into()))?,
        );
        offset += 8;

        let max_bytes_per_key = u64::from_le_bytes(
            data[offset..offset + 8]
                .try_into()
                .map_err(|_| ConfigError::InvalidBinary("max_bytes_per_key read failed".into()))?,
        );
        offset += 8;

        // Check for trailing bytes — reject malformed data
        if offset != data.len() {
            return Err(ConfigError::InvalidBinary(format!(
                "trailing bytes: expected {} bytes, got {}",
                offset,
                data.len()
            )));
        }

        let config = OrbitalConfig {
            bodies,
            total_steps,
            reseed_interval,
            dt,
            softening,
            g,
            min_separation,
            ejection_energy_threshold,
            monitor_interval,
            min_bodies,
            max_bodies,
            min_dt,
            max_dt,
            min_g,
            max_g,
            expansion_factor,
            max_bytes_per_key,
        };
        config.validate()?;
        Ok(config)
    }
}

impl Drop for OrbitalConfig {
    fn drop(&mut self) {
        // Zeroize the bodies (mass, position, velocity) — the shared secret
        self.bodies.zeroize();
        // Zeroize simulation parameters
        self.total_steps.zeroize();
        self.reseed_interval.zeroize();
        self.dt.zeroize();
        self.softening.zeroize();
        self.g.zeroize();
        // Zeroize stability thresholds
        self.min_separation.zeroize();
        self.ejection_energy_threshold.zeroize();
        self.monitor_interval.zeroize();
        // Zeroize validation bounds
        self.min_bodies.zeroize();
        self.max_bodies.zeroize();
        self.min_dt.zeroize();
        self.max_dt.zeroize();
        self.min_g.zeroize();
        self.max_g.zeroize();
        // Zeroize key schedule expansion
        self.expansion_factor.zeroize();
        self.max_bytes_per_key.zeroize();
    }
}

/// Errors from configuration validation.
#[derive(Clone, Debug, thiserror::Error)]
pub enum ConfigError {
    /// Too few bodies.
    #[error("too few bodies: {count}, need at least {min}")]
    TooFewBodies {
        /// Number of bodies provided.
        count: usize,
        /// Minimum required.
        min: usize,
    },
    /// Too many bodies.
    #[error("too many bodies: {count}, max is {max}")]
    TooManyBodies {
        /// Number of bodies provided.
        count: usize,
        /// Maximum allowed.
        max: usize,
    },
    /// A body has non-positive mass.
    #[error("body {body_index} has non-positive mass")]
    NonPositiveMass {
        /// Index of the offending body.
        body_index: usize,
    },

    /// `G` times this body's mass does not fit in Q32.64.
    #[error("G times the mass of body {body_index} exceeds the Q32.64 range")]
    GravityMassOverflow {
        /// Index of the offending body.
        body_index: usize,
    },
    /// Time step is outside acceptable bounds.
    #[error("time step {dt} is outside acceptable range [{min_dt}, {max_dt}]")]
    InvalidDt {
        /// The provided time step.
        dt: Fixed,
        /// Minimum allowed time step.
        min_dt: Fixed,
        /// Maximum allowed time step.
        max_dt: Fixed,
    },
    /// Softening factor must be positive.
    #[error("softening factor must be positive")]
    InvalidSoftening,
    /// Total steps must be > 0.
    #[error("total steps must be > 0")]
    ZeroSteps,
    /// Reseed interval must be > 0 and <= total_steps.
    #[error("reseed interval must be > 0 and <= total_steps")]
    InvalidReseedInterval,
    /// Gravitational constant is outside bounds.
    #[error("gravitational constant {g} is outside range [{min_g}, {max_g}]")]
    InvalidG {
        /// The provided G.
        g: Fixed,
        /// Minimum allowed G.
        min_g: Fixed,
        /// Maximum allowed G.
        max_g: Fixed,
    },
    /// Serialization error.
    #[error("serialization error: {0}")]
    Serialization(String),
    /// Invalid binary data.
    #[error("invalid binary data: {0}")]
    InvalidBinary(String),

    // ── New validation bound errors ──
    /// Minimum bodies must be >= 2.
    #[error("min_bodies must be >= 2, got {0}")]
    InvalidMinBodies(usize),
    /// Maximum bodies must be >= minimum bodies.
    #[error("max_bodies {max} must be >= min_bodies {min}")]
    InvalidMaxBodies {
        /// Maximum bodies provided.
        max: usize,
        /// Minimum bodies.
        min: usize,
    },
    /// Minimum dt must be positive.
    #[error("min_dt must be positive, got {0}")]
    InvalidMinDt(Fixed),
    /// Maximum dt must be >= minimum dt.
    #[error("max_dt {max} must be >= min_dt {min}")]
    InvalidMaxDt {
        /// Maximum dt provided.
        max: Fixed,
        /// Minimum dt.
        min: Fixed,
    },
    /// Minimum G must be positive.
    #[error("min_g must be positive, got {0}")]
    InvalidMinG(Fixed),
    /// Maximum G must be >= minimum G.
    #[error("max_g {max} must be >= min_g {min}")]
    InvalidMaxG {
        /// Maximum G provided.
        max: Fixed,
        /// Minimum G.
        min: Fixed,
    },

    // ── Stability threshold errors ──
    /// Minimum separation must be positive.
    #[error("min_separation must be positive, got {0}")]
    InvalidMinSeparation(Fixed),
    /// Ejection energy threshold must be positive.
    #[error("ejection_energy_threshold must be positive, got {0}")]
    InvalidEjectionThreshold(Fixed),
    /// Monitor interval must be > 0.
    #[error("monitor_interval must be > 0")]
    InvalidMonitorInterval,

    // ── Key schedule expansion errors ──
    /// Expansion factor must be >= 1 and <= 10,000.
    #[error("expansion_factor must be >= 1 and <= 10,000, got {0}")]
    InvalidExpansionFactor(u64),
    /// Max bytes per key must be >= 1 and <= 256 GiB.
    #[error("max_bytes_per_key must be >= 1 and <= 256 GiB, got {0}")]
    InvalidMaxBytesPerKey(u64),

    // ── Bodyguard errors ──
    /// Two bodies have identical positions (zero distance).
    #[error("bodies {body_i} and {body_j} have identical positions")]
    IdenticalPositions {
        /// Index of the first body.
        body_i: usize,
        /// Index of the second body.
        body_j: usize,
    },
    /// Two bodies are already closer than min_separation at step 0.
    #[error("bodies {body_i} and {body_j} are too close: distance {distance} < min_separation {min_separation}")]
    InitialCollapse {
        /// Index of the first body.
        body_i: usize,
        /// Index of the second body.
        body_j: usize,
        /// Distance between the bodies.
        distance: Fixed,
        /// Minimum allowed separation.
        min_separation: Fixed,
    },
    /// A body is already on an escape trajectory at step 0.
    #[error("body {body_index} is already on an escape trajectory at step 0")]
    InitialEjection {
        /// Index of the ejected body.
        body_index: usize,
    },
}

/// Whether the Q32.64 product `a * b`, rounded as `Fixed::mul` rounds it, has a
/// magnitude below `2^127` raw, so that `Fixed::mul` returns it exactly.
///
/// Computes `|a| * |b| + 2^63` exactly in 256 bits. The rounded product is that
/// value shifted right by 64, and it is below `2^127` exactly when the high
/// 128-bit word is below `2^63`. Used only during validation, on public
/// parameters, so it need not be constant-time.
fn q64_product_fits(a: Fixed, b: Fixed) -> bool {
    let a = a.to_raw().unsigned_abs();
    let b = b.to_raw().unsigned_abs();
    let mask = u128::from(u64::MAX);
    let (a_hi, a_lo) = (a >> 64, a & mask);
    let (b_hi, b_lo) = (b >> 64, b & mask);

    // Each partial product is below 2^128 and the total below 2^254, so `hi`
    // cannot overflow.
    let mut lo = a_lo * b_lo;
    let mut hi = a_hi * b_hi;
    for mid in [a_hi * b_lo, a_lo * b_hi] {
        let (sum, carry) = lo.overflowing_add(mid << 64);
        lo = sum;
        hi += (mid >> 64) + u128::from(carry);
    }
    let (_, carry) = lo.overflowing_add(1u128 << 63);
    hi += u128::from(carry);
    hi < (1u128 << 63)
}

/// Reference: the exact rounded product, computed in 256 bits by hand
/// with four u64 limbs.
#[cfg(any(test, kani))]
fn reference_fits(a: Fixed, b: Fixed) -> bool {
    let a = a.to_raw().unsigned_abs();
    let b = b.to_raw().unsigned_abs();
    let al = [a as u64, (a >> 64) as u64];
    let bl = [b as u64, (b >> 64) as u64];
    let mut limbs = [0u128; 5];
    for (i, &x) in al.iter().enumerate() {
        for (j, &y) in bl.iter().enumerate() {
            let p = u128::from(x) * u128::from(y);
            limbs[i + j] += p & u128::from(u64::MAX);
            limbs[i + j + 1] += p >> 64;
        }
    }
    limbs[0] += 1u128 << 63;
    for k in 0..4 {
        let c = limbs[k] >> 64;
        limbs[k] &= u128::from(u64::MAX);
        limbs[k + 1] += c;
    }
    // value >> 64 < 2^127  <=>  value < 2^191  <=>  limbs 3 and 4 are zero
    // and limb 2 (bits 128..191) is below 2^63.
    limbs[4] == 0 && limbs[3] == 0 && limbs[2] < (1u128 << 63)
}

#[cfg(test)]
pub(crate) mod product_fit_tests {
    use super::*;

    #[test]
    fn product_fit_matches_reference() {
        let samples: [i128; 10] = [
            0,
            1,
            1 << 63,
            1 << 64,
            (1 << 64) + 12345,
            i128::MAX,
            i128::MAX >> 1,
            (1 << 127) / 40,
            0x0027_7A79_937C_8BBC_0000, // default G
            -(1 << 70),
        ];
        for &a in &samples {
            for &b in &samples {
                let (fa, fb) = (Fixed::from_raw(a), Fixed::from_raw(b));
                assert_eq!(
                    q64_product_fits(fa, fb),
                    reference_fits(fa, fb),
                    "a = {a:#x}, b = {b:#x}"
                );
            }
        }
    }

    /// Q7 (cargo-mutants, 2026-12-03): four survivors in `q64_product_fits`
    /// (the carry handling and the final bound). Random pairs of every
    /// magnitude, and pairs whose product sits within a few units of the
    /// 2^191 limit, against the independent four-limb reference.
    #[test]
    fn product_fit_matches_reference_randomised_and_at_the_limit() {
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for _ in 0..200_000 {
            let wide = |n: &mut dyn FnMut() -> u64| {
                let bits = (n() % 127) as u32 + 1;
                let v = (u128::from(n()) << 64 | u128::from(n())) >> (128 - bits);
                v as i128
            };
            let (x, y) = (wide(&mut next), wide(&mut next));
            let (x, y) = (if next() & 1 == 1 { -x } else { x }, y);
            let (fa, fb) = (Fixed::from_raw(x), Fixed::from_raw(y));
            assert_eq!(q64_product_fits(fa, fb), reference_fits(fa, fb), "a = {x:#x}, b = {y:#x}");
        }
        // Products at the boundary: for each `a`, binary-search the largest `b`
        // the reference accepts (fits is monotone in `b`), then test the pairs
        // either side of it.
        for k in 1..127u32 {
            for d in 0..3i128 {
                let a = (1i128 << k) + d;
                let (mut lo, mut hi) = (1i128, i128::MAX);
                while lo < hi {
                    let mid = lo + (hi - lo + 1) / 2;
                    if reference_fits(Fixed::from_raw(a), Fixed::from_raw(mid)) {
                        lo = mid;
                    } else {
                        hi = mid - 1;
                    }
                }
                for b in [lo - 1, lo, lo.saturating_add(1)] {
                    let (fa, fb) = (Fixed::from_raw(a), Fixed::from_raw(b.max(1)));
                    assert_eq!(
                        q64_product_fits(fa, fb),
                        reference_fits(fa, fb),
                        "a = {a:#x}, b = {b:#x}"
                    );
                }
            }
        }
    }

    #[test]
    fn product_fit_agrees_with_fixed_mul_when_it_fits() {
        let g = Fixed::from_raw(0x0027_7A79_937C_8BBC_0000);
        for m in [1i64, 100, 1 << 20, 1 << 40] {
            let mass = Fixed::from_int(m);
            assert!(q64_product_fits(g, mass));
            assert!((g * mass).to_raw() > 0);
        }
        // About 2^63 / 39.5 is the largest integer mass for the default G.
        assert!(!q64_product_fits(g, Fixed::from_int(1i64 << 60)));
    }

    #[test]
    fn validate_rejects_gravity_mass_overflow() {
        let big = Fixed::from_int(1i64 << 60);
        let mut bodies = alloc::vec![OrbitalBody::new(big, Vec3::ZERO, Vec3::ZERO)];
        for k in 1..5 {
            let p = Vec3::new(Fixed::from_int(10 * k), Fixed::from_int(k), Fixed::ZERO);
            bodies.push(OrbitalBody::new(Fixed::ONE, p, Vec3::ZERO));
        }
        let err = OrbitalConfig::new(
            bodies,
            100,
            10,
            kelvin_core::DEFAULT_DT,
            Fixed::from_raw(1 << 44),
            Fixed::from_int(40),
        )
        .unwrap_err();
        assert!(matches!(err, ConfigError::GravityMassOverflow { body_index: 0 }), "{err:?}");
    }

    // ── Rejection paths (these were concrete Kani harnesses that Kani could not
    //    verify; they carry no symbolic input, so ordinary tests are equivalent) ──

    fn five_bodies() -> alloc::vec::Vec<OrbitalBody> {
        (0..5)
            .map(|k| {
                let p = Vec3::new(Fixed::from_int(10 * k), Fixed::from_int(k), Fixed::ZERO);
                OrbitalBody::new(Fixed::ONE, p, Vec3::ZERO)
            })
            .collect()
    }

    fn build(bodies: alloc::vec::Vec<OrbitalBody>) -> Result<OrbitalConfig, ConfigError> {
        OrbitalConfig::new(
            bodies,
            1000,
            100,
            Fixed::from_raw(1 << 54),
            Fixed::from_raw(1 << 44),
            Fixed::from_raw(0x277A79937C8BBC0000),
        )
    }

    #[test]
    fn five_distinct_positive_mass_bodies_are_accepted() {
        build(five_bodies()).expect("baseline configuration must validate");
    }

    #[test]
    fn validate_rejects_too_few_bodies() {
        let err = build(alloc::vec![]).unwrap_err();
        assert!(matches!(err, ConfigError::TooFewBodies { count: 0, .. }), "{err:?}");
        let mut four = five_bodies();
        four.pop();
        let err = build(four).unwrap_err();
        assert!(matches!(err, ConfigError::TooFewBodies { count: 4, .. }), "{err:?}");
    }

    #[test]
    fn validate_rejects_non_positive_mass() {
        for (idx, mass) in [(0usize, Fixed::ZERO), (3, Fixed::ZERO), (2, Fixed::from_int(-1))] {
            let mut bodies = five_bodies();
            bodies[idx].mass = mass;
            let err = build(bodies).unwrap_err();
            assert!(
                matches!(err, ConfigError::NonPositiveMass { body_index } if body_index == idx),
                "{err:?}"
            );
        }
    }

    #[test]
    fn validate_rejects_identical_positions() {
        let mut bodies = five_bodies();
        bodies[3].position = bodies[1].position;
        let err = build(bodies).unwrap_err();
        assert!(matches!(err, ConfigError::IdenticalPositions { body_i: 1, body_j: 3 }), "{err:?}");
    }

    // ── Mutation-testing additions (2026-12-02): binary format and bounds ──

    fn one_ulp() -> Fixed {
        Fixed::from_raw(1)
    }

    /// Validate a valid base configuration after `f` has modified it.
    fn check(f: impl FnOnce(&mut OrbitalConfig)) -> Result<(), ConfigError> {
        let mut c = build(five_bodies()).unwrap();
        f(&mut c);
        c.validate()
    }

    /// A configuration in which every field has a distinct, recognisable value.
    pub(crate) fn distinctive() -> OrbitalConfig {
        let mut bodies = alloc::vec::Vec::new();
        for k in 0..5i64 {
            let raw = |n: i128| Fixed::from_raw((k as i128 + 1) * 0x1_0000_0001 * n);
            bodies.push(OrbitalBody::new(
                Fixed::from_int(k + 1),
                Vec3::new(Fixed::from_int(10 * k), Fixed::from_int(k) + raw(2), raw(3)),
                Vec3::new(raw(5), raw(7), raw(11)),
            ));
        }
        let mut c = build(bodies).unwrap();
        c.total_steps = 123_456;
        c.reseed_interval = 789;
        c.dt = Fixed::from_raw(3 << 52);
        c.softening = Fixed::from_raw(5 << 44);
        c.g = Fixed::from_int(41);
        c.min_separation = Fixed::from_raw(1 << 60);
        c.ejection_energy_threshold = Fixed::from_int(77);
        c.monitor_interval = (0xABu64 << 56) | 31;
        c.min_bodies = 3;
        c.max_bodies = 0x0001_0211;
        c.min_dt = Fixed::from_raw(1 << 50);
        c.max_dt = Fixed::from_raw(1 << 56);
        c.min_g = Fixed::from_int(2);
        c.max_g = Fixed::from_int(99);
        c.expansion_factor = 6;
        c.max_bytes_per_key = 1_234_567;
        c.validate().expect("distinctive configuration must validate");
        c
    }

    /// Q7 (cargo-mutants, 2026-12-03): three byte-index mutants in the
    /// `min_bodies` / `max_bodies` reads survived because the bytes they would
    /// wrongly pick up (the high bytes of the previous field) were zero. Here
    /// every byte of `monitor_interval` and the top byte of `max_bodies` is
    /// non-zero. `min_bodies` cannot have non-zero upper bytes: it is bounded
    /// by the number of bodies.
    #[test]
    fn binary_round_trip_with_nonzero_neighbour_bytes() {
        let mut c = distinctive();
        c.monitor_interval = 0x0102_0304_0506_0708;
        c.max_bodies = 0x0A00_0211;
        c.validate().expect("must validate");
        let d = OrbitalConfig::from_binary(&c.to_binary()).unwrap();
        assert_eq!(d.monitor_interval, 0x0102_0304_0506_0708);
        assert_eq!(d.min_bodies, 3);
        assert_eq!(d.max_bodies, 0x0A00_0211);
    }

    #[test]
    fn binary_round_trip_preserves_every_field() {
        let c = distinctive();
        let bytes = c.to_binary();
        let expected_len =
            4 + 5 * 112 + (8 + 8 + 16 + 16 + 16) + (16 + 16 + 8) + (4 + 4 + 16 * 4) + (8 + 8);
        assert_eq!(bytes.len(), expected_len);
        assert_eq!(&bytes[..4], &5u32.to_le_bytes());
        let d = OrbitalConfig::from_binary(&bytes).unwrap();
        assert_eq!(d.bodies.len(), 5);
        for (a, b) in c.bodies.iter().zip(d.bodies.iter()) {
            assert_eq!(a.mass.to_raw(), b.mass.to_raw());
            assert_eq!(a.position.x.to_raw(), b.position.x.to_raw());
            assert_eq!(a.position.y.to_raw(), b.position.y.to_raw());
            assert_eq!(a.position.z.to_raw(), b.position.z.to_raw());
            assert_eq!(a.velocity.x.to_raw(), b.velocity.x.to_raw());
            assert_eq!(a.velocity.y.to_raw(), b.velocity.y.to_raw());
            assert_eq!(a.velocity.z.to_raw(), b.velocity.z.to_raw());
        }
        assert_eq!(c.total_steps, d.total_steps);
        assert_eq!(c.reseed_interval, d.reseed_interval);
        assert_eq!(c.dt.to_raw(), d.dt.to_raw());
        assert_eq!(c.softening.to_raw(), d.softening.to_raw());
        assert_eq!(c.g.to_raw(), d.g.to_raw());
        assert_eq!(c.min_separation.to_raw(), d.min_separation.to_raw());
        assert_eq!(c.ejection_energy_threshold.to_raw(), d.ejection_energy_threshold.to_raw());
        assert_eq!(c.monitor_interval, d.monitor_interval);
        assert_eq!(c.min_bodies, d.min_bodies);
        assert_eq!(c.max_bodies, d.max_bodies);
        assert_eq!(c.min_dt.to_raw(), d.min_dt.to_raw());
        assert_eq!(c.max_dt.to_raw(), d.max_dt.to_raw());
        assert_eq!(c.min_g.to_raw(), d.min_g.to_raw());
        assert_eq!(c.max_g.to_raw(), d.max_g.to_raw());
        assert_eq!(c.expansion_factor, d.expansion_factor);
        assert_eq!(c.max_bytes_per_key, d.max_bytes_per_key);
        assert_eq!(bytes, d.to_binary());
    }

    #[test]
    fn binary_rejects_every_truncation_and_trailing_bytes() {
        let bytes = distinctive().to_binary();
        for len in 0..bytes.len() {
            assert!(OrbitalConfig::from_binary(&bytes[..len]).is_err(), "prefix of {len} bytes");
        }
        let mut longer = bytes.clone();
        longer.push(0);
        assert!(matches!(OrbitalConfig::from_binary(&longer), Err(ConfigError::InvalidBinary(_))));
    }

    #[test]
    fn debug_output_names_the_type_and_hides_body_data() {
        let c = distinctive();
        let text = format!("{c:?}");
        assert!(text.starts_with("OrbitalConfig"), "{text}");
        assert!(!text.contains("mass"), "{text}");
    }

    #[test]
    fn binary_with_a_wrong_body_count_is_rejected() {
        let mut bytes = distinctive().to_binary();
        bytes[..4].copy_from_slice(&6u32.to_le_bytes());
        assert!(OrbitalConfig::from_binary(&bytes).is_err());
        bytes[..4].copy_from_slice(&4u32.to_le_bytes());
        assert!(OrbitalConfig::from_binary(&bytes).is_err());
    }

    #[test]
    fn binary_decoding_validates_the_configuration() {
        let mut c = distinctive();
        c.total_steps = 0;
        // to_binary does not validate; from_binary must.
        assert!(matches!(OrbitalConfig::from_binary(&c.to_binary()), Err(ConfigError::ZeroSteps)));
    }

    #[test]
    fn validate_bounds_are_exact() {
        // body bounds
        assert!(matches!(check(|c| c.min_bodies = 1), Err(ConfigError::InvalidMinBodies(1))));
        assert!(check(|c| c.min_bodies = 2).is_ok());
        assert!(check(|c| c.min_bodies = 5).is_ok());
        assert!(matches!(check(|c| c.min_bodies = 6), Err(ConfigError::TooFewBodies { .. })));
        assert!(check(|c| c.max_bodies = 5).is_ok());
        assert!(matches!(
            check(|c| {
                c.min_bodies = 2;
                c.max_bodies = 4;
            }),
            Err(ConfigError::TooManyBodies { .. })
        ));
        assert!(matches!(
            check(|c| {
                c.min_bodies = 5;
                c.max_bodies = 4;
            }),
            Err(ConfigError::InvalidMaxBodies { .. })
        ));
        // dt
        assert!(matches!(check(|c| c.min_dt = Fixed::ZERO), Err(ConfigError::InvalidMinDt(_))));
        assert!(matches!(check(|c| c.min_dt = -Fixed::ONE), Err(ConfigError::InvalidMinDt(_))));
        assert!(matches!(
            check(|c| c.max_dt = c.min_dt - one_ulp()),
            Err(ConfigError::InvalidMaxDt { .. })
        ));
        assert!(check(|c| {
            c.min_dt = c.dt;
            c.max_dt = c.dt;
        })
        .is_ok());
        assert!(check(|c| {
            c.min_g = c.g;
            c.max_g = c.g;
        })
        .is_ok());
        assert!(check(|c| c.min_dt = c.dt).is_ok());
        assert!(check(|c| c.max_dt = c.dt).is_ok());
        assert!(matches!(
            check(|c| c.min_dt = c.dt + one_ulp()),
            Err(ConfigError::InvalidDt { .. })
        ));
        assert!(matches!(
            check(|c| c.max_dt = c.dt - one_ulp()),
            Err(ConfigError::InvalidDt { .. })
        ));
        // G
        assert!(matches!(check(|c| c.min_g = Fixed::ZERO), Err(ConfigError::InvalidMinG(_))));
        assert!(matches!(
            check(|c| c.max_g = c.min_g - one_ulp()),
            Err(ConfigError::InvalidMaxG { .. })
        ));
        assert!(check(|c| c.min_g = c.g).is_ok());
        assert!(check(|c| c.max_g = c.g).is_ok());
        assert!(matches!(check(|c| c.min_g = c.g + one_ulp()), Err(ConfigError::InvalidG { .. })));
        assert!(matches!(check(|c| c.max_g = c.g - one_ulp()), Err(ConfigError::InvalidG { .. })));
        // simulation parameters
        assert!(matches!(check(|c| c.softening = Fixed::ZERO), Err(ConfigError::InvalidSoftening)));
        assert!(matches!(check(|c| c.softening = -one_ulp()), Err(ConfigError::InvalidSoftening)));
        assert!(check(|c| c.softening = one_ulp()).is_ok());
        assert!(matches!(check(|c| c.total_steps = 0), Err(ConfigError::ZeroSteps)));
        assert!(matches!(
            check(|c| c.reseed_interval = 0),
            Err(ConfigError::InvalidReseedInterval)
        ));
        assert!(check(|c| c.reseed_interval = c.total_steps).is_ok());
        assert!(matches!(
            check(|c| c.reseed_interval = c.total_steps + 1),
            Err(ConfigError::InvalidReseedInterval)
        ));
        // stability thresholds
        assert!(matches!(
            check(|c| c.min_separation = Fixed::ZERO),
            Err(ConfigError::InvalidMinSeparation(_))
        ));
        assert!(matches!(
            check(|c| c.ejection_energy_threshold = Fixed::ZERO),
            Err(ConfigError::InvalidEjectionThreshold(_))
        ));
        assert!(matches!(
            check(|c| c.monitor_interval = 0),
            Err(ConfigError::InvalidMonitorInterval)
        ));
        // key schedule limits
        assert!(matches!(
            check(|c| c.expansion_factor = 0),
            Err(ConfigError::InvalidExpansionFactor(0))
        ));
        assert!(check(|c| c.expansion_factor = 1).is_ok());
        assert!(check(|c| c.expansion_factor = 10_000).is_ok());
        assert!(matches!(
            check(|c| c.expansion_factor = 10_001),
            Err(ConfigError::InvalidExpansionFactor(10_001))
        ));
        let max_bytes = ((1u64 << 32) - 1) * 64;
        assert!(matches!(
            check(|c| c.max_bytes_per_key = 0),
            Err(ConfigError::InvalidMaxBytesPerKey(0))
        ));
        assert!(check(|c| c.max_bytes_per_key = 1).is_ok());
        assert!(check(|c| c.max_bytes_per_key = max_bytes).is_ok());
        assert!(matches!(
            check(|c| c.max_bytes_per_key = max_bytes + 1),
            Err(ConfigError::InvalidMaxBytesPerKey(_))
        ));
    }

    #[test]
    fn collapse_and_ejection_bodyguards() {
        // Bodies 0 and 1 exactly 5 apart (3-4-5): the boundary is inclusive.
        // Neither body is at the origin, so a sign error in the difference shows.
        let place = |c: &mut OrbitalConfig| {
            c.bodies[0].position = Vec3::new(Fixed::from_int(1), Fixed::from_int(1), Fixed::ZERO);
            c.bodies[1].position = Vec3::new(Fixed::from_int(4), Fixed::from_int(5), Fixed::ZERO);
        };
        assert!(check(|c| {
            place(c);
            c.min_separation = Fixed::from_int(5);
        })
        .is_ok());
        assert!(matches!(
            check(|c| {
                place(c);
                c.min_separation = Fixed::from_int(5) + one_ulp();
            }),
            Err(ConfigError::InitialCollapse { body_i: 0, body_j: 1, .. })
        ));
        // A very fast body is already on an escape trajectory.
        assert!(matches!(
            check(|c| c.bodies[2].velocity =
                Vec3::new(Fixed::from_int(1_000_000), Fixed::ZERO, Fixed::ZERO)),
            Err(ConfigError::InitialEjection { body_index: 2 })
        ));
    }
}

// ── Kani (Q8, TODO 9): q64_product_fits against the four-limb reference ──
//
// `OrbitalConfig::validate` uses q64_product_fits to accept G*m only when
// `Fixed::mul` is exact. These harnesses check it against the independent
// four-limb reference `reference_fits`. The full-width harness ranges over ALL
// i128 pairs; the narrow ones bound one operand (below) so that CBMC finishes.
#[cfg(kani)]
mod kani_proofs {
    use super::{q64_product_fits, reference_fits};
    use kelvin_core::Fixed;

    /// All a, b in i128 (no bound).
    #[kani::proof]
    fn verify_q64_product_fits_matches_reference() {
        let a = Fixed::from_raw(kani::any());
        let b = Fixed::from_raw(kani::any());
        assert_eq!(q64_product_fits(a, b), reference_fits(a, b));
    }

    /// a = default G (the value validate actually uses), b any i128.
    #[kani::proof]
    fn verify_q64_product_fits_default_g() {
        let a = Fixed::from_raw(0x0027_7A79_937C_8BBC_0000);
        let b = Fixed::from_raw(kani::any());
        assert_eq!(q64_product_fits(a, b), reference_fits(a, b));
    }

    /// a any i128, b any i64 raw (|b| <= 2^63, so b's high limb is zero and
    /// the a_hi*b_hi term vanishes). A narrow case, not the masses validate sees.
    #[kani::proof]
    fn verify_q64_product_fits_b_below_2_64() {
        let a = Fixed::from_raw(kani::any());
        let b_raw: i64 = kani::any();
        let b = Fixed::from_raw(i128::from(b_raw));
        assert_eq!(q64_product_fits(a, b), reference_fits(a, b));
    }
}
