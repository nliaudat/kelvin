# Constant-time measurement of encrypt and decrypt (2026-12-04, Q6)

Method: dudect fixed-vs-random-key test (Reparaz, Balasch, Verbauwhede 2017),
`dudect-bencher` 0.7 (Welch t-test on the full distribution and on 100
percentile crops; the reported `max t` is the largest |t| among them).
Code: `tests/constant_time_bench/src/encrypt_decrypt.rs`, run with
`constant_time_bench --filter bench_ct_` (release build, rustc 1.99.0,
source `dev` at `4239bed` plus that file).

**A measurement, not a proof.** A |t| below 4.5 means no timing difference was
detected with this many measurements on this machine; it does not show that
the code is constant-time. The compiled code was not inspected.

## Setup

- Machine: Intel Xeon E5-2683 v4 (16 cores, 32 logical CPUs, SMT on),
  Windows 11 Pro, timer `std::time::Instant` (QueryPerformanceCounter, 100 ns
  resolution).
- Pinning: `start /affinity F0 /high`, i.e. logical CPUs 4 to 7 (two physical
  cores with their SMT siblings), priority class High. One process at a time.
- Load: no Docker container running (`docker ps` empty: the user had stopped
  gracious_beaver, docker-kani-run-de373dbee3f1 and the CryptoVerif run), no
  cargo, Kani or Lean job, all other Claude Code sessions idle, processor load
  0 % before the start. Resident but idle: Docker Desktop backend, the idle
  sessions, the RDP session. Frequency scaling and turbo were not disabled.
- Classes: Left = one fixed key for the whole run, Right = a fresh random key
  per measurement, chosen at random per measurement. The plaintext is the same
  fixed 256-byte message in both classes. Only the encrypt or decrypt call is
  timed; the cipher instance is built (and, for decrypt, a valid ciphertext
  made) before the timed closure.
- 100,000 measurements per benchmark per run (both classes together).

| Benchmark | Path | Key |
|-----------|------|-----|
| `bench_ct_chacha_encrypt` / `_decrypt` | `ChaChaStream` (ChaCha20-Poly1305), what `Kelvin::encrypt`/`decrypt` call after the orbital setup | 32-byte cipher key |
| `bench_ct_photon_encrypt` / `_decrypt` | `KelvinPhotonAuthenticated` `encrypt_final` / `decrypt_final` (SHAKE256 keystream + KMAC128); the timed call includes the lazy first-use HKDF + BLAKE3 over the seed | 2048-byte seed |
| `bench_ct_quantum_encrypt` / `_decrypt` | `KelvinQuantumAuthenticated` `encrypt_final` / `decrypt_final` (cache copy + KMAC128; the 1 MiB SHAKE256 cache is filled in `new`, outside the timed call) | 2048-byte seed |

The `Kelvin` wrapper itself was not timed: building one per measurement runs
the n-body simulation. It adds a position check on lengths only.

## Results (max t; |t| > 4.5 is the usual dudect threshold)

Run 1 used a first version of the harness, in which only the Right class drew
2048 random bytes just before the measurement (asymmetric untimed work, a known
source of false positives). Runs 2 and 3 use the corrected harness (both
classes draw the random bytes and do one copy). Run 1 was stopped by a tool
time limit during the last benchmark.

| Benchmark | Run 1 (first harness) | Run 2 (15:54–16:22) | Run 3 (16:22–16:50) |
|-----------|------|------|------|
| chacha_encrypt | −0.79 | −1.55 | −2.07 |
| chacha_decrypt | +1.02 | +2.34 | +1.47 |
| photon_encrypt | −6.31 | **+5.74** | +2.90 |
| photon_decrypt | −7.76 | −1.69 | −1.56 |
| quantum_encrypt | not finished | +1.43 (from a crop of a few hundred samples) | −2.74 |
| quantum_decrypt | +1.75 | +2.09 | −1.68 |

## Reading

- ChaCha20-Poly1305, Quantum (both directions) and Photon decrypt: |t| below
  4.5 in both runs with the corrected harness. No key-dependent timing was
  detected at 10^5 measurements.
- Photon encrypt: **inconclusive and unstable**. |t| = 5.74 in run 2 and 2.90
  in run 3, and the sign differs from run 1. A real key-dependent leak would be
  expected to keep its sign. Photon decrypt runs the same keystream code and
  stayed below 4.5 in runs 2 and 3. That points to noise, but it does not rule
  out a leak. Next step: 10^6 or more measurements (`--continuous`), a single
  physical core with its SMT sibling idle, and the turbo off.
- Not covered: AES-256-GCM (`aes-ni` feature), Prism, Split, Flare, Chaos and
  streaming modes, failing tag checks (the decrypt benches time successful
  decryptions only), the code inside dependencies, other CPUs and compilers,
  and ctgrind-style analysis of the machine code.

No statement "constant time" is made on the basis of these runs.
