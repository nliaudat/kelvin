//! Benchmark: encrypt and decrypt with a fixed key vs. random keys (Q6, TODO 3, C5).
//!
//! The dudect "fixed vs. random" test (Reparaz, Balasch, Verbauwhede 2017):
//! class Left always uses one fixed key, class Right a fresh random key per
//! measurement. The plaintext is the same fixed message in both classes, so
//! the key is the only input that differs. A timing difference that depends
//! on the key shows up as a large Welch t statistic.
//!
//! Only the encrypt or decrypt call is timed. Building the cipher instance
//! (key setup) and, for decrypt, producing a valid ciphertext happen before
//! the timed closure. Classes are interleaved at random.
//!
//! Paths measured:
//! - `ChaChaStream` (ChaCha20-Poly1305): the cipher `Kelvin::encrypt` and
//!   `Kelvin::decrypt` call after the orbital setup. The `Kelvin` wrapper adds
//!   only a position check; building a `Kelvin` per measurement would run the
//!   n-body simulation each time, so the key here is the 32-byte cipher key.
//! - `KelvinPhotonAuthenticated` (SHAKE256 keystream + KMAC128 tag), key =
//!   2048-byte seed.
//! - `KelvinQuantumAuthenticated` (keystream with floating-point perturbation,
//!   TODO 11, + KMAC128 tag), key = 2048-byte seed.

use std::cell::RefCell;

use dudect_bencher::{rand::RngExt, BenchRng, Class, CtRunner};
use kelvin::{
    ChaChaStream, KelvinPhotonAuthenticated, KelvinQuantumAuthenticated, StreamCipher,
    AUTH_OVERHEAD, PHOTON_BASE_SEED_SIZE, QUANTUM_BASE_SEED_SIZE,
};

/// Default number of measurements per benchmark run (both classes together).
pub const DEFAULT_SAMPLES: usize = 100_000;

/// Number of measurements per benchmark run: `KELVIN_CT_SAMPLES` if set
/// (Q20 runs 10^6 or more), else [`DEFAULT_SAMPLES`].
fn num_samples() -> usize {
    std::env::var("KELVIN_CT_SAMPLES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_SAMPLES)
}

/// Plaintext length in bytes (fixed, identical in both classes).
pub const MSG_LEN: usize = 256;

/// Tag length of ChaCha20-Poly1305.
const AEAD_TAG: usize = 16;

/// Reseed budget for the Photon / Quantum instances (one chunk is used).
const MAX_RESEEDS: u64 = 16;

fn fixed_plaintext() -> [u8; MSG_LEN] {
    let mut p = [0u8; MSG_LEN];
    for (i, b) in p.iter_mut().enumerate() {
        *b = (i as u8).wrapping_mul(31).wrapping_add(7);
    }
    p
}

/// Draw the class and return the key for it: the fixed key for Left, a fresh
/// random key for Right.
///
/// Both classes do the same work before the measurement (draw N random
/// bytes, then one N-byte copy), so the untimed preparation leaves the caches
/// and branch predictors in the same kind of state. A first version drew the
/// random bytes for Right only; see TODO item 3 for what that changed.
fn pick_key<const N: usize>(rng: &mut BenchRng, fixed: &[u8; N]) -> (Class, [u8; N]) {
    let left = rng.random::<bool>();
    let mut fresh = [0u8; N];
    for b in fresh.iter_mut() {
        *b = rng.random::<u8>();
    }
    let src = if left { fixed } else { &fresh };
    let mut k = [0u8; N];
    k.copy_from_slice(std::hint::black_box(src));
    (if left { Class::Left } else { Class::Right }, k)
}

fn random_array<const N: usize>(rng: &mut BenchRng) -> [u8; N] {
    let mut k = [0u8; N];
    for b in k.iter_mut() {
        *b = rng.random::<u8>();
    }
    k
}

/// ChaCha20-Poly1305 encrypt: fixed vs. random 32-byte key (fixed nonce).
pub fn bench_ct_chacha_encrypt(runner: &mut CtRunner, rng: &mut BenchRng) {
    let fixed: [u8; 32] = random_array(rng);
    let nonce = [0x24u8; 12];
    let pt = fixed_plaintext();
    for _ in 0..num_samples() {
        let (class, key) = pick_key(rng, &fixed);
        let cipher = RefCell::new(ChaChaStream::new(key, nonce));
        let buf = RefCell::new([0u8; MSG_LEN + AEAD_TAG]);
        buf.borrow_mut()[..MSG_LEN].copy_from_slice(&pt);
        runner.run_one(class, || cipher.borrow_mut().encrypt_in_place(&mut buf.borrow_mut()[..]));
    }
}

/// ChaCha20-Poly1305 decrypt (valid ciphertext): fixed vs. random key.
pub fn bench_ct_chacha_decrypt(runner: &mut CtRunner, rng: &mut BenchRng) {
    let fixed: [u8; 32] = random_array(rng);
    let nonce = [0x24u8; 12];
    let pt = fixed_plaintext();
    for _ in 0..num_samples() {
        let (class, key) = pick_key(rng, &fixed);
        let mut ct = [0u8; MSG_LEN + AEAD_TAG];
        ct[..MSG_LEN].copy_from_slice(&pt);
        ChaChaStream::new(key, nonce).encrypt_in_place(&mut ct).expect("encrypt");
        let cipher = RefCell::new(ChaChaStream::new(key, nonce));
        let buf = RefCell::new(ct);
        runner.run_one(class, || cipher.borrow_mut().decrypt_in_place(&mut buf.borrow_mut()[..]));
    }
}

/// Photon authenticated encrypt: fixed vs. random 2048-byte seed.
pub fn bench_ct_photon_encrypt(runner: &mut CtRunner, rng: &mut BenchRng) {
    let fixed: [u8; PHOTON_BASE_SEED_SIZE] = random_array(rng);
    let pt = fixed_plaintext();
    for _ in 0..num_samples() {
        let (class, seed) = pick_key(rng, &fixed);
        let cipher = RefCell::new(KelvinPhotonAuthenticated::new(seed, MAX_RESEEDS));
        let buf = RefCell::new([0u8; MSG_LEN + AUTH_OVERHEAD]);
        buf.borrow_mut()[..MSG_LEN].copy_from_slice(&pt);
        runner.run_one(class, || cipher.borrow_mut().encrypt_final(&mut buf.borrow_mut()[..]));
    }
}

/// Photon authenticated decrypt (valid ciphertext): fixed vs. random seed.
pub fn bench_ct_photon_decrypt(runner: &mut CtRunner, rng: &mut BenchRng) {
    let fixed: [u8; PHOTON_BASE_SEED_SIZE] = random_array(rng);
    let pt = fixed_plaintext();
    for _ in 0..num_samples() {
        let (class, seed) = pick_key(rng, &fixed);
        let mut ct = [0u8; MSG_LEN + AUTH_OVERHEAD];
        ct[..MSG_LEN].copy_from_slice(&pt);
        KelvinPhotonAuthenticated::new(seed, MAX_RESEEDS).encrypt_final(&mut ct).expect("encrypt");
        let cipher = RefCell::new(KelvinPhotonAuthenticated::new(seed, MAX_RESEEDS));
        let buf = RefCell::new(ct);
        runner.run_one(class, || cipher.borrow_mut().decrypt_final(&mut buf.borrow_mut()[..]));
    }
}

/// Quantum authenticated encrypt: fixed vs. random 2048-byte seed.
pub fn bench_ct_quantum_encrypt(runner: &mut CtRunner, rng: &mut BenchRng) {
    let fixed: [u8; QUANTUM_BASE_SEED_SIZE] = random_array(rng);
    let pt = fixed_plaintext();
    for _ in 0..num_samples() {
        let (class, seed) = pick_key(rng, &fixed);
        let cipher = RefCell::new(KelvinQuantumAuthenticated::new(seed, MAX_RESEEDS));
        let buf = RefCell::new([0u8; MSG_LEN + AUTH_OVERHEAD]);
        buf.borrow_mut()[..MSG_LEN].copy_from_slice(&pt);
        runner.run_one(class, || cipher.borrow_mut().encrypt_final(&mut buf.borrow_mut()[..]));
    }
}

/// Quantum authenticated decrypt (valid ciphertext): fixed vs. random seed.
pub fn bench_ct_quantum_decrypt(runner: &mut CtRunner, rng: &mut BenchRng) {
    let fixed: [u8; QUANTUM_BASE_SEED_SIZE] = random_array(rng);
    let pt = fixed_plaintext();
    for _ in 0..num_samples() {
        let (class, seed) = pick_key(rng, &fixed);
        let mut ct = [0u8; MSG_LEN + AUTH_OVERHEAD];
        ct[..MSG_LEN].copy_from_slice(&pt);
        KelvinQuantumAuthenticated::new(seed, MAX_RESEEDS).encrypt_final(&mut ct).expect("encrypt");
        let cipher = RefCell::new(KelvinQuantumAuthenticated::new(seed, MAX_RESEEDS));
        let buf = RefCell::new(ct);
        runner.run_one(class, || cipher.borrow_mut().decrypt_final(&mut buf.borrow_mut()[..]));
    }
}

/// Null control for Photon encrypt (Q20): the same code and harness, but both
/// classes use fresh random seeds, so no key-dependent effect can exist. A
/// large |t| here would mean the harness or machine, not the cipher.
pub fn bench_ct_photon_encrypt_null(runner: &mut CtRunner, rng: &mut BenchRng) {
    let pt = fixed_plaintext();
    for _ in 0..num_samples() {
        let class = if rng.random::<bool>() { Class::Left } else { Class::Right };
        let seed: [u8; PHOTON_BASE_SEED_SIZE] = random_array(rng);
        let cipher = RefCell::new(KelvinPhotonAuthenticated::new(seed, MAX_RESEEDS));
        let buf = RefCell::new([0u8; MSG_LEN + AUTH_OVERHEAD]);
        buf.borrow_mut()[..MSG_LEN].copy_from_slice(&pt);
        runner.run_one(class, || cipher.borrow_mut().encrypt_final(&mut buf.borrow_mut()[..]));
    }
}

/// Photon encrypt with an untimed warm-up on the same seed (Q20). The decrypt
/// benchmark builds its ciphertext with an untimed encrypt on the same seed,
/// so both classes run the key setup once before the timed call; the plain
/// encrypt benchmark does not. This variant gives encrypt the same warm-up to
/// test whether the encrypt/decrypt gap is a harness effect.
pub fn bench_ct_photon_encrypt_warm(runner: &mut CtRunner, rng: &mut BenchRng) {
    let fixed: [u8; PHOTON_BASE_SEED_SIZE] = random_array(rng);
    let pt = fixed_plaintext();
    for _ in 0..num_samples() {
        let (class, seed) = pick_key(rng, &fixed);
        let mut warm = [0u8; MSG_LEN + AUTH_OVERHEAD];
        warm[..MSG_LEN].copy_from_slice(&pt);
        KelvinPhotonAuthenticated::new(seed, MAX_RESEEDS).encrypt_final(&mut warm).expect("encrypt");
        let cipher = RefCell::new(KelvinPhotonAuthenticated::new(seed, MAX_RESEEDS));
        let buf = RefCell::new([0u8; MSG_LEN + AUTH_OVERHEAD]);
        buf.borrow_mut()[..MSG_LEN].copy_from_slice(&pt);
        runner.run_one(class, || cipher.borrow_mut().encrypt_final(&mut buf.borrow_mut()[..]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The decrypt benches must time successful decryptions.
    #[test]
    fn prepared_ciphertexts_decrypt() {
        let pt = fixed_plaintext();
        let key = [9u8; 32];
        let nonce = [0x24u8; 12];
        let mut ct = [0u8; MSG_LEN + AEAD_TAG];
        ct[..MSG_LEN].copy_from_slice(&pt);
        ChaChaStream::new(key, nonce).encrypt_in_place(&mut ct).unwrap();
        ChaChaStream::new(key, nonce).decrypt_in_place(&mut ct).unwrap();
        assert_eq!(&ct[..MSG_LEN], &pt[..]);

        let seed = [5u8; PHOTON_BASE_SEED_SIZE];
        let mut ct = [0u8; MSG_LEN + AUTH_OVERHEAD];
        ct[..MSG_LEN].copy_from_slice(&pt);
        KelvinPhotonAuthenticated::new(seed, MAX_RESEEDS).encrypt_final(&mut ct).unwrap();
        KelvinPhotonAuthenticated::new(seed, MAX_RESEEDS).decrypt_final(&mut ct).unwrap();
        assert_eq!(&ct[..MSG_LEN], &pt[..]);

        let seed = [5u8; QUANTUM_BASE_SEED_SIZE];
        let mut ct = [0u8; MSG_LEN + AUTH_OVERHEAD];
        ct[..MSG_LEN].copy_from_slice(&pt);
        KelvinQuantumAuthenticated::new(seed, MAX_RESEEDS).encrypt_final(&mut ct).unwrap();
        KelvinQuantumAuthenticated::new(seed, MAX_RESEEDS).decrypt_final(&mut ct).unwrap();
        assert_eq!(&ct[..MSG_LEN], &pt[..]);
    }
}
