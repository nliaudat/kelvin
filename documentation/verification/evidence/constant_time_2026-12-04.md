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

## Q20 follow-up: Photon encrypt at 10^6 measurements (2026-12-06, S2)

Setup: `KELVIN_CT_SAMPLES=1000000` (new override of the measurement count),
`start /affinity 10 /high`: logical CPU 4 only (one core, its SMT sibling
CPU 5 idle, assuming the usual sibling numbering), Xeon E5-2683 v4, Windows 11,
release build. Before the runs: `docker ps` empty, no cargo/rustc/Kani job,
other sessions idle. Between runs I built the bench and read code, nothing
else ran during a timing run. Turbo and frequency scaling not disabled.
dudect-bencher reports n = measurements kept after its outlier handling.

| Benchmark (10^6 requested) | run 1 | run 2 | run 3 |
|---|---|---|---|
| `bench_ct_photon_encrypt` (as in Q6) | +11.89 (n 0.81M) | **+27.08** (n 0.86M) | +12.34 (n 0.73M) |
| `bench_ct_photon_encrypt_null` (both classes random keys) | −2.31 (n 0.88M) | not run | not run |
| `bench_ct_photon_decrypt` | −2.46 (n 0.66M) | not run | not run |
| `bench_ct_photon_encrypt_warm` (untimed encrypt on the same seed first, as decrypt does) | +5.14 (n 0.88M) | −2.08 (n 0.98M) | +2.10 (n 0.98M) |

Reading:
- Plain Photon encrypt gave |t| 11.9 to 27.1 with a stable positive sign, which
  at 10^5 had looked like noise. Taken alone this would be a key-dependent
  timing signal.
- The null control (same harness, no fixed class) stays at |t| 2.31, and
  decrypt (same keystream code) at 2.46, so the machine and the t statistic are
  not producing large values by themselves.
- The only difference between the encrypt and decrypt harnesses is that decrypt
  runs an untimed encrypt on the same seed first. Giving encrypt the same
  warm-up (`_warm`) removes the large values: +5.14, −2.08, +2.10, the sign
  changes. So the large t of the plain harness is explained by what is cold or
  warm before the timed call (fixed key repeated vs fresh key: caches, branch
  predictors, allocator state), not by the cipher. That is an inference from
  one control, not proved.
- Run 1 of `_warm` (+5.14) is above 4.5 once. Runs 2 and 3 are below. It is
  not clean; it is not stable evidence of a leak either (sign flips).
- Reading `kelvin/src/photon.rs` and `authenticated.rs`: in the Photon encrypt
  path every branch/length depends on public values (counters, data length,
  reseed interval); HKDF-SHA3-512, BLAKE3, SHAKE256 and KMAC128 are called on
  the seed with no seed-dependent branch or index in the Kelvin code. The
  dependencies were not inspected and the machine code was not checked. No code
  change was made: no real key dependence was found.
- Not covered: Quantum/ChaCha at 10^6 (the Quantum run was cut by a tool time
  limit, 1 MiB cache per measurement), a second physical core, turbo off,
  other CPUs, ctgrind on the machine code, AES-GCM, Prism/Split/Flare/Chaos,
  streaming, failing tag checks. Not claimed constant time.

## Work log (from TODO.md)

Moved verbatim from [TODO.md](../../../TODO.md) on 2026-12-04 (Q22); TODO.md keeps the
open items and a one-paragraph status.

### TODO item 3 — C5, side-channel hardening

- Done (2026-11-29): [audit by reading](../../security/side_channel_audit_2026-11-29.md)
  of the encrypt/decrypt paths. It found no place there that needs an additional
  `subtle` primitive. Dependencies, parsing, CLI and bindings were not covered.
- Done (Q6, S1 2026-12-04): dudect fixed-vs-random-key measurement of
  encrypt/decrypt, [results](constant_time_2026-12-04.md), bench
  `tests/constant_time_bench/src/encrypt_decrypt.rs`
  (`constant_time_bench --filter bench_ct_`).
  - Paths: `ChaChaStream` (the cipher `Kelvin::encrypt`/`decrypt` use after the
    orbital setup, 32-byte key), `KelvinPhotonAuthenticated` and
    `KelvinQuantumAuthenticated` (`encrypt_final`/`decrypt_final`, 2048-byte
    seed). Fixed 256-byte plaintext; only the encrypt/decrypt call is timed.
    Reading of "keys": the cipher key/seed, not the `OrbitalConfig` (building a
    `Kelvin` per measurement would run the simulation each time).
  - Pinning: `start /affinity F0 /high` = logical CPUs 4–7 (2 physical cores
    with SMT siblings) of a Xeon E5-2683 v4, priority High; Windows 11,
    100 ns timer. Turbo/frequency scaling not disabled.
  - Measurements: 100,000 per benchmark per run; two complete runs (2: 15:54–
    16:22, 3: 16:22–16:50) with the final harness, plus a first run with a
    harness whose untimed preparation differed between classes (Right drew
    2048 random bytes, Left did not; fixed after it, stopped by a tool time
    limit before the last benchmark).
  - Nothing else ran: no Docker container (`docker ps` empty, the user stopped
    the long jobs), no cargo/Kani/Lean job, the other sessions idle, processor
    load 0 % at the start; Docker Desktop and the idle sessions stayed resident.
  - max t (run 2 / run 3): chacha encrypt −1.55 / −2.07, chacha decrypt
    +2.34 / +1.47, photon decrypt −1.69 / −1.56, quantum encrypt +1.43 (from a
    crop of a few hundred samples) / −2.74, quantum decrypt +2.09 / −1.68,
    **photon encrypt +5.74 / +2.90** (first harness: −6.31, photon decrypt
    −7.76).
  - Reading: no key-dependent timing detected at 10^5 measurements for
    ChaCha20-Poly1305, Quantum and Photon decrypt. Photon encrypt is
    **inconclusive/unstable** (above 4.5 once, below once, sign flips across
    harness versions; decrypt runs the same keystream code and stays below).
    Not claimed constant-time. Open: 10^6+ measurements on one isolated physical
    core with turbo off for Photon; AES-GCM, Prism/Split/Flare/Chaos/streaming;
    failing tag checks; ctgrind on the machine code.
- Done (2026-12-02): NIST SP 800-90B `ea_iid` / `ea_non_iid` (official tool,
  Docker) on 1,000,000 bytes of keystream per mode, `documentation/verification/evidence/nist_ea_2026-12-02.md`.
  IID min-entropy 7.865 (photon), 7.874 (quantum), 7.878 (secure) bits per byte;
  non-IID 7.315 / 7.126 / 7.250. All IID tests pass. An OS-random control gives
  7.882 / 7.276, so the values are in the control's range. One key per mode.
  This is a statistical check of the conditioned output, not a side-channel
  result (filed here as requested; it belongs with item 4 as well) and says
  nothing about the entropy of the orbital state.
