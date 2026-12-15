//! Key generation — orbital configuration generation.
//!
//! Generates random orbital configurations at the requested security level.
//! Supports standard, paranoid, and maximum levels with optional fast mode
//! (110,000 steps) for benchmarking and testing.

use anyhow::Result;
use kelvin::{
    Fixed, OrbitalBody, OrbitalConfig, Vec3, FAST_RESEED_INTERVAL, FAST_STEPS, MAXIMUM_BODIES,
    MAXIMUM_STEPS, ORBITAL_VELOCITY_CONSTANT, PARANOID_BODIES, PARANOID_STEPS, PLANET_MASS_MAX_RAW,
    PLANET_MASS_MIN_RAW, PLANET_RADIUS_MULTIPLIER, STANDARD_BODIES, STANDARD_STEPS,
    SUN_MASS_CENTER, SUN_MASS_MAX_RAW, SUN_MASS_MIN_RAW, SUN_MASS_RANGE, SUN_POS_MAX_RAW,
    SUN_POS_MIN_RAW, SUN_VEL_MAX_RAW, SUN_VEL_MIN_RAW,
};
use rand::Rng;

/// Generate an orbital configuration at the given security level.
///
/// When `fast` is true, uses 110,000 simulation steps instead of the full
/// step count (standard=1M, paranoid=10M, maximum=100M). This produces a
/// valid config that passes the Lyapunov chaos check (~100k min_chaos_steps)
/// while keeping simulation time under ~4s.
#[allow(clippy::disallowed_methods)]
pub fn generate_config(level: &str, fast: bool) -> Result<OrbitalConfig> {
    generate_config_with(&mut rand::thread_rng(), level, fast)
}

/// `generate_config` with the RNG passed in (Q24: lets the tests drive keygen
/// from a known 256-bit seed; `thread_rng()` is ChaCha12 keyed by a 256-bit
/// OS seed, the same generator as `StdRng` in rand 0.8). Behaviour is
/// unchanged: the body of the former function, draw for draw.
#[allow(clippy::disallowed_methods)]
pub fn generate_config_with<R: Rng>(rng: &mut R, level: &str, fast: bool) -> Result<OrbitalConfig> {
    let (n_bodies, steps) = match level {
        "standard" => (STANDARD_BODIES, STANDARD_STEPS),
        "paranoid" => (PARANOID_BODIES, PARANOID_STEPS),
        "maximum" => {
            eprintln!(
                "Warning: 'maximum' level uses {} bodies and {} simulation steps.",
                MAXIMUM_BODIES, MAXIMUM_STEPS
            );
            eprintln!("This will take significantly longer than 'standard' or 'paranoid'.");
            (MAXIMUM_BODIES, MAXIMUM_STEPS)
        },
        _ => {
            anyhow::bail!("Unknown security level: {}. Use standard, paranoid, or maximum.", level)
        },
    };

    // When fast mode is enabled, override the step count to 110,000
    // (just above the Lyapunov horizon) and scale reseed_interval
    // proportionally. The body state (positions/velocities/masses) is
    // unchanged — it's still generated with the full body count for the
    // requested security level.
    let (use_steps, use_reseed) =
        if fast { (FAST_STEPS, FAST_RESEED_INTERVAL) } else { (steps, steps / 10) };

    let mut bodies = Vec::with_capacity(n_bodies);

    let sun_mass = loop {
        let raw: i128 = SUN_MASS_CENTER + rng.gen_range(-SUN_MASS_RANGE..SUN_MASS_RANGE + 1);
        let m = Fixed::from_raw(raw);
        if m >= Fixed::from_raw(SUN_MASS_MIN_RAW) && m <= Fixed::from_raw(SUN_MASS_MAX_RAW) {
            break m;
        }
    };
    bodies.push(OrbitalBody::new(
        sun_mass,
        Vec3::new(
            Fixed::from_raw(rng.gen_range(SUN_POS_MIN_RAW..SUN_POS_MAX_RAW)),
            Fixed::from_raw(rng.gen_range(SUN_POS_MIN_RAW..SUN_POS_MAX_RAW)),
            Fixed::from_raw(rng.gen_range(SUN_POS_MIN_RAW..SUN_POS_MAX_RAW)),
        ),
        Vec3::new(
            Fixed::from_raw(rng.gen_range(SUN_VEL_MIN_RAW..SUN_VEL_MAX_RAW)),
            Fixed::from_raw(rng.gen_range(SUN_VEL_MIN_RAW..SUN_VEL_MAX_RAW)),
            Fixed::from_raw(rng.gen_range(SUN_VEL_MIN_RAW..SUN_VEL_MAX_RAW)),
        ),
    ));

    for i in 1..n_bodies {
        let radius = (i as i64 + 1) * PLANET_RADIUS_MULTIPLIER;
        let mass = Fixed::from_raw(rng.gen_range(PLANET_MASS_MIN_RAW..PLANET_MASS_MAX_RAW));

        let theta = rng.gen_range(0.0..std::f64::consts::PI * 2.0);
        let phi = (rng.gen_range(-1.0..1.0f64)).acos();

        let x = (radius as f64) * phi.sin() * theta.cos();
        let y = (radius as f64) * phi.sin() * theta.sin();
        let z = (radius as f64) * phi.cos();

        let v_theta = rng.gen_range(0.0..std::f64::consts::PI * 2.0);
        let v_phi = (rng.gen_range(-1.0..1.0f64)).acos();
        let v_mag = 1.0 / (radius as f64).sqrt() * ORBITAL_VELOCITY_CONSTANT;

        let vx = v_mag * v_phi.sin() * v_theta.cos();
        let vy = v_mag * v_phi.sin() * v_theta.sin();
        let vz = v_mag * v_phi.cos();

        bodies.push(OrbitalBody::new(
            mass,
            Vec3::new(
                Fixed::from_raw((x * (1u128 << 64) as f64) as i128),
                Fixed::from_raw((y * (1u128 << 64) as f64) as i128),
                Fixed::from_raw((z * (1u128 << 64) as f64) as i128),
            ),
            Vec3::new(
                Fixed::from_raw((vx * (1u128 << 64) as f64) as i128),
                Fixed::from_raw((vy * (1u128 << 64) as f64) as i128),
                Fixed::from_raw((vz * (1u128 << 64) as f64) as i128),
            ),
        ));
    }

    OrbitalConfig::new(
        bodies,
        use_steps,
        use_reseed,
        kelvin::DEFAULT_DT,
        kelvin::SOFTENING_FACTOR,
        kelvin::DEFAULT_G,
    )
    .map_err(|e| anyhow::anyhow!(e))
}

#[cfg(test)]
mod tests {
    //! Q24: how much of the 256-bit seed survives into the configuration.
    use super::*;
    use rand::rngs::StdRng;
    use rand::RngCore;
    use rand::SeedableRng;
    use std::collections::{hash_map::DefaultHasher, HashSet};
    use std::hash::{Hash, Hasher};

    fn seeded(i: u64) -> StdRng {
        let mut seed = [0u8; 32];
        seed[..8].copy_from_slice(&i.to_le_bytes());
        seed[8..16].copy_from_slice(&(i.wrapping_mul(0x9E3779B97F4A7C15)).to_le_bytes());
        StdRng::from_seed(seed)
    }

    fn bodies_bytes(c: &OrbitalConfig) -> Vec<u8> {
        let mut v = Vec::new();
        for b in &c.bodies {
            for f in [
                b.mass,
                b.position.x,
                b.position.y,
                b.position.z,
                b.velocity.x,
                b.velocity.y,
                b.velocity.z,
            ] {
                v.extend_from_slice(&f.to_raw().to_le_bytes());
            }
        }
        v
    }

    fn h128(bytes: &[u8]) -> u128 {
        let mut a = DefaultHasher::new();
        0u8.hash(&mut a);
        bytes.hash(&mut a);
        let mut b = DefaultHasher::new();
        1u8.hash(&mut b);
        bytes.hash(&mut b);
        ((a.finish() as u128) << 64) | b.finish() as u128
    }

    /// Number of seeds: 10^6 with KELVIN_Q24_SEEDS=1000000 (release), 2,000 by default.
    fn n_seeds() -> u64 {
        std::env::var("KELVIN_Q24_SEEDS").ok().and_then(|v| v.parse().ok()).unwrap_or(2_000)
    }

    #[test]
    fn distinct_seeds_give_distinct_extraction_inputs() {
        let n = n_seeds();
        let mut seen = HashSet::new();
        let (mut rejected, mut collisions) = (0u64, 0u64);
        for i in 0..n {
            match generate_config_with(&mut seeded(i), "standard", true) {
                Ok(c) => {
                    if !seen.insert(h128(&bodies_bytes(&c))) {
                        collisions += 1;
                    }
                },
                Err(_) => rejected += 1,
            }
        }
        eprintln!(
            "Q24 seeds={n} accepted={} rejected_by_validation={rejected} collisions={collisions}",
            seen.len()
        );
        assert_eq!(rejected, 0);
        assert_eq!(collisions, 0);
    }

    #[test]
    fn same_seed_same_config() {
        let a = generate_config_with(&mut seeded(7), "standard", true).unwrap();
        let b = generate_config_with(&mut seeded(7), "standard", true).unwrap();
        assert_eq!(bodies_bytes(&a), bodies_bytes(&b));
    }

    /// Records every call the generator makes, then replays them (optionally
    /// with one bit of one result flipped): exact test of what each drawn
    /// word contributes to the configuration, with the real keygen code.
    struct Tape {
        log: Vec<(u8, u64)>,
        pos: usize,
        flip: Option<(usize, u64)>,
        src: Option<StdRng>,
    }
    impl Tape {
        fn take(&mut self, kind: u8) -> u64 {
            let v = if let Some(r) = self.src.as_mut() {
                let v = if kind == 0 { r.next_u32() as u64 } else { r.next_u64() };
                self.log.push((kind, v));
                v
            } else {
                // A flipped bit can make a rejection loop draw more words than
                // the tape holds; feed zeros then (the config differs anyway).
                let (k, v) = self.log.get(self.pos).copied().unwrap_or((kind, 0));
                assert_eq!(k, kind);
                match self.flip {
                    Some((at, mask)) if at == self.pos => v ^ mask,
                    _ => v,
                }
            };
            self.pos += 1;
            v
        }
    }
    impl rand::RngCore for Tape {
        fn next_u32(&mut self) -> u32 {
            self.take(0) as u32
        }
        fn next_u64(&mut self) -> u64 {
            self.take(1)
        }
        fn fill_bytes(&mut self, _: &mut [u8]) {
            unimplemented!("keygen does not use fill_bytes")
        }
        fn try_fill_bytes(&mut self, _: &mut [u8]) -> Result<(), rand::Error> {
            unimplemented!()
        }
    }

    /// For every word keygen draws (about 56 for 8 bodies) flip one bit at
    /// positions 0, 12 (lowest bit of the 52-bit float grid) and 63, replay,
    /// and count how often the extraction input does NOT change. Words whose
    /// flip is absorbed are reported by index; a flip of the low bit of a
    /// float word is the finest change the draw can make.
    #[test]
    fn every_drawn_word_reaches_the_configuration() {
        let n = (n_seeds() / 200).max(20);
        let mut calls = 0usize;
        let mut absorbed = std::collections::BTreeMap::<(usize, u32), u64>::new();
        let mut rejected = 0u64;
        for i in 0..n {
            let mut t = Tape { log: vec![], pos: 0, flip: None, src: Some(seeded(2_000_000 + i)) };
            let base = generate_config_with(&mut t, "standard", true).unwrap();
            let base_bytes = bodies_bytes(&base);
            let log = std::mem::take(&mut t.log);
            calls = log.len();
            if i == 0 {
                eprintln!(
                    "Q24 call kinds (0=u32,1=u64): {}",
                    log.iter().map(|l| l.0.to_string()).collect::<String>()
                );
            }
            for k in 0..log.len() {
                for bit in [0u32, 12, 63] {
                    let mut r =
                        Tape { log: log.clone(), pos: 0, flip: Some((k, 1u64 << bit)), src: None };
                    match generate_config_with(&mut r, "standard", true) {
                        Ok(c) if bodies_bytes(&c) == base_bytes => {
                            *absorbed.entry((k, bit)).or_default() += 1
                        },
                        Ok(_) => {},
                        Err(_) => rejected += 1,
                    }
                }
            }
        }
        eprintln!("Q24 draws per config={calls}, seeds={n}, replays rejected={rejected}");
        eprintln!(
            "Q24 (draw index, flipped bit) -> times the flip left the configuration unchanged:"
        );
        for ((k, b), c) in &absorbed {
            eprintln!("  draw {k:3} bit {b:2}: {c}/{n}");
        }
    }
}
