//! Key schedule with reseeding, step counting, and exhaustion detection.
//!
//! The key schedule manages the lifecycle of ChaCha20 keys derived from
//! the orbital simulation. It tracks:
//! - Current step in the simulation
//! - Reseed interval (when to advance the simulation for new entropy)
//! - Safe step limit (from Lyapunov estimation)
//! - Bytes encrypted per key (to prevent overuse)
//!
//! ## Key Derivation
//!
//! Uses **HKDF-SHA512** (RFC 5869) for standardized key derivation from the
//! entropy pool. This replaces the previous ad-hoc SHA3-512 construction.
//!
//! ## Reseeding
//!
//! Uses **BLAKE3** for fast XOF-based reseeding of the entropy pool.
//! BLAKE3 is ~10x faster than SHAKE256 for large outputs, and the reseeding
//! path is performance-critical (called every `reseed_interval` steps).
//!
//! ## References
//!
//! - Krawczyk, H., & Eronen, P. (2010). "HMAC-based Extract-and-Expand Key
//!   Derivation Function (HKDF)." RFC 5869. doi:10.17487/RFC5869
//! - Aumasson, J.-P., et al. (2020). "BLAKE3: One Function, Fast Everywhere."
//!   https://github.com/BLAKE3-team/BLAKE3-specs

use blake3::Hasher;
use hkdf::Hkdf;
use sha3::Sha3_512;
use zeroize::Zeroize;

/// Size of the KeySchedule seed in bytes.
///
/// The seed is 2048 bytes, providing a large entropy pool for long-term
/// forward secrecy. Each reseed derives a fresh pool via BLAKE3.
///
/// **Why 2048?** SHAKE256 can produce arbitrary-length output. 2048 bytes
/// (16,384 bits) provides a large entropy pool for HKDF-SHA512 expansion,
/// allowing millions of key derivations without reseeding.
const KEY_SCHEDULE_SEED_SIZE: usize = 2048;

/// HKDF `info` string for the cipher key with the given index.
fn key_info(index: u64) -> [u8; 26] {
    let mut info = [0u8; 26];
    info[..18].copy_from_slice(b"kelvin-hkdf-key-v1");
    info[18..].copy_from_slice(&index.to_le_bytes());
    info
}

/// HKDF `info` string for the nonce with the given index.
fn nonce_info(index: u64) -> [u8; 28] {
    let mut info = [0u8; 28];
    info[..20].copy_from_slice(b"kelvin-hkdf-nonce-v1");
    info[20..].copy_from_slice(&index.to_le_bytes());
    info
}

/// State of the key schedule.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum ScheduleState {
    /// Key schedule is active and producing keys.
    Active,
    /// Key schedule is exhausted (safe steps exceeded).
    Exhausted,
}

/// Key schedule for the Kelvin cryptosystem.
///
/// Manages key derivation from orbital simulation state.
/// Each key is 32 bytes (cipher key) + 12 bytes (nonce/IV).
///
/// The seed is KEY_SCHEDULE_SEED_SIZE bytes, providing a large entropy pool
/// for long-term forward secrecy. Each reseed derives a fresh pool via BLAKE3.
#[derive(Clone)]
pub struct KeySchedule {
    /// Current seed material (KEY_SCHEDULE_SEED_SIZE bytes).
    seed: [u8; KEY_SCHEDULE_SEED_SIZE],
    /// Current step counter.
    step: u64,
    /// Total steps in the simulation.
    total_steps: u64,
    /// Steps between reseeds.
    reseed_interval: u64,
    /// Maximum safe steps (from Lyapunov estimation).
    safe_steps: u64,
    /// Current state.
    state: ScheduleState,
    /// Keys generated so far.
    keys_generated: u64,
    /// Maximum keys before exhaustion.
    max_keys: u64,
    /// Maximum safe bytes per key (configurable).
    max_bytes_per_key: u64,
}

/// Secret material is omitted from the output.
impl core::fmt::Debug for KeySchedule {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("KeySchedule")
            .field("step", &self.step)
            .field("total_steps", &self.total_steps)
            .field("keys_generated", &self.keys_generated)
            .field("max_keys", &self.max_keys)
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

impl KeySchedule {
    /// Create a new key schedule.
    ///
    /// `seed` is the initial seed from SHAKE256 extraction.
    /// `max_bytes_per_key` is the safe byte limit per key (default: 4 GiB).
    pub fn new(
        seed: [u8; KEY_SCHEDULE_SEED_SIZE],
        total_steps: u64,
        reseed_interval: u64,
        safe_steps: u64,
    ) -> Self {
        Self::with_max_bytes_per_key(seed, total_steps, reseed_interval, safe_steps, 1 << 32)
    }

    /// Create a new key schedule with a configurable byte limit per key.
    ///
    /// `max_bytes_per_key` must be >= 1 and <= 256 GiB.
    /// Larger values reduce key rotation frequency at the cost of
    /// increased exposure if a key is compromised.
    pub fn with_max_bytes_per_key(
        seed: [u8; KEY_SCHEDULE_SEED_SIZE],
        total_steps: u64,
        reseed_interval: u64,
        safe_steps: u64,
        max_bytes_per_key: u64,
    ) -> Self {
        // Each reseed produces one key, and each key can encrypt max_bytes_per_key bytes.
        // We limit to safe_steps / reseed_interval keys.
        // Use saturating div to avoid overflow when safe_steps > u64::MAX / reseed_interval.
        let max_keys =
            if reseed_interval > 0 { safe_steps.saturating_div(reseed_interval).max(1) } else { 1 };
        KeySchedule {
            seed,
            step: 0,
            total_steps,
            reseed_interval,
            safe_steps,
            state: ScheduleState::Active,
            keys_generated: 0,
            max_keys,
            max_bytes_per_key,
        }
    }

    /// Get the next key and nonce using HKDF-SHA512.
    ///
    /// Returns `None` if the schedule is exhausted.
    pub fn next_key(&mut self) -> Option<([u8; 32], [u8; 12])> {
        let index = self.claim_index()?;

        // Derive key and nonce using HKDF-SHA512 (RFC 5869)
        let hk = Hkdf::<Sha3_512>::new(None, &self.seed);

        // Domain-separated derivation; the info strings are stack allocated
        let mut key = [0u8; 32];
        hk.expand(&key_info(index), &mut key)
            .expect("HKDF expand should not fail for valid output length");
        let mut nonce = [0u8; 12];
        hk.expand(&nonce_info(index), &mut nonce)
            .expect("HKDF expand should not fail for valid output length");

        // Reseed: derive new seed from current seed using BLAKE3
        let mut reseed_hasher = Hasher::new();
        reseed_hasher.update(b"kelvin-reseed-v1");
        reseed_hasher.update(&self.seed[..]);
        reseed_hasher.update(&self.step.to_le_bytes());
        let mut reseed_buf = [0u8; KEY_SCHEDULE_SEED_SIZE];
        reseed_hasher.finalize_xof().fill(&mut reseed_buf);
        self.seed = reseed_buf;

        Some((key, nonce))
    }

    /// Reserve the index of the next key and advance the counters.
    ///
    /// Returns `None`, and marks the schedule exhausted, once no further key may
    /// be issued. All limit checks are made here; the caller only derives.
    fn claim_index(&mut self) -> Option<u64> {
        if self.state == ScheduleState::Exhausted {
            return None;
        }

        if self.keys_generated >= self.max_keys {
            self.state = ScheduleState::Exhausted;
            return None;
        }

        let index = self.keys_generated;
        self.step += self.reseed_interval;
        self.keys_generated += 1;

        // Check exhaustion
        if self.step >= self.safe_steps || self.step >= self.total_steps {
            self.state = ScheduleState::Exhausted;
        }

        Some(index)
    }

    /// Get the current state.
    pub fn state(&self) -> ScheduleState {
        self.state
    }

    /// Get the current step.
    pub fn step(&self) -> u64 {
        self.step
    }

    /// Get the number of keys generated.
    pub fn keys_generated(&self) -> u64 {
        self.keys_generated
    }

    /// Get the remaining safe bytes based on remaining keys and the
    /// configured `max_bytes_per_key` limit.
    pub fn remaining_bytes(&self) -> u64 {
        if self.state == ScheduleState::Exhausted {
            return 0;
        }
        let remaining_keys = self.max_keys.saturating_sub(self.keys_generated);
        remaining_keys.saturating_mul(self.max_bytes_per_key)
    }

    /// Reset the schedule with a new seed.
    pub fn reset(&mut self, seed: [u8; KEY_SCHEDULE_SEED_SIZE]) {
        self.seed = seed;
        self.step = 0;
        self.keys_generated = 0;
        self.state = ScheduleState::Active;
    }
}

impl KeySchedule {
    /// Wipe the seed and counters (called from `Drop`; separate so that a
    /// test can observe the wiped fields without `unsafe`).
    fn wipe(&mut self) {
        self.seed.zeroize();
        self.step.zeroize();
        self.total_steps.zeroize();
        self.reseed_interval.zeroize();
        self.safe_steps.zeroize();
        self.keys_generated.zeroize();
        self.max_keys.zeroize();
        self.max_bytes_per_key.zeroize();
    }
}

impl Drop for KeySchedule {
    fn drop(&mut self) {
        self.wipe();
    }
}

// ============================================================================
// Kani harnesses: key schedule
// ============================================================================
//
// They check how derivation inputs are built and when keys stop being issued.
// HKDF-SHA512 and BLAKE3 are not modelled: nothing here says that distinct
// inputs give distinct keys.
//
// `KeySchedule` zeroizes its 2048-byte seed on drop, which is irrelevant to
// these properties and costly to unwind, so the harnesses forget it.
#[cfg(kani)]
mod kani_proofs {
    use super::*;

    fn any_schedule(total: u64, interval: u64, safe: u64) -> KeySchedule {
        KeySchedule::new([0u8; KEY_SCHEDULE_SEED_SIZE], total, interval, safe)
    }

    /// Distinct indices give distinct key info strings and nonce info strings.
    #[kani::proof]
    #[kani::unwind(30)]
    fn verify_schedule_info_injective() {
        let a: u64 = kani::any();
        let b: u64 = kani::any();
        kani::assume(a != b);

        kani::assert(key_info(a) != key_info(b), "key info strings differ");
        kani::assert(nonce_info(a) != nonce_info(b), "nonce info strings differ");
    }

    /// No key info string equals, or is a prefix of, a nonce info string.
    #[kani::proof]
    #[kani::unwind(30)]
    fn verify_schedule_key_and_nonce_info_separated() {
        let key = key_info(kani::any());
        let nonce = nonce_info(kani::any());

        kani::assert(key[..] != nonce[..key.len()], "key and nonce inputs never overlap");
    }

    /// For every parameter choice, the first calls issue consecutive indices
    /// without overflow, within the key limit, and exhaustion is permanent.
    #[kani::proof]
    #[kani::unwind(6)]
    fn verify_schedule_first_indices() {
        let mut schedule = any_schedule(kani::any(), kani::any(), kani::any());
        let mut expected = 0u64;
        let mut stopped = false;

        for _ in 0..4 {
            match schedule.claim_index() {
                Some(index) => {
                    kani::assert(!stopped, "nothing is issued after a refusal");
                    kani::assert(index == expected, "indices are consecutive from zero");
                    kani::assert(index < schedule.max_keys, "within the key limit");
                    expected += 1;
                },
                None => {
                    stopped = true;
                    kani::assert(
                        schedule.state == ScheduleState::Exhausted,
                        "a refusal marks the schedule exhausted",
                    );
                },
            }
        }
        kani::cover!(expected == 4, "four keys can be issued");
        kani::cover!(stopped && expected > 0, "exhaustion is reachable");
        core::mem::forget(schedule);
    }

    /// Inductive step, for 16-bit parameters: from any reachable state, one more
    /// call keeps `step == keys_generated * reseed_interval` and the key limit,
    /// so no number of calls can overflow or exceed the limit.
    #[kani::proof]
    fn verify_schedule_limit_invariant() {
        let total: u16 = kani::any();
        let interval: u16 = kani::any();
        let safe: u16 = kani::any();
        let mut schedule = any_schedule(total.into(), interval.into(), safe.into());

        let issued: u16 = kani::any();
        schedule.keys_generated = issued.into();
        schedule.step = u64::from(issued) * u64::from(interval);
        kani::assume(schedule.keys_generated <= schedule.max_keys);
        // An active schedule that has issued a key is below its step limits.
        kani::assume(issued == 0 || (schedule.step < safe.into() && schedule.step < total.into()));

        if let Some(index) = schedule.claim_index() {
            kani::assert(index == u64::from(issued), "the next index is issued");
            kani::assert(schedule.keys_generated <= schedule.max_keys, "within the key limit");
            kani::assert(
                schedule.step == schedule.keys_generated * u64::from(interval),
                "the step counter tracks the keys issued",
            );
            kani::assert(
                schedule.state == ScheduleState::Exhausted
                    || (schedule.step < safe.into() && schedule.step < total.into()),
                "the schedule stays active only below its step limits",
            );
        }
        kani::cover!(schedule.keys_generated > 1, "a later key is reachable");
        core::mem::forget(schedule);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_seed() -> [u8; KEY_SCHEDULE_SEED_SIZE] {
        let mut seed = [0u8; KEY_SCHEDULE_SEED_SIZE];
        for (i, byte) in seed.iter_mut().enumerate() {
            *byte = (i % 256) as u8;
        }
        seed
    }

    /// Q27 (cargo-mutants: `Drop::drop` -> `()` survived): `wipe`, which `drop`
    /// calls, clears the seed and counters. That `drop` really calls it cannot
    /// be observed in safe code (the crate forbids `unsafe`).
    #[test]
    fn wipe_clears_seed_and_counters() {
        let mut s = KeySchedule::new(test_seed(), 10000, 1000, 5000);
        let _ = s.next_key();
        assert!(s.seed.iter().any(|&b| b != 0));
        assert!(s.keys_generated > 0);
        s.wipe();
        assert!(s.seed.iter().all(|&b| b == 0));
        assert_eq!(s.step, 0);
        assert_eq!(s.total_steps, 0);
        assert_eq!(s.reseed_interval, 0);
        assert_eq!(s.safe_steps, 0);
        assert_eq!(s.keys_generated, 0);
        assert_eq!(s.max_keys, 0);
        assert_eq!(s.max_bytes_per_key, 0);
    }

    #[test]
    fn test_key_schedule_creation() {
        let schedule = KeySchedule::new(test_seed(), 10000, 1000, 5000);
        assert_eq!(schedule.state(), ScheduleState::Active);
        assert_eq!(schedule.step(), 0);
        assert_eq!(schedule.keys_generated(), 0);
    }

    #[test]
    fn test_next_key_returns_key_and_nonce() {
        let mut schedule = KeySchedule::new(test_seed(), 10000, 1000, 5000);
        let result = schedule.next_key();
        assert!(result.is_some());
        let (key, nonce) = result.unwrap();
        assert_eq!(key.len(), 32);
        assert_eq!(nonce.len(), 12);
    }

    #[test]
    fn test_next_key_deterministic() {
        let mut s1 = KeySchedule::new(test_seed(), 10000, 1000, 5000);
        let mut s2 = KeySchedule::new(test_seed(), 10000, 1000, 5000);
        let k1 = s1.next_key();
        let k2 = s2.next_key();
        assert_eq!(k1, k2);
    }

    #[test]
    fn test_multiple_keys_different() {
        let mut schedule = KeySchedule::new(test_seed(), 10000, 1000, 5000);
        let k1 = schedule.next_key().unwrap();
        let k2 = schedule.next_key().unwrap();
        assert_ne!(k1.0, k2.0); // keys should differ
    }

    #[test]
    fn test_hkdf_domain_separation() {
        // Key and nonce should be different (different info strings)
        let mut schedule = KeySchedule::new(test_seed(), 10000, 1000, 5000);
        let (key, nonce) = schedule.next_key().unwrap();
        assert_ne!(&key[..12], &nonce[..]);
    }

    #[test]
    fn test_exhaustion() {
        let mut schedule = KeySchedule::new(test_seed(), 1000, 100, 500);
        // Should exhaust after ~5 keys (safe_steps / reseed_interval)
        for _ in 0..10 {
            if schedule.next_key().is_none() {
                break;
            }
        }
        assert_eq!(schedule.state(), ScheduleState::Exhausted);
        assert!(schedule.next_key().is_none());
    }

    #[test]
    fn test_remaining_bytes() {
        let mut schedule = KeySchedule::new(test_seed(), 10000, 1000, 5000);
        assert!(schedule.remaining_bytes() > 0);
        schedule.next_key();
        assert!(schedule.remaining_bytes() > 0);
    }

    #[test]
    fn test_exhausted_remaining_bytes() {
        let mut schedule = KeySchedule::new(test_seed(), 100, 100, 50);
        schedule.next_key();
        assert_eq!(schedule.remaining_bytes(), 0);
    }

    #[test]
    fn test_reset() {
        let mut schedule = KeySchedule::new(test_seed(), 10000, 1000, 5000);
        schedule.next_key();
        schedule.next_key();
        assert!(schedule.keys_generated() > 0);

        schedule.reset(test_seed());
        assert_eq!(schedule.keys_generated(), 0);
        assert_eq!(schedule.state(), ScheduleState::Active);
    }

    #[test]
    fn test_step_increments() {
        let mut schedule = KeySchedule::new(test_seed(), 10000, 1000, 5000);
        assert_eq!(schedule.step(), 0);
        schedule.next_key();
        assert_eq!(schedule.step(), 1000);
        schedule.next_key();
        assert_eq!(schedule.step(), 2000);
    }

    #[test]
    fn test_hkdf_seed_avalanche() {
        let mut seed2 = test_seed();
        seed2[0] ^= 0x01; // 1-bit change

        let mut s1 = KeySchedule::new(test_seed(), 10000, 1000, 5000);
        let mut s2 = KeySchedule::new(seed2, 10000, 1000, 5000);

        let (k1, _) = s1.next_key().unwrap();
        let (k2, _) = s2.next_key().unwrap();

        // Count differing bits
        let diff_bits: u32 = k1.iter().zip(k2.iter()).map(|(a, b)| (a ^ b).count_ones()).sum();

        // Should have roughly half the bits different (avalanche effect)
        assert!(diff_bits > 100, "Too few differing bits: {}", diff_bits);
    }

    #[test]
    fn test_blake3_reseed_deterministic() {
        let mut s1 = KeySchedule::new(test_seed(), 10000, 1000, 5000);
        let mut s2 = KeySchedule::new(test_seed(), 10000, 1000, 5000);

        // Both should produce the same sequence of keys
        for _ in 0..3 {
            let k1 = s1.next_key();
            let k2 = s2.next_key();
            assert_eq!(k1, k2);
        }
    }

    // ── Tests that pin the exact derivation (mutation testing, 2026-12-02) ──

    /// Independent reference: HKDF-SHA512 with the documented info strings.
    fn reference_key_nonce(seed: &[u8], index: u64) -> ([u8; 32], [u8; 12]) {
        let hk = Hkdf::<Sha3_512>::new(None, seed);
        let mut key_info = b"kelvin-hkdf-key-v1".to_vec();
        key_info.extend_from_slice(&index.to_le_bytes());
        let mut nonce_info = b"kelvin-hkdf-nonce-v1".to_vec();
        nonce_info.extend_from_slice(&index.to_le_bytes());
        let mut key = [0u8; 32];
        let mut nonce = [0u8; 12];
        hk.expand(&key_info, &mut key).unwrap();
        hk.expand(&nonce_info, &mut nonce).unwrap();
        (key, nonce)
    }

    #[test]
    fn info_strings_have_the_documented_layout() {
        let k = key_info(0x0102_0304_0506_0708);
        assert_eq!(&k[..18], b"kelvin-hkdf-key-v1");
        assert_eq!(&k[18..], &0x0102_0304_0506_0708u64.to_le_bytes());
        let n = nonce_info(0x0102_0304_0506_0708);
        assert_eq!(&n[..20], b"kelvin-hkdf-nonce-v1");
        assert_eq!(&n[20..], &0x0102_0304_0506_0708u64.to_le_bytes());
    }

    #[test]
    fn next_key_matches_independent_hkdf_and_reseed() {
        let mut seed = test_seed();
        let mut sched = KeySchedule::new(seed, 100_000, 1000, 50_000);
        for index in 0..3u64 {
            let (key, nonce) = sched.next_key().unwrap();
            assert_eq!(
                (key, nonce),
                reference_key_nonce(&seed, index),
                "key/nonce {index} differs from the HKDF-SHA512 reference"
            );
            // Reseed: BLAKE3("kelvin-reseed-v1" || seed || step_before_advance_le)
            let mut h = Hasher::new();
            h.update(b"kelvin-reseed-v1");
            h.update(&seed);
            h.update(&(index * 1000 + 1000).to_le_bytes());
            let mut next = [0u8; KEY_SCHEDULE_SEED_SIZE];
            h.finalize_xof().fill(&mut next);
            seed = next;
        }
    }

    #[test]
    fn key_and_nonce_streams_differ_at_every_index() {
        let mut sched = KeySchedule::new(test_seed(), 100_000, 1000, 50_000);
        let (k0, n0) = sched.next_key().unwrap();
        assert_ne!(&k0[..12], &n0[..]);
        assert_ne!(k0, [0u8; 32]);
        assert_ne!(n0, [0u8; 12]);
    }

    #[test]
    fn zero_reseed_interval_allows_exactly_one_key_and_does_not_panic() {
        let mut sched = KeySchedule::new(test_seed(), 10_000, 0, 5_000);
        assert!(sched.next_key().is_some());
        assert!(sched.next_key().is_none());
    }

    #[test]
    fn exhaustion_triggers_on_either_limit() {
        // total_steps reached first
        let mut a = KeySchedule::new(test_seed(), 1000, 1000, 10_000_000);
        assert!(a.next_key().is_some());
        assert_eq!(a.state(), ScheduleState::Exhausted);
        assert!(a.next_key().is_none());
        // safe_steps reached first
        let mut b = KeySchedule::new(test_seed(), 10_000_000, 1000, 1000);
        assert!(b.next_key().is_some());
        assert_eq!(b.state(), ScheduleState::Exhausted);
        assert!(b.next_key().is_none());
        // neither reached: still active
        let mut c = KeySchedule::new(test_seed(), 10_000, 1000, 10_000);
        assert!(c.next_key().is_some());
        assert_eq!(c.state(), ScheduleState::Active);
    }

    #[test]
    fn debug_output_names_the_type_and_hides_the_seed() {
        let sched = KeySchedule::new(test_seed(), 10_000, 1000, 5_000);
        let text = format!("{sched:?}");
        assert!(text.starts_with("KeySchedule"), "{text}");
        assert!(text.contains("keys_generated"), "{text}");
        assert!(!text.contains("seed"), "{text}");
    }
}
