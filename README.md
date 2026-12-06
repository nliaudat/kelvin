# Kelvin — a KDF with an n-body work factor on top of SHAKE256

[![License](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue)](licence.md)
[![Crates.io](https://img.shields.io/crates/v/kelvin.svg)](https://crates.io/crates/kelvin)

> **Research-grade cryptography.** No independent audit and no formal security reduction. Effective security is **128-bit post-quantum via SHAKE256**, nothing more. See the [Compliance Register](COMPLIANCE.md), the [Threat Model](THREAT_MODEL.md) and what the project contributes in the [contribution analysis](documentation/patent/contribution_analysis.md).

> **Project Name:** kelvin — **K**ey derivation from n-body **E**lliptic **L**yapunov **V**ortex **IN**stability
> *A key derivation function whose sequential work factor is a 3D n-body gravitational simulation*

Kelvin is a **deterministic key derivation function with a sequential work factor on top of SHAKE256**, 128-bit post-quantum, with reference stream-cipher modes that consume its output. The work factor is a fixed-point (Q32.64) gravitational n-body simulation: it is a **cost parameter, not a security argument**. The claims C1–C6 are conjectures or observations. The pipeline is the contribution: orbital configuration → n-body simulation → SHAKE256 extraction → HKDF/BLAKE3 key schedule → keystream.

- **The simulation is not one-way.** The rounded Verlet step has an exact inverse on the full state (Lean proof, confirmed bit for bit on the Rust code), so anyone holding the final state can recover the initial one. The *conjecture* is that the **extraction** to SHAKE256 output is one-way. It is not proved.
- **Known plaintext** reveals the keystream of that session. The n-body layer then does not help: the attacker faces SHAKE256 preimage resistance (256-bit classical, 128-bit quantum). The asymmetry protects the **KDF** (brute force over configurations is expensive), not the stream cipher.
- **No wire nonce.** Use one orbital configuration per instance or pass a unique session nonce (`Kelvin::new_with_nonce`, CLI `--nonce`). The same config with the same nonce gives the same keystream: the two-time-pad problem.

![Orbital simulation demo](documentation/concept/demo_video/orbital_demo.gif)

## Quick start

```bash
cargo build --release                      # Rust 1.75+; the simulation is CPU-heavy
cargo run -p kelvin-cli -- keygen --output key.json
cargo run -p kelvin-cli -- encrypt --config key.json --input plain.txt --output cipher.bin
#   prints a session nonce: store it
cargo run -p kelvin-cli -- decrypt --config key.json --input cipher.bin --output out.txt --nonce <nonce>
```

```rust
use kelvin::{Kelvin, OrbitalConfig};

let config = OrbitalConfig::from_json(&std::fs::read_to_string("key.json")?)?;
let nonce = b"deployment-01";                       // unique per deployment
let mut alice = Kelvin::new_with_nonce(config.clone(), nonce)?;   // runs the simulation

let mut buf = b"Hello, Kelvin!".to_vec();
buf.extend_from_slice(&[0u8; 16]);                  // V1 is AEAD: room for the 16-byte tag
alice.encrypt(&mut buf)?;

let mut bob = Kelvin::new_with_nonce(config, nonce)?;
bob.decrypt(&mut buf)?;
assert_eq!(&buf[..buf.len() - 16], b"Hello, Kelvin!");
```

More in the [usage guide](documentation/concept/usage.md). Library crates: `cargo add kelvin`.

## Modes

| Mode | Construction | Auth | Speed (in memory) | Use |
|------|--------------|:----:|:-----------------:|-----|
| **V1** Secure | ChaCha20-Poly1305 AEAD | ✅ | 1,644 MB/s | General purpose |
| **V2** Chaos | per-step SHAKE256 XOR | ✅ | 34 MB/s | Streaming (1 B-step Verlet cap, Euler 100 M) |
| **V3** Photon | batch HKDF→SHAKE256 XOR | ✅ | 542 MB/s | Bulk encryption |
| **H** Quantum | hybrid V3+V2 XOR | ✅ | 512 MB/s | Best all-around |
| Prism, Split, Flare | HKDF→SHAKE256 | ❌ | ~542 MB/s | Key material for homomorphic encryption |

"Quantum" names the V2+V3 hybrid, not a quantum-mechanical property. Throughput: AMD Ryzen 5 5600, 1 GB in-memory buffers; file I/O is disk-bound (~48 MB/s). Setup for 8 bodies takes about 1.1 s (1 M steps) to 12.5 s (10 M steps). Details: [comparative benchmarks](documentation/verification/evidence/bench_comparative.md), [SHAKE256 analysis](documentation/verification/evidence/shake256_benchmark_analysis.md).

## How it works

```
OrbitalConfig (masses, positions, velocities, G, ε)
  → Phase 1  Orbital simulation (Verlet or Euler, Q32.64, stability monitoring)
  → Phase 2  SHAKE256 extraction of the final state → 2048-byte pool (domain-separated per mode)
  → Phase 3  Key schedule (HKDF-SHA512 + BLAKE3), reseeding after every key
  → keystream, XORed with the data (KMAC128 authentication by default)
```

Walkthroughs: [seed extraction](documentation/concept/seed_extraction.md), [mode flowcharts](documentation/concept/mode_flowcharts.md), [Euler vs Verlet](documentation/concept/Euler_vs_Verlet.md), [homomorphic modes](documentation/concept/homomorphic_cryptosystem.md). Novelty and prior art (Kwong et al. 2025 describe n-body chaos for image encryption): [patent reviews](documentation/patent/).

## What is and is not provided

**Provided**
- A SHAKE256 keystream, 128-bit post-quantum if SHAKE256 behaves as a random oracle (instance separation by session nonce); ML-DSA-65 and ML-KEM-768 for identity ([notes](documentation/security/nist_pq_signatures.md)).
- Chaos, as an observation: a positive Lyapunov exponent (λ ≈ 0.7/yr) is measured; the full spectrum is not proved (C2). Chaos adds no security beyond the work factor. V1 keystream is finite (about 28 GiB).
- Deterministic output: pinned-hash tests pass on x86_64, aarch64, riscv64 and s390x, and known-answer tests on i686 (tested, not proved).
- `#![forbid(unsafe_code)]`, zeroization of secrets on drop, integer-only arithmetic.
- Timing: a fixed-vs-random-key dudect run on encrypt/decrypt found no key-dependent timing for ChaCha20-Poly1305, Quantum and Photon decrypt; Photon encrypt was **inconclusive**. A measurement, not a proof ([result](documentation/verification/evidence/constant_time_2026-12-04.md)).
- Randomness checks: NIST SP 800-90B (7.87 bits/byte, IID track) and SP 800-22 on the conditioned output. This is not a certification and does not measure the entropy of the orbital state ([record](documentation/verification/evidence/nist_ea_2026-12-02.md)).

**Not provided**
- A reduction to a standard hard problem. The C1–C6 claims are conjectures or observations; none is proved (partial results in STATUS.md).
- Security beyond SHAKE256's 128-bit post-quantum bound: more simulation steps raise setup cost, not that bound.
- A cure for finite-precision periodicity: SHAKE256 reseeding is deterministic and cannot break a cycle of the orbital simulation ([analysis](documentation/concept/proof_of_concept.md#48-finite-precision-periodicity-analysis-cang-et-al-2021--unsolved-concern)); no period was found within 10^7 steps on four configurations (an observation).
- Perfect forward secrecy (key chaining only), key exchange (the configuration is shared out of band), memory hardness, information-theoretic security.

Full list and assumptions: [SECURITY.md](SECURITY.md), [security assumptions](documentation/security/security_assumptions.md), [stream cipher security](documentation/security/stream_cipher_security.md).

## Verification

The current counts and the claim table are in [**documentation/verification/STATUS.md**](documentation/verification/STATUS.md). In short, 84 Kani harnesses (all passing in one run on 2026-12-04) and 182 Lean theorems check arithmetic, framing, the exact invertibility of the Verlet step, and the absence of `i128` overflow in the acceleration sum. Tamarin, ProVerif and CryptoVerif models cover the key schedule and, conditionally, the extraction step. They do **not** prove the C1–C6 claims: C4 is not proved, C3 is a conditional bound, C5 is open, C6 is an observation.

```bash
docker/run-kani.sh              # Kani harnesses (Docker)
cd proofs/lean && ./check.sh    # Lean suite, no sorry/axiom
python3 documentation/check_docs.py   # links and counts in the docs
```

Index and findings: [documentation/verification/](documentation/verification/README.md); open work: [TODO.md](TODO.md).

## Repository

```
kelvin-core/    fixed-point arithmetic, n-body simulation, extraction
kelvin-kdf/     key schedule, HKDF-SHA512, BLAKE3 reseeding
kelvin-stream/  stream modes        kelvin/  top-level API       kelvin-cli/  CLI
kelvin-ffi/     C bindings          libs/python/kelvin_pyo3/  Python bindings
fuzz/           differential fuzzing    tests/  benches, NIST, C1–C5 experiments
proofs/         Kani harnesses, Lean 4 suite, specs      formal/  protocol models
documentation/  concept, security, verification (+ evidence), patent, history
```

## Documentation

Start at the [documentation map](documentation/README.md): [concept](documentation/concept/), [security](documentation/security/), [verification and evidence](documentation/verification/), [patent](documentation/patent/), [history](documentation/history/). References: [citations](documentation/citations.md), [REFERENCES.bib](REFERENCES.bib).

## License and contributing

Apache-2.0 or MIT, at your option ([licence](licence.md)). Contributions: [CONTRIBUTING.md](CONTRIBUTING.md). Security issues: [SECURITY.md](SECURITY.md).
