# Kelvin — Quantum-Resistant Chaotic-Entropy Stream Cipher

[![License](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue)](licence.md)
[![Crates.io](https://img.shields.io/crates/v/kelvin.svg)](https://crates.io/crates/kelvin)

> **Note:** CI badges omitted — automated workflows are currently disabled (see `.github/workflows/`); the release gate (`scripts/test_all.bat`) was green 2026-10-10.

> **Project Name:** kelvin — **K**ey derivation from n-body **E**lliptic **L**yapunov **V**ortex **IN**stability
> *A chaotic 3D n-body gravitational key derivation system*

> **Research-grade cryptography.** No independent audit, no formal security reduction — see the [Compliance Register](COMPLIANCE.md) (residual risks + per-item status) and [Novel Contributions](documentation/patent/contribution_analysis.md) (what this project contributes). Effective security is 128-bit post-quantum via SHAKE256, nothing more.

Kelvin is a **deterministic key derivation function (KDF)** based on **fixed-point gravitational n-body simulation**, with reference stream cipher modes demonstrating the KDF output. The novel contribution is the chaotic n-body → SHAKE256 extraction pipeline. The stream cipher modes (V2 Chaos, V3 Photon, H Quantum) consume KDF seed material via standard SHAKE256 XOR — their security is bounded by SHAKE256's 128-bit post-quantum resistance, identical to any SHAKE256-based construction. The KDF security (inverting the n-body simulation from SHAKE256 output) is a novel conjecture, not a formally proven reduction.

The core insight: the n-body problem has no closed-form solution for N ≥ 3. The simulation itself is **not** one-way: the rounded Verlet step has an exact inverse on the full state (proved in `proofs/lean`, `Integrator.lean`, and confirmed bit for bit on the Rust code), so whoever holds the final positions and velocities can recover the initial ones. The conjecture is that the **extraction** is one-way: an attacker sees only SHAKE256 output, and under the assumption that it cannot be inverted (see [Security Assumptions](documentation/security/security_assumptions.md) and [THREAT_MODEL.md](THREAT_MODEL.md) §3.1), they cannot shortcut the simulation — they must run the same deterministic integration (Verlet or Euler) step-by-step for each candidate configuration to reproduce the keystream. The Euler method amplifies trajectory divergence ~10× faster than Verlet through numerical instability, creating stronger trajectory divergence (this is a conjecture about complicating initial-condition recovery, not a proven property). This creates a **computational asymmetry**: legitimate parties pay the simulation cost once, while attackers face the same cost for every guess.

> ⚠️ **Important caveat**: Like any stream cipher, known plaintext reveals the keystream for that session. With known plaintext, the n-body layer is bypassed and the attacker directly attacks SHAKE256 preimage resistance (256-bit classical, 128-bit quantum). The computational asymmetry protects the **KDF** (making brute-force config search expensive), not the **stream cipher** (which is bounded by SHAKE256 resistance).

Kelvin's XOR-based modes (V2 Chaos, V3 Photon, H Quantum, Prism, Split, Flare) produce a **quantum-resistant keystream** — data is XOR-encrypted byte-by-byte with keystream derived from SHAKE256 (NIST PQC standard). These modes (and V1 ChaCha20Poly1305 AEAD for authenticated bulk encryption) are structurally different from block ciphers: there is no algebraic round function. Instance separation comes from session nonces (see below), not wire nonces. No known attack is faster than brute force — and the effective security is 128-bit post-quantum (SHAKE256 bound).

![Orbital simulation demo](documentation/concept/demo_video/orbital_demo.gif)

## Quick Start

```bash
# Generate a random orbital configuration
cargo run -p kelvin-cli -- keygen --output key.json

# Encrypt a file (prints a fresh session nonce — store it)
cargo run -p kelvin-cli -- encrypt --config key.json --input plaintext.txt --output ciphertext.bin

# Decrypt a file (same nonce is required)
cargo run -p kelvin-cli -- decrypt --config key.json --input ciphertext.bin --output decrypted.txt --nonce <printed-nonce>
```

## Mode Comparison

| Mode | Name | Cipher Type | Auth | Keystream | Speed (in-memory) | Use Case |
|------|------|-------------|:----:|-----------|:-----------------:|----------|
| **V1** | Kelvin-Secure | ChaCha20Poly1305 (AEAD) | ✅ AEAD | Finite (~28 GiB) | 🚀 1,644 MB/s | General purpose with authentication |
| **V2** | Kelvin-Chaos | **Per-Step Stream** (SHAKE256 XOR) | ✅ Default | ≈Limited⁴ (1B-step Verlet cap; Euler 100M) | 🐌 34 MB/s | Streaming, real-time |
| **V3** | Kelvin-Photon | **Batch Stream** (HKDF→SHAKE256 XOR) | ✅ Default | Finite | 🚀 542 MB/s | Bulk encryption |
| **H** | Kelvin-Quantum³ | **Hybrid Stream** (V3+V2 XOR) | ✅ Default | Finite (100k-reseed chain) | 🚀 512 MB/s | Best all-around |
| **—** | Kelvin-Prism | **HE Stream** (HKDF→SHAKE256) | ❌ | Finite | 🚀 ~542 MB/s | Stream key generation for HE |
| **—** | Kelvin-Split | **Split Stream** (HKDF→SHAKE256) | ❌ | Finite | 🚀 ~542 MB/s | XOR key splitting for HE |
| **—** | Kelvin-Flare | **FHE Stream** (HKDF→SHAKE256) | ❌ | Finite | 🚀 ~542 MB/s | FHE secret key generation |


> ³ The name "Quantum" refers to the hybrid V2+V3 architecture, not quantum-mechanical properties. The security of all Kelvin modes derives from classical chaotic n-body dynamics and standardized cryptographic primitives (SHAKE256, HKDF-SHA512), not from quantum mechanics.
> ⁴ V2 keystream is bounded by the simulation safety limit (1 billion Verlet steps, 100M Euler) — see the Finite Precision Analysis in proof_of_concept.md for periodicity considerations. All finite-state chaotic systems eventually cycle; the practical limit is determined by the step count.


## What Makes Kelvin Novel

Kelvin derives cryptographic keys from the **fixed-point gravitational n-body simulation** — a novel approach to key derivation that differs from traditional KDFs (algebraic hardness, memory-hard functions) and from other chaos-based cryptosystems.

> ⚠️ **Known Prior Art:** The broad concept of "n-body chaotic cryptography" was previously described by Kwong et al. (2025) using a restricted four-body memristor system for image encryption. Kelvin distinguishes itself via: (1) full gravitational 8-body simulation (not restricted), (2) Q32.64 fixed-point arithmetic (deterministic by integer-only design), (3) general-purpose multi-mode architecture (not image-specific). See [Patent Review #3](documentation/patent/patent_review_3.md) for full analysis.


## How It Works

Kelvin's security rests on the unpredictability of chaotic n-body dynamics. The system follows a deterministic pipeline that transforms a shared orbital configuration into a **quantum-resistant keystream**:

```
OrbitalConfig (masses, positions, velocities, G, ε)
    │
    ▼
┌──────────────────────────────────────────────────────────────┐
│  Phase 1: Orbital Simulation (Verlet/Euler)                   │
│  • Simulate N-body gravitational dynamics (48 DOF chaos at standard)      │
│  • Monitor for stability (Lyapunov, ejections, collapses)     │
│  • Run for total_steps iterations (chaotic regime enforced)   │
└──────────────────────────┬───────────────────────────────────┘
                           │
                           ▼
┌──────────────────────────────────────────────────────────────┐
│  Phase 2: Entropy Extraction (SHAKE256)                       │
│  • Hash final orbital state + physical constants + forces     │
│  • Produce 2048-byte entropy pool                             │
│  • Domain-separated: V2/V3/H/Prism/Split/Flare are isolated  │
└──────────────────────────┬───────────────────────────────────┘
                           │
                           ▼
┌──────────────────────────────────────────────────────────────┐
│  Phase 3: Key Schedule (HKDF-SHA512 + BLAKE3)                 │
│  • Derive keystream: key ≥ plaintext, bound to the session nonce         │
│  • Reseed pool after each key (forward secrecy — no reuse)    │
│  • Exhausted after max_keys (each key used exactly once)      │
└──────────────────────────┬───────────────────────────────────┘
                           │
                           ▼
          Quantum-Resistant Stream Cipher Keystream
          (computationally indistinguishable from random)
```

The resulting keystream is used as a **quantum-resistant stream cipher**: data is XOR-encrypted byte-by-byte with the keystream. Since the keystream is derived via SHAKE256 (NIST PQC standard) from chaotic dynamics with no closed-form solution, it is computationally indistinguishable from random — and no known quantum algorithm can shortcut the simulation.


## Why a Stream Cipher Without Nonces?

Kelvin's V2 (Chaos), V3 (Photon), H (Quantum), Prism, Split, and Flare modes are all **XOR-based stream ciphers**. Unlike traditional stream ciphers (ChaCha20, AES-CTR) that carry a wire nonce/IV, Kelvin binds a **session nonce** into seed extraction — same config + different nonces = independent keystreams, managed by the caller (the CLI generates one by default).

In a standard nonce-based stream cipher, encrypting the same data twice under the same key with different nonces produces different ciphertexts. Kelvin achieves this differently: the orbital configuration acts as both key and context — each instance consumes its keystream sequentially through key schedule reseeding, so two different messages encrypted with the same config at different step counts produce different keystream segments.

> ⚠️ **Important caveat**: The absence of a wire nonce means there is no built-in defense against config reuse between instances *unless you use session nonces*. Loading the same orbital configuration into two separate `Kelvin` instances with the same (or empty) nonce and encrypting different data with each produces identical keystream prefixes — this is the two-time pad problem. Users MUST either ensure each orbital configuration is used by at most one `Kelvin` instance, or pass a unique session nonce per instance (`Kelvin::new_with_nonce`, `KelvinStreaming::new_with_nonce`, CLI `--nonce <hex>`). Same config + different nonces = independent keystreams.

Unlike block ciphers (AES) or nonce-based stream ciphers (ChaCha20), Kelvin modes have:

- **Session nonce for instance separation** — uniqueness comes from a per-deployment nonce (`Kelvin::new_with_nonce`, CLI `--nonce`, auto-generated by default) plus per-instance key schedule consumption (see caveat above)
- **No padding or IV** — ciphertext length = plaintext length (plus 33-byte auth tag when `--auth` is on, default)
- **No algebraic structure** — nothing for Shor's algorithm to factor or lattice reduction to exploit (this is true of all symmetric stream ciphers, not unique to Kelvin)
- **Quantum-resistant foundation** — SHAKE256 (NIST PQC) has no known quantum shortcut beyond Grover's (128-bit effective)
- **Malleability is the only attack** — KMAC128 authentication is on by default (opt out with `--no-auth`)

See the [Stream Cipher Security Analysis](documentation/security/stream_cipher_security.md) for the full security argument.



## Security

### What Kelvin Provides

- **Stream cipher architecture**: V2/V3/H/Prism/Split/Flare all use XOR-based stream ciphers with SHAKE256 keystream — quantum-resistant; instance separation via session nonce (same config + same nonce reuses keystream: two-time pad)
- **Deterministic KDF**: Same (config, nonce) → same keystream. Tested, not proved: 18 pinned-hash determinism tests pass on x86_64 and, under QEMU, on aarch64, riscv64 and big-endian s390x, and the Flare and Quantum known-answer tests pass on i686 and aarch64 (one Rust toolchain, 2026-12-02)
- **Chaotic divergence**: Lyapunov exponent λ ≈ 0.7/yr (positive → chaotic regime; pre-`ln(10)`-fix literature quotes 0.693)
- **Key derivation chaining** (labeled "forward secrecy"): BLAKE3 reseeding prevents past key recovery from future state, but this is NOT Perfect Forward Secrecy — if the orbital config is compromised, all past and future keys can be recomputed. True PFS would require ephemeral key material.
- **Constant-time operations**: Integer-only arithmetic; dudect-bencher (|t| < 5) on 12 primitive-level benches, plus a fixed-vs-random-key run on the ChaCha20-Poly1305, Quantum and Photon encrypt/decrypt paths (2026-12-04: no key-dependent timing detected at 10^5 measurements, except Photon encrypt, which was inconclusive; a measurement, not a proof — see [constant_time_2026-12-04.md](documentation/verification/evidence/constant_time_2026-12-04.md) and COMPLIANCE.md §5)
- **Memory safety**: `#![forbid(unsafe_code)]` across all crates
- **Zeroization**: All secret material cleared on drop (verified by runtime read-back test)
- **Formal verification**: 84 Kani harnesses, all passing in one run (arithmetic safety/equivalence, force-factor and acceleration-divisor arithmetic, key derivation inputs, framing, loop invariants), 182 Lean theorems (integrator schedule and exact invertibility of the rounded Verlet step, no `i128` overflow in the acceleration sum, gravity momentum cancellation, key/domain framing, cycle detection, single-operation rounding, the Lyapunov `ln` estimate never exceeding `ln`, the counting behind C3), Tamarin and ProVerif models of the key schedule and hybrid key derivation, and CryptoVerif proofs of key-schedule key secrecy under PRF assumptions and, conditionally (SHAKE256 as a random oracle, uniform configuration), of the extraction step. The C1–C6 security claims about the orbital construction are **not** machine-checked — see [Formal Verification](#formal-verification) section
- **NIST SP 800-90B health tests**: built-in (repetition, adaptive proportion, runs, longest run, Shannon entropy, chi-square, correlation). The official EntropyAssessment tool gives 7.87 bits per byte (IID track) on 10^6 bytes of photon, quantum and secure keystream, the same range as an OS-RNG control. This measures the conditioned SHAKE256/ChaCha20 output, not the entropy of the orbital state, and is not a certification ([record](documentation/verification/evidence/nist_ea_2026-12-02.md))
- **NIST SP 800-22 tests**: 13–15 of 15 statistical tests pass on orbital keystream depending on mode (Random Excursions inapplicable on some 1-MB samples; see `nist_test_anomalies.md`)
- **Post-quantum identity**: ML-DSA-65 (FIPS 204) signatures + ML-KEM-768 (FIPS 203) key encapsulation
- **⚠️ Reseeding note**: The SHAKE256 reseeding is a deterministic transformation — it cannot break finite-precision periodicity in the orbital simulation. See [Finite Precision Analysis](documentation/concept/proof_of_concept.md#48-finite-precision-periodicity-analysis-cang-et-al-2021--unsolved-concern).

### What Kelvin Does NOT Provide

- **Reduction to a standard hard problem**: No reduction to lattices, discrete log, or similar. Security estimates (C1–C5) are plausibility arguments based on chaotic dynamics and SHAKE256 indistinguishability — not formal security reductions. Quoted figures (e.g. representable-space combinatorics) describe bounds on paper models, not operational security, which is 128-bit PQ via SHAKE256 (see COMPLIANCE.md §1).
- **Effective security bound**: All security levels (Standard/Paranoid/Maximum) are bounded by SHAKE256's 128-bit post-quantum effective security. Additional simulation steps increase setup cost but do not raise this bound.
- **Key exchange**: OrbitalConfig must be established out-of-band
- **Memory hardness**: Not a memory-hard KDF (no large memory requirements). The n-body simulation is inherently sequential (each step depends on prior state), preventing GPU/ASIC speedup within a single run. Brute-force parallelism across independent guesses is possible — and the *generated* keyspace is capped by OS CSPRNG entropy (2²⁵⁶), not by representable-space combinatorics.
- **Information-theoretic security**: Kelvin's XOR modes are computational stream ciphers — keystream indistinguishability rests on SHAKE256 (128-bit PQ), not on any information-theoretic argument. See the [Stream Cipher Security Analysis](documentation/security/stream_cipher_security.md) for the full argument.


## Architecture

Kelvin is organized as a Rust workspace with multiple crates:

```
kelvin-core/     — Fixed-point Q32.64 arithmetic, n-body simulation, entropy extraction
kelvin-kdf/      — Key schedule, HKDF-SHA512 derivation, BLAKE3 reseeding
kelvin-stream/   — Streaming cipher modes (ChaCha20Poly1305, SHAKE256 XOR)
kelvin/          — Top-level API (Kelvin, KelvinPhoton, KelvinQuantum, etc., + mode trait)
kelvin-cli/      — Command-line interface (encrypt, decrypt, generate, analyze)
kelvin-ffi/      — C FFI bindings for language interop
fuzz/            — Differential fuzzing vs Python mpmath reference
tests/
├── kelvin-test-server/  — Integration test server
├── kelvin-test-client/  — Integration test client
├── constant_time_bench/ — dudect-bencher side-channel analysis
├── nist_tests/          — SP 800-90B IID health tests
├── nist_800_90b/        — SP 800-90B keystream generation tooling
├── entropy_analysis/    — Statistical entropy analysis harness
├── information_loss/    — C1 information loss empirical validation
├── keystream_indistinguishability/ — C4 keystream indistinguishability
├── lyapunov_certification/ — C2 Lyapunov certification
├── quantum_hardness/    — C3 quantum hardness analysis
├── configuration_space/ — C5 configuration space analysis
├── shake256_bench/      — SHAKE256 throughput benchmarking
├── comparative_bench/   — Criterion benchmarks vs AES-256-CTR
└── zeroize_verify/      — Memory zeroization verification
libs/
└── python/kelvin_pyo3/  — PyO3 language bindings
```

## Installation

### From Source

```bash
# Prerequisites: Rust 1.75+ (install via rustup)
git clone https://github.com/nliaudat/kelvin.git
cd kelvin
# Use --release for optimization (simulation is CPU-intensive)
cargo build --release
```

### From Crates.io

```bash
cargo add kelvin
```

## Usage Examples

### Basic Encryption/Decryption

```rust
use kelvin::{Kelvin, OrbitalConfig};

// Load a keygen-produced configuration (CLI: kelvin keygen --output key.json)
let config = OrbitalConfig::from_json(&std::fs::read_to_string("my-key.json")?)?;

// Session nonce: unique per deployment (same config + same nonce = same keystream)
let nonce = b"deployment-01";

// Create encryption instance (runs simulation)
let mut alice = Kelvin::new_with_nonce(config.clone(), nonce)?;

// Encrypt data in-place (V1 Secure is AEAD: buffer needs 16 extra bytes for the tag)
let mut plaintext = b"Hello, Kelvin!".to_vec();
plaintext.extend_from_slice(&[0u8; 16]);
alice.encrypt(&mut plaintext)?;

// Create decryption instance (separate instance, same config + nonce)
let mut bob = Kelvin::new_with_nonce(config, nonce)?;
bob.decrypt(&mut plaintext)?;

// V1 decrypt verifies the tag in place; strip the 16 tag bytes to compare
assert_eq!(&plaintext[..plaintext.len() - 16], b"Hello, Kelvin!");
```

### Streaming Mode (V2)

```rust
use kelvin::KelvinStreaming;

let mut stream = KelvinStreaming::new(config, 1024).unwrap();
let mut data = b"Large file...".to_vec();
stream.encrypt(&mut data).unwrap();
```

### CLI Usage

```bash
# Generate a random configuration
kelvin keygen --output my-key.json

# Encrypt a file (prints a fresh session nonce — store it)
kelvin encrypt --config my-key.json --input secret.txt --output secret.enc
# Generated session nonce: 9f2c…

# Decrypt a file (same nonce is required)
kelvin decrypt --config my-key.json --input secret.enc --output secret.txt --nonce 9f2c…

# Analyze chaos quality
kelvin analyze --config my-key.json
```

## Performance

| Operation | Throughput (in-memory) | File I/O Bound (1 GB) |
|-----------|:----------------------:|:---------------------:|
| V1 Secure (ChaCha20Poly1305) | **1,644 MB/s** | ~48 MB/s |
| V2 Chaos (per-step SHAKE256 XOR) | **34 MB/s** | ~48 MB/s |
| V3 Photon (HKDF→SHAKE256 XOR) | **542 MB/s** | ~48 MB/s |
| H Quantum (hybrid V3+V2 XOR) | **512 MB/s** | ~48 MB/s |
| Setup + Keygen (8 bodies, 1M steps) | ~1.1s | — |
| Setup + Keygen (8 bodies, 10M steps) | ~12.5s | — |

> **Note:** All crypto throughput is measured on an AMD Ryzen 5 5600 with 1 GB buffers (in-memory, no file I/O). For 1 MiB buffers (smaller/fresh data), throughput is lower (e.g., KelvinQuantum H: 438 MB/s) — see [Comparative Benchmarks](documentation/verification/evidence/bench_comparative.md). File-based benchmarks are bottlenecked by disk I/O (~48 MB/s) regardless of mode. See the [SHAKE256 Benchmark Analysis](documentation/verification/evidence/shake256_benchmark_analysis.md) for details.

## Formal Verification

Kelvin follows Apple's corecrypto blueprint as a *model*, using the Kani Rust Verifier and Lean 4. Only part of it is realised. `docker/run-kani.sh` lists 84 harnesses (69 in `kelvin-core`, 12 in `kelvin-kdf`, 3 in `kelvin`); all 84 passed together in one full run (2026-12-04, [record](proofs/kani/RESULTS_2026-12-04.md)). `proofs/kani/` holds no uncompiled templates. `proofs/lean/check.sh` checks 182 theorems. By proof level:

| Level | Target | Status |
|-------|--------|--------|
| L0: Safety | No overflow for bounded add/sub/mul | ✅ Kani (`fixed_math.rs`) + Lean `FixedPoint` |
| L0: Safety | No `i128` overflow in `compute_accelerations` for validated configurations | ⚠️ Lean `accel_component_fits` on a model of the code (link by reading); Kani on the divisor selection and narrow cases; far-pair cut-off tested (TODO item 9) |
| L1: Functional Equivalence | Division/remainder identities | ⚠️ Partial — identities only, not full arithmetic equivalence |
| L2: Composite Correctness | Newtonian gravity in `compute_accelerations` | ⚠️ Partial — Lean pairwise momentum cancellation only |
| L3: Pipeline Integrity | Full `simulate_and_extract_seed` correctness | ❌ Not proved (tested only) |
| L4: Determinism | Bit-identical results | 🧪 Tested (golden hashes on x86_64, aarch64, riscv64 and big-endian s390x; one toolchain), not proved |

Other results, none of which proves a C1–C6 claim:

- **C1, state level:** a Verlet step loses no information on the full state. The rounded step has an exact inverse (Lean `Integrator.lean`; bit-for-bit on the Rust step in `kelvin-core/tests/verlet_reversal.rs`), so information can only be lost where the state is reduced, at the extraction. The integration is not one-way (TODO items 4 and 12).
- **C6:** Floyd's algorithm is proved correct (`FloydCorrectness.lean`); on four 3-body configurations it found no period within 10^7 steps. This is an observation, not a proof of a long period.
- **Protocol models:** Tamarin and ProVerif (symbolic) for the key schedule and hybrid key derivation; CryptoVerif (computational) for the key schedule and for the extraction step. The extraction result assumes SHAKE256 is a random oracle and the configuration is uniform; the configuration's min-entropy is not established, so C4 is not proved. Assumptions are listed in TODO item 7.
- **C3:** stated precisely as a conditional random-oracle query bound over the `≤ 2^256` seeds `keygen` draws from, `Θ(2^128)` queries; `Ω(2^960)` is withdrawn for generated keys. Lean checks only the counting and the exponent arithmetic (TODO item 5).

See the [documentation map](documentation/README.md), the [verification status](documentation/verification/STATUS.md), the [proof architecture](documentation/verification/architecture.md) and the [verification index](documentation/verification/README.md) for details.

## Documentation

### Architecture & Design
- **[Documentation map](documentation/README.md)** — concept, security, verification, evidence, patent, history
- [Usage Guide](documentation/concept/usage.md) — Detailed API documentation
- [Stream Cipher Security Analysis](documentation/security/stream_cipher_security.md) — Why Kelvin's stream cipher provides strong security guarantees
- [Stream Cipher Mode Study](documentation/concept/Kelvin_Stream_Cipher_Study.md) — Mode comparison and hybrid architecture
- [Mode Flowcharts](documentation/concept/mode_flowcharts.md) — Visual pipeline diagrams for each mode
- [Homomorphic Cryptosystem](documentation/concept/homomorphic_cryptosystem.md) — HE integration with Prism/Split/Flare
- [Security Assumptions](documentation/security/security_assumptions.md) — Codified security assumptions with enforcement locations

### Formal Verification & Security
- [Formal Verification](documentation/verification/architecture.md) — Kani proof strategy (L0–L4)
- [Security Analysis](documentation/security/stream_cipher_security.md) — Quantum-resistant stream cipher security argument
- [Patent Landscape #1](documentation/patent/patent_review_1.md) — Prior art analysis (overview)
- [Patent Landscape #2](documentation/patent/patent_review_2.md) — Prior art analysis (in-depth)
- [Patent Landscape #3](documentation/patent/patent_review_3.md) — Prior art analysis (conclusion)
- [Project History](documentation/history/project_history.md) — Development timeline and milestones

### Performance & Benchmarks
- [SHAKE256 Benchmark Analysis](documentation/verification/evidence/shake256_benchmark_analysis.md) — Detailed throughput breakdown (in-memory vs I/O-bound)
- [Comparative Benchmarks](documentation/verification/evidence/bench_comparative.md) — Kelvin vs AES-256-GCM vs ChaCha20-Poly1305
- [1 GB Benchmark Report](documentation/verification/evidence/bench_1gb.md) — File-based 1 GB encryption tests
- [Entropy Analysis Report](documentation/verification/evidence/entropy_report.md) — NIST SP 800-90B statistical results
- [NIST SP 800-90B Report](documentation/verification/evidence/nist_800_90b_report.md) — Formal NIST validation tooling
- [NIST Test Anomalies](documentation/verification/evidence/nist_test_anomalies.md) — Edge cases and known limitations

### Research & Theory
- [Proof of Concept](documentation/concept/proof_of_concept.md) — Test results and benchmarks
- [Quantum Resistance Analysis](documentation/security/quantum_analysis.md) — Post-quantum security analysis
- [Keyspace Analysis](documentation/concept/keyspace_analysis.md) — Brute-force resistance bounds
- [Seed Extraction](documentation/concept/seed_extraction.md) — Entropy extraction methodology
- [Sun Mass Randomization](documentation/concept/sun_mass_randomization.md) — Initial condition entropy
- [Euler vs Verlet](documentation/concept/Euler_vs_Verlet.md) — Integration method comparison
- [Citations](documentation/citations.md) — Academic references and bibliography

### Integration & Platform
- [rustcrypto Integration Plan](documentation/history/rustcrypto_integration_plan.md) — Roadmap for upstream RustCrypto compatibility
- [NIST PQ Signatures](documentation/security/nist_pq_signatures.md) — ML-DSA-65 and ML-KEM-768 integration
- [Windows DLL Tool Fix](documentation/history/windows_dlltool_fix.md) — Cross-compilation workaround

### Operations


## Academic Context

Kelvin builds on a rich body of research in chaos-based cryptography:

- **Kwong et al. (2025)** — First known n-body chaotic image encryption (seven-dimensional memristor-restricted four-body system)
- **Song et al. (2025)** — CryptoChaos: hybrid chaos-cryptography framework
- **Cang, Kang & Wang (2021)** — Conservative Sprott-A PRNG with finite precision analysis
- **Jawad (2025)** — DUff-skg: chaotic Duffing oscillator for FHE key generation
- **Apple '559 (expired)** — Original patent for chaotic dynamics in cryptography

See [REFERENCES.bib](REFERENCES.bib) for the full bibliography.

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](licence.md) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](licence.md) or http://opensource.org/licenses/MIT)

at your option.

## Contributing

Contributions are welcome! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

**Security issues**: Report via the [SECURITY.md](SECURITY.md) process.

## Formal Verification

The Kelvin cryptosystem is accompanied by a formal verification suite for core components:

- 📚 **Documentation:** [documentation/verification/README.md](documentation/verification/README.md)
- ⚠️ **CI:** the verification workflows are currently disabled (`.github/workflows/*.yml_disabled`); run `docker/run-kani.sh` and `lake build` locally.

The verification hierarchy (L0‑L4) and the security conjectures (C1‑C5; none machine-checked) are described in the linked docs.
