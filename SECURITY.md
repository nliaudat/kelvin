# Security Policy

> Last updated 2026-12-04. Status tracking lives in [COMPLIANCE.md](COMPLIANCE.md)
> and [TODO.md](TODO.md);
> full assumption catalog in [documentation/security/security_assumptions.md](documentation/security/security_assumptions.md)
> (7 assumptions); threat model in [THREAT_MODEL.md](THREAT_MODEL.md); what is
> machine-checked in [documentation/verification/README.md](documentation/verification/README.md).
> Latest workspace test run (2026-12-04, on `a25a1b3`, Q11): 543 passed in
> debug and in release builds (earlier: 514 passed, 0 failed, 16 ignored on
> `cb4bf29`, 2026-12-02, `--exclude kelvin-fuzz`). The full `test_all.bat`
> gate was last recorded green on 2026-10-10.

## Supported Versions

Currently, only the latest release line of Kelvin receives security updates.

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |
| < 0.1   | :x:                |

## Reporting a Vulnerability

**EXPERIMENTAL STATUS**: Kelvin is currently in an experimental phase. While we take security seriously, it should not be used for production data. See [THREAT_MODEL.md](THREAT_MODEL.md) for the current threat model and known limitations.

To report a vulnerability, please open a [GitHub Security Advisory](https://github.com/nliaudat/kelvin/security/advisories/new) or email the maintainer directly. We aim to acknowledge receipt within 48 hours and provide a fix timeline within 5 business days.

## Security Assumptions

The security of the Kelvin cryptosystem depends on the following assumptions. Users should understand these before deploying Kelvin in any capacity.

### Assumption 1: SHAKE256 is a secure PRF

The keystream is derived from the orbital state via SHAKE256 (a NIST-standardized XOF). We assume SHAKE256 behaves as a secure pseudorandom function — i.e., its output is computationally indistinguishable from random for any adversary without knowledge of the input state.

- **Standard**: NIST SP 800-185 / FIPS 202
- **Status**: NIST-approved, widely deployed in post-quantum cryptography (Kyber, Dilithium)
- **Model**: CryptoVerif (`formal/cryptoverif/kelvin_extraction*.ocv`, 2026-12-04)
  proves the extracted seed, the first key and a keystream block secret up to
  `2·Pf + 8·qH/|config|`, with SHAKE256 as a random oracle, a uniform
  configuration and `Φ^t` a bijection. The configuration's min-entropy is not
  established for arbitrary configurations (assumption 2), so this does not prove C4
  ([TODO.md](TODO.md), items 2 and 7). For configurations made by `kelvin keygen` only, the
  bound is conditional on SHAKE256 as a random oracle and ChaCha12 as a PRG, and is limited by
  the 256-bit seed (about 2^128 quantum work); see
  [final_statement.md](documentation/verification/C4/final_statement.md) for the statement and what it does not cover.
- **Risk**: A cryptanalytic break of SHAKE256 would compromise all modes (V1, V2, V3, H)

### Assumption 2: The configuration has enough min-entropy (no quantified rate)

The n-body simulation is a cost parameter (sequential work factor); it is a
bijection on the full state, so it neither adds nor removes entropy. It
amplifies small differences in initial conditions (measured Lyapunov
divergence, an observation), and the extractor hashes the resulting state
via SHAKE256. Security therefore rests on the secrecy and min-entropy of the
configuration plus SHAKE256. No proven bits-per-reseed figure is claimed:
the old "≥256 bits of min-entropy per reseed" statement is withdrawn —
C1's rate chain is under re-derivation and the empirical figure measures
local sensitivity, not a rate (see C1/gap1 2026-10-10 notes). What holds:
configurations below the measured chaos horizon are rejected at init.

- **Validation**: Lyapunov time estimation rejects configurations below the entropy threshold
- **Testing**: NIST SP 800-90B health tests check the keystream; the official
  EntropyAssessment tool gives 7.87 bits per byte (IID track) on 10^6 bytes of
  conditioned keystream per mode, like an OS-RNG control
  ([record](documentation/verification/evidence/nist_ea_2026-12-02.md)). This says nothing about the
  min-entropy of the orbital state, which is what this assumption is about.
- **Not a source of one-wayness**: the rounded Verlet step is exactly
  invertible on the full state (Lean `Integrator.lean`, Rust
  `kelvin-core/tests/verlet_reversal.rs`). Chaos does not hide the initial
  state from someone who holds the final state; only the extraction can
  ([THREAT_MODEL.md](THREAT_MODEL.md) §3.1).
- **Risk**: A low-entropy or guessable configuration gives a predictable keystream however many steps run. The Lyapunov check at initialization rejects degenerate (non-chaotic) configurations; it does not measure or raise the configuration's min-entropy.

### Assumption 3: BLAKE3 reseed provides key-derivation chaining (not PFS)

When the key schedule reseeds, the new key is derived from the original seed via BLAKE3. We assume BLAKE3 is a secure PRF, ensuring that compromise of a single session key does not reveal past or future keys *through the schedule*. This is **not** Perfect Forward Secrecy: anyone holding the orbital config can recompute all keys from scratch.

- **Standard**: BLAKE3 (O'Connor, Aumasson, Neves, & Wilcox-O'Hearn, 2021)
- **Status**: Fast, well-analyzed hash function
- **Models**: in Tamarin and ProVerif (symbolic, perfect hash and PRF),
  stealing seed *i* exposes keys *i*, *i*+1, … but never an earlier key or
  seed, and public nonces never give keys (three epochs). CryptoVerif proves,
  for two epochs, that each key stays indistinguishable from random given the
  public nonces and the next seed, assuming HKDF and prefixed BLAKE3 together
  act as one PRF keyed by the seed (a random-oracle-style assumption for
  BLAKE3). The assumptions are listed exactly in [TODO.md](TODO.md), item 7.
  These cover the key schedule only; the extraction step has its own,
  conditional CryptoVerif model (assumption 1).
- **Risk**: A cryptanalytic break of BLAKE3 would compromise schedule chaining guarantees

### Assumption 4: Integer-only arithmetic bounds timing hazards (not a constant-time proof)

The Q32.64 simulation uses integer arithmetic (no floating point in the
core loop), removing the largest cross-platform timing hazard. This is
**not** a constant-time guarantee: the code contains operand-dependent
branches (e.g. sign handling, zero-divisor checks), and no full-pipeline
timing measurement exists. **Exception:** the whole orbital simulation behind
Quantum (H) mode, including its reseed, runs in `f64`
([audit](documentation/security/side_channel_audit_2026-11-29.md), finding 2;
[TODO.md](TODO.md), item 11). Its known-answer test gives the same keystream
on x86_64, i686 and aarch64; x87-only targets are untested.

- **Validation**: dudect-bencher t-test passes (|t| < 5) on 12 primitive-level benches (arithmetic, extract, simulate, schedule — gated in `test_all.bat`)
- **Risk**: A timing leak in the simulation could reveal orbital state information. The `compute_accelerations` function passes independently; `verlet_step` timing variation is under investigation (see [THREAT_MODEL.md](THREAT_MODEL.md)).

## Limitations

### Authentication (on by default for XOR modes)

V1 (ChaCha20Poly1305) is AEAD. V2/V3/H append a KMAC128 tag by default
(`--no-auth` opts out) — a quantum adversary gains only Grover's speedup
(2^128) to forge tags. Running unauthenticated XOR modes accepts
malleability; that is an explicit opt-out, not the default.

The tags bind chunk order and mark the final chunk (format version 2). The V1
library API (`Kelvin`) authenticates each chunk and its order but does not mark
the last one; the CLI does this with a short final chunk.

### Session discipline (config, nonce)

Security requires one (config, nonce) pair per instance: the CLI
generates a fresh nonce at encrypt time and requires it at decrypt time
(see [COMPLIANCE.md](COMPLIANCE.md) §3). Same-nonce reuse reuses
keystream (two-time pad).

### No key encapsulation (KEM)

Kelvin is a symmetric-only cryptosystem. It does not provide public-key encryption or key exchange. To establish a shared secret between two parties, you must use an external KEM (e.g., ML-KEM/FIPS 203, X25519).

- **Mitigation**: ML-KEM-768 / ML-DSA-65 primitives are already integrated via `kelvin-kdf` (`ml-kem`, `ml-dsa` dependencies) for identity flows; there is no separate KEM wrapper around the symmetric modes.
- **Alternative**: `OrbitalKeyPair` derives X25519/Ed25519 key material from orbital state for key derivation use cases — it is not an identity-based key-agreement protocol.

## Disclosure Plan

Security advisories will be published via:

1. GitHub Security Advisories (https://github.com/nliaudat/kelvin/security/advisories)
2. Release notes for patched versions
3. Direct notification to registered downstream package maintainers

We follow a 90-day disclosure timeline: 90 days after a fix is released, we publish full details of the vulnerability.
