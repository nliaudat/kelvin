# Kelvin Stream Cipher Security: Security Analysis and Assumptions

**Status:** Living document (corrected as needed; see git history)
**Date:** 2026-10-10
**Author:** Kelvin Project

---

## 1. Executive Claim

Kelvin's XOR-based modes (Chaos V2, Photon V3, Quantum H, Prism, Split, Flare) produce a stream cipher keystream from SHAKE256. **Under the assumption that SHAKE256 behaves as a PRF / random oracle**, and that the configuration is secret with enough min-entropy, the keystream is computationally indistinguishable from random, with 128-bit post-quantum security. Kelvin is a KDF with a sequential work factor on top of SHAKE256: the n-body simulation is a **cost parameter**, not a security argument. The rounded Verlet step is exactly invertible, so the integrator is not one-way, and no claim is made that a classical or quantum adversary cannot shortcut it.


### Important Caveats

This document describes security properties under specific assumptions. Unlike standard cryptosystems (AES, ChaCha20), Kelvin's security model has **no formal reduction to a known hard problem** (lattice, discrete log, factoring, or similar). The claims C1–C6 are conjectures or observations — not formal security reductions; the only security anchor is SHAKE256. The system's effective post-quantum security is bounded by SHAKE256's Grover resistance: **128 bits**.

---

## 2. Why This Is a Stream Cipher (Not an OTP)

Per the [Wikipedia article on one-time pads](https://en.wikipedia.org/wiki/One-time_pad), a true OTP requires four conditions:

> 1. **The key must be at least as long as the plaintext.**
> 2. **The key must be truly random.**
> 3. **The key must never be reused in whole or in part.**
> 4. **The key must be kept completely secret by the communicating parties.**

Kelvin satisfies conditions 1, 3, and 4 — but **not** condition 2. The keystream is produced deterministically from the orbital configuration via SHAKE256, making it computationally indistinguishable from random rather than information-theoretically random. This is the definition of a stream cipher, not a true OTP.

### How Kelvin Compares to Each Condition

| # | OTP Condition | Kelvin's Approach | Status |
|---|---------------|-------------------|--------|
| 1 | **Key ≥ plaintext** | SHAKE256 XOF produces keystream on demand — the key is always exactly as long as the plaintext. V2 (Chaos) mode is bounded by the 1B-step safety cap; V3/H modes have practical limits (key schedule exhaustion) but can be configured for any file size within budget. | ✅ **Satisfied** |
| 2 | **Key must be truly random** | SHAKE256 is a NIST-standardized XOF; its sponge is indifferentiable from a random oracle in the random-permutation model. Assuming SHAKE256 behaves as one, the keystream is computationally indistinguishable from true randomness. The n-body simulation is deterministic and adds no entropy: all entropy comes from the configuration. | ⚠️ **Computationally random** (not information-theoretically random, but indistinguishable by any known polynomial-time adversary) |
| 3 | **Key must never be reused** | Key schedule reseeding plus session nonces separate instances: same config + distinct nonces = independent keystreams. Reusing a (config, nonce) pair reuses keystream (two-time pad) — prevented by caller discipline (CLI generates a fresh nonce by default), not by the schedule alone. | ✅ **Satisfied** (enforced by defaults + documented rule) |
| 4 | **Key must be kept secret** | The orbital configuration (~2 KB) is the shared secret. It must be protected like any symmetric key. The simulation and extraction are deterministic — anyone with the config can reproduce the keystream. | ✅ **Satisfied** (standard key hygiene) |

### The Honest Qualification

Condition 2 is where Kelvin differs from a true information-theoretic OTP. A classical paper OTP uses physical randomness (e.g., radioactive decay, atmospheric noise) that is **truly random** in the information-theoretic sense. Kelvin's keystream is **computationally indistinguishable from random** via SHAKE256 — but it is not information-theoretically random. No practical cryptosystem is.

> **C4 note**: Keystream indistinguishability is bounded by SHAKE256's computational security (negl(n)). The `2⁻⁹⁶⁰` term in the original estimate derives from the config space counting argument (C5), which is an estimate, not a formal security reduction; it is withdrawn for generated keys (≤256-bit seed). C4 is conditional and not proved in general.

In practice, this distinction is irrelevant for any real adversary:
- Distinguishing SHAKE256 output from random requires breaking the Keccak sponge — a problem with no known solution better than brute force (2^256 preimage resistance, 2^128 quantum).
- A quantum computer gains only Grover's speedup (2^128).
- The n-body simulation is an invertible deterministic map that makes each guess of the configuration expensive (a work factor); it is not a one-way function.
- The representable configuration space is large (~2¹⁹²⁰), but generated keys come from a ≤256-bit CSPRNG seed, so a generated key has at most 2²⁵⁶ candidates (Θ(2¹²⁸) quantum queries, C3 as restated on 2026-12-04; the old Ω(2⁹⁶⁰) figure is withdrawn). None of this raises the 128-bit SHAKE256 bound.

**Bottom line**: Kelvin is a computational stream cipher providing 256-bit classical / 128-bit post-quantum security, backed by SHAKE256 (NIST FIPS 202), with the n-body simulation as a sequential work factor in the key derivation.

---

## 3. The Four Pillars of Kelvin's Security

| Pillar | Description | Rationale / Status |
|--------|-------------|--------------------|
| **Pillar 1: Sequential work factor (not irreversibility)** | Each guess of the configuration costs one full n-body simulation. Recovering initial conditions from the final state is **easy**: the rounded Verlet step is exactly invertible (Lean `Integrator.lean`, `kelvin-core/tests/verlet_reversal.rs`). The protection comes from never exposing the state, only SHAKE256 output. | Withdrawn as a hardness assumption (2026-12-04, option A). Poincaré non-integrability is not a hardness result for the discretised map. Lyapunov exponent λ ≈ 0.7/yr is an observation of the chaotic regime (C2), not a security property. |
| **Pillar 2: Deterministic Extraction** | SHAKE256 is a NIST-standardized extendable-output function (XOF) with no known preimage attack better than brute force. | NIST FIPS 202; 2048-byte entropy pool = 2^16384 search space |
| **Pillar 3: One-Way Key Schedule** | HKDF-SHA512 + BLAKE3 reseeding ensures key derivation chaining (labeled "forward secrecy") — compromising the current keystream reveals neither past nor future keys. This is NOT Perfect Forward Secrecy: if the orbital config is compromised, all past and future keys can be recomputed. True PFS would require ephemeral key material. | HKDF RFC 5869; BLAKE3 security proof |
| **Pillar 4: Quantum Resistance** | No known quantum attack on SHAKE256 beyond Grover's square-root reduction. The simulation only makes each Grover oracle call more expensive; its quantum cost has not been studied and nothing is claimed from it. | Grover's → 128-bit effective security; Shor's algorithm does not apply |

---

## 4. Attack Vector Analysis

| Attack | Effort Required | Feasibility | Why |
|--------|----------------|-------------|-----|
| **Brute-force orbital config** | ≤ 2²⁵⁶ simulations for generated keys (≤256-bit seed); ~2¹⁹²⁰ representable | ❌ Infeasible | Each guess costs one simulation (work factor); effective security bounded by SHAKE256's 128-bit quantum resistance |
| **Shortcut simulation (classical)** | Unknown — not studied | ⚠️ Only lowers the work factor | No closed form for the continuous problem (Poincaré, 1899) says nothing about the discretised integer map; a shortcut would make guesses cheaper, not break SHAKE256 |
| **Shortcut simulation (quantum)** | Unknown — not studied | ⚠️ Only lowers the work factor | No security is claimed from the simulation's quantum cost |
| **Invert the integrator from a leaked state** | One backward run | ✅ Trivial | The Verlet step is exactly invertible: a leaked full state at any step gives the configuration |
| **Invert SHAKE256 (Grover's)** | 2^128 | ❌ Infeasible | Standard NIST PQC security margin |
| **Invert SHAKE256 (classical preimage)** | 2^256 | ❌ Infeasible | 256-bit preimage resistance (SHAKE256 capacity) |
| **Nonce reuse / IV collision** | N/A | ⚠️ **Guarded by session nonces** | Same config + distinct nonces (`--nonce`, `new_with_nonce`) give independent keystreams; reusing a config *with the same nonce* still reuses keystream — users must enforce unique nonce per deployment |
| **Malleability (bit-flip)** | Trivial | ⚠️ Defeated by default-on KMAC128 (`--no-auth` opts out) | XOR is malleable; KMAC128 (NIST SP 800-185) defeats this |
| **Key reuse across messages** | Catastrophic | ❌ Prevented by (config, nonce) discipline + schedule | Same-pair reuse reuses keystream; distinct nonces isolate instances; schedule reseeds within an instance |
| **Reverse engineer keystream from ciphertext** | Requires known plaintext | ⚠️ Bypasses n-body layer — reduces to SHAKE256 preimage (128-bit quantum) | Keystream = ciphertext ⊕ known plaintext; attacker attacks SHAKE256 directly, n-body simulation provides zero additional protection |
| **Grover's on ChaCha20 (V1 only)** | 2^128 | ❌ Infeasible | V1 uses ChaCha20; all other modes use SHAKE256 directly |

---

## 5. Formal Security Argument

### 5.1 Shannon Perfect Secrecy

Shannon (1949) proved that a cipher achieves **perfect secrecy** if and only if:

```
H(Plaintext) = H(Plaintext | Ciphertext)
```

This holds when the keystream is truly random and never reused. Kelvin's keystream is **computationally indistinguishable from random** via:

1. **SHAKE256's sponge construction** — the Keccak sponge construction (which underlies SHAKE256) has been proven indifferentiable from a random oracle in the random permutation model (Bertoni et al., 2013). No polynomial-time adversary can distinguish SHAKE256 output from a truly random string of the same length.
2. **A secret, high-entropy configuration** — the n-body simulation is a bijection on the full state, so it neither adds nor removes entropy; it is a cost parameter. Its sensitivity to initial conditions (Lyapunov exponent λ ≈ 0.7/yr, an observation) makes nearby configurations end far apart, but the final state is not "decorrelated" from the configuration: it determines it.
3. **Domain-separated hashing** — each mode (Chaos, Photon, Quantum, Prism, Split, Flare) uses a unique domain separator, preventing cross-mode keystream collisions.

### 5.2 Computational Security

For any polynomial-time adversary **A**:

```
|Pr[A(Kelvin_keystream) = 1] - Pr[A(random) = 1]| ≤ negl(λ)
```

where λ is the security parameter (256-bit classical, 128-bit quantum). This means the ciphertext reveals **nothing** about the plaintext unless **A** can distinguish SHAKE256 output from random — a problem with no known solution better than brute force.

### 5.3 The Work-Factor Conjecture (no-shortcut)

The continuous n-body problem (N ≥ 3) is **non-integrable** (Poincaré, 1899). The working conjecture (not proved) is:

- There is no known shortcut for the discretised Q32.64 map: computing the state at step S takes S sequential steps.
- If so, an attacker cannot "skip ahead" — they pay the same simulation cost per guess as the legitimate party.

Poincaré's theorem is about the continuous system; it is not a proof of this conjecture for the integer map. A shortcut would only lower the work factor; the 128-bit bound from SHAKE256 does not depend on it.

> ⚠️ **Important caveat**: Even the conjecture says nothing about recovering the configuration from a state: that is trivial, the step is exactly invertible. It does **not** prove they cannot recover those initial conditions from observed output by other means (e.g., SHAKE256 preimage attacks, statistical analysis, or mathematical properties of the fixed-point arithmetic). The security of the KDF layer rests on the **unproven assumption** that recovering the orbital configuration from the SHAKE256-extracted keystream is computationally infeasible — not on a formal reduction to a known hard problem.

This is fundamentally different from algebraic cryptosystems (RSA, ECC, lattice-based) where the security rests on a specific hard problem (factoring, discrete log, LWE) that could theoretically be solved by a future algorithm. Kelvin's security does **not** rest on the hardness of inverting the simulation (inverting it is easy). It rests on SHAKE256 (NIST-standardized, well-analyzed) and on the secrecy and min-entropy of the configuration; the simulation adds a sequential cost per guess.

---

## 6. Comparison with Classical OTP

| Property | Classical OTP (paper pad) | Kelvin Stream Cipher |
|----------|---------------------------|----------------------|
| **Key source** | True physical randomness (e.g., radioactive decay) | SHAKE256 XOF of the state of a deterministic n-body simulation of a secret configuration |
| **Key distribution** | Same-length pad must be pre-shared (impractical for large data) | Compact orbital config (~2 KB) shared once, plus a public per-deployment nonce; keystream bounded by step caps and schedule budget |
| **Key reuse risk** | Catastrophic — two-time pad is trivially breakable | Same-(config, nonce) reuse reuses keystream; distinct nonces isolate instances (CLI default) |
| **Randomness quality** | Requires perfect physical RNG | SHAKE256 output; entropy comes only from the configuration (the deterministic simulation adds none) |
| **Quantum resistance** | Perfect (no mathematical structure) | 128-bit quantum security (Grover's bound on SHAKE256) |
| **Practicality** | Impractical for data > pad length | ~1.6 GB/s (V1) / ~0.5 GB/s (V3/H) in-memory throughput (see `bench_1gb.md`); V2/H keystream bounded by 1B-step cap |
| **Authentication** | None (XOR is malleable) | KMAC128 on by default (`--no-auth` opts out) |

---

## 7. Why This Stream Cipher Is Structurally Novel

Critics may compare Kelvin's modes to stream ciphers like ChaCha20 or AES-CTR. While the XOR-based encryption is structurally similar, Kelvin differs in several important ways:

| Aspect | Traditional Stream Cipher (e.g., ChaCha20) | Kelvin Stream Cipher Modes |
|--------|---------------------------------------------|----------------------------|
| **Nonce/IV** | Required — nonce reuse is catastrophic | **Session nonce** — reuse with the same nonce is catastrophic; distinct nonces isolate instances (`--nonce`, `new_with_nonce`) |
| **Key schedule** | Fixed key stretched via PRF | SHAKE256 pool with HKDF/BLAKE3 key chaining (not PFS) |
| **Entropy source** | Single seed → deterministic PRF | Single secret configuration → deterministic simulation → SHAKE256; V2/H reseeds from later states of the same deterministic orbit (no fresh entropy) |
| **Quantum resistance** | 128-bit (Grover on 256-bit key) | 128-bit (Grover on SHAKE256) — same bound |
| **Algebraic structure** | ARX construction (add-rotate-xor) | XOR + hash-based extraction (note: this property is common to all symmetric stream ciphers, not unique to Kelvin) |

Kelvin's stream cipher modes are **structurally different** from traditional stream ciphers: they use session nonces rather than wire nonces (same reuse rule, different transport), and a sequential n-body work factor before extraction. Their entropy is that of the configuration; reseeding from later orbital states adds none.

---

## 8. Summary: The Security Claim

> Kelvin is a KDF with a sequential work factor on top of SHAKE256. If SHAKE256 behaves as a random oracle and the configuration is secret with enough min-entropy, the keystream is computationally indistinguishable from random: 256-bit classical preimage resistance, 128-bit post-quantum (Grover). The n-body simulation multiplies the cost of each guess of the configuration; it is invertible, not one-way, and no claim is made that it cannot be shortcut.

> **Known attacks reduce to brute force over the configuration (≤ 2²⁵⁶ for generated keys, each guess one simulation) or to SHAKE256.** This is a statement about known attacks, not a proof.

### Key Takeaways

| Question | Answer |
|----------|--------|
| Is this a true information-theoretic OTP? | **No** — the keystream is computationally, not physically, random. It is a stream cipher, not an OTP. |
| Is there a formal security reduction? | **No** — C1–C6 are conjectures or observations, not formal reductions. |
| Is it quantum-resistant? | **128-bit effective, from SHAKE256 alone** (Grover). Nothing is claimed from the simulation's quantum cost. |
| Can the keystream be distinguished from random? | Not by any known polynomial-time adversary, assuming SHAKE256 behaves as a random oracle (the sponge is indifferentiable from one in the random-permutation model). |
| What anchors the security? | **SHAKE256** — the n-body simulation adds computational cost for key derivation, but the cipher's security is bounded by SHAKE256's resistance (256-bit classical, 128-bit quantum). |
| What's the weakest link? | The orbital configuration itself — if an attacker learns the config, they can reproduce the keystream. Protect it like any symmetric key. |
| What about known plaintext? | Standard stream cipher property: known plaintext reveals keystream for that session. The attacker then faces SHAKE256 preimage resistance (256-bit classical) to recover the config — the n-body layer is bypassed. |
| What about malleability? | XOR is malleable — KMAC128 authentication is on by default (opt out with `--no-auth`). |

---

## 9. References

- Shannon, C. E. (1949). "Communication Theory of Secrecy Systems." *Bell System Technical Journal*, 28(4), 656–715.
- Bertoni, G., Daemen, J., Peeters, M., & Van Assche, G. (2013). "Keccak." *EUROCRYPT 2013*, 313–314.
- Krawczyk, H., & Eronen, P. (2010). "HMAC-based Extract-and-Expand Key Derivation Function (HKDF)." RFC 5869.
- Poincaré, H. (1899). *Les Méthodes Nouvelles de la Mécanique Céleste*, Vol. 3.
- NIST FIPS 202 (2015). "SHA-3 Standard: Permutation-Based Hash and Extendable-Output Functions."
- NIST FIPS 203 (2024). "Module-Lattice-Based Key-Encapsulation Mechanism Standard (ML-KEM)."
- NIST FIPS 204 (2024). "Module-Lattice-Based Digital Signature Standard (ML-DSA)."
- O'Connor, J., Aumasson, J. P., Neves, S., & Wilcox-O'Hearn, Z. (2021). "BLAKE3: one function, fast everywhere." *USENIX Security 2021*.
- NIST SP 800-185 (2016). "SHA-3 Derived Functions: cSHAKE, KMAC, TupleHash, and ParallelHash."