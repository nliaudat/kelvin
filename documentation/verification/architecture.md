# Formal Verification — Kelvin Cryptosystem

> **Where am I?** This page defines the system and the proof levels L0 to L4. For the current counts and the claim table see [STATUS.md](STATUS.md); for the index of findings and how to run the tools see [README.md](README.md); all documentation: [../README.md](../README.md).

> **Status (2026-12-04):**
> - **Lean:** 182 theorems machine-checked in `proofs/lean` (`check.sh`;
>   self-contained, no Mathlib; 155 primary + 27 legacy adapters). They cover
>   integer arithmetic, Verlet scheduling and the exact inverse of the rounded
>   Verlet step, pairwise momentum, domain framing, Kaplan–Yorke arithmetic,
>   correctness of a transcription of Floyd cycle detection, which operands one
>   fixed-point operation merges, when the force factor `G / dist_cubed` fits
>   in Q32.64 and that every per-pair term and partial sum of the acceleration
>   fits in `i128` (`QuotientRange.lean`, `TODO.md` item 9), that the Lyapunov
>   `ln` estimate never exceeds `ln` (`LnBound.lean`; `ln` characterised by the
>   Taylor partial sums of `exp`), and the counting behind the C3 statement
>   (`QuantumSearchSpace.lean`; not the quantum bound).
> - **Kani:** 84 harnesses: 69 compiled into `kelvin-core` (8 in
>   `fixed_math.rs`, 56 included from `proofs/kani/`, 5 in `integrator.rs`),
>   12 in `kelvin-kdf` and 3 in `kelvin`. All 84 passed together in one full
>   `--all` run (2026-12-04, `a25a1b3`, Kani 0.68.0,
>   [record](../../proofs/kani/RESULTS_2026-12-04.md)). `proofs/kani/` holds no
>   uncompiled templates. The full-width `verify_dist_cubed_floor_no_overflow`
>   is not listed and has no verdict (`TODO.md` item 9).
> - **Protocol models:** Tamarin and ProVerif (symbolic) for the key schedule
>   and the hybrid key derivation; CryptoVerif (computational) for the key
>   schedule under PRF assumptions, and for the extraction step with SHAKE256
>   as a random oracle and a uniform configuration (conditional; C4 is not
>   proved). Assumptions are listed in `TODO.md`, item 7.
> - **C1–C5:** **none of the 23 security gaps is machine-checked.** Two have a
>   partial arithmetic artifact, three are empirical, fifteen are open and three
>   claims are withdrawn. See
>   [`formal_verification/PROOF_INDEX.md`](PROOF_INDEX.md).
>
> The L0–L4 Kani proofs check code against specification for fixed-point
> arithmetic. The C1–C5 conjectures are empirical arguments and plausibility
> estimates — they are **not** formal security reductions.

## 1. Proof architecture

```
Lean (proofs/lean, zero dependencies)
├── FixedPoint.lean        → raw i128 arithmetic: overflow, div/mod
├── Integrator.lean        → kick-drift-kick scheduling, reversibility
├── Gravity.lean           → pairwise momentum cancellation
├── KeySchedule.lean       → index encoding, conditional uniqueness
├── Entropy.lean           → domain-separated framing
├── PeriodDetection.lean   → Floyd loop invariants
├── FloydCorrectness.lean  → soundness and completeness of find_cycle
├── RoundingLoss.lean      → collisions of one Div or Mul
├── LyapunovLn.lean        → integer parts of the ln estimate
├── LnBound.lean           → the ln estimate never exceeds ln
├── QuantumSearchSpace.lean→ C3 counting and exponent arithmetic
└── QuotientRange.lean     → when G / dist_cubed fits; acceleration sum fits
        │  (link by inspection — not a verified refinement)
        ▼
Rust (kelvin-core/src)
├── fixed_math.rs          → Q32.64 arithmetic (+ 8 #[cfg(kani)] harnesses)
├── body.rs                → Vec3, OrbitalBody
├── integrator.rs          → Verlet, Euler
├── quantum.rs             → placeholder
├── reference.rs           → placeholder
└── period_detection.rs    → Floyd cycle finding (find_cycle)
```

There is **no** verified translation from the Lean model to the Rust code. The
correspondence is by inspection, and the models are deliberately coarse.

### 1.1 Code-level verification

The Kani strategy is described in
[`formal_verification/code_verification.md`](code_verification.md).
84 harnesses run: 8 in `kelvin-core/src/fixed_math.rs`, 56 included from
`proofs/kani/` by `kelvin-core/src/kani_harnesses.rs`, 5 in
`kelvin-core/src/integrator.rs`, 12 in `kelvin-kdf` and 3 in `kelvin`. Run them
with:

```bash
docker compose -f docker/docker-compose.yml run --rm kani --list
docker compose -f docker/docker-compose.yml run --rm kani
```

---

## 2. Executive summary

Kelvin derives a keystream from a deterministic fixed-point n-body simulation
followed by SHAKE256 extraction. The security claim is that this pipeline is a
**quantum-resistant one-way function**. That is a conjecture; it is not proved
here.

The intended chain of reasoning is:

```
C1 (information loss; no bound in bits, see below) → irreversibility argument
  → C2 (λ > 0, Kaplan–Yorke bound) → chaos certification
  → C3 (Ω(2^960) Grover bound over Θ) → quantum search estimate
  → C5 (|Θ₅| ≥ 2^1920) → cardinality estimate
  → C4 (Adv(A) ≤ negl(n) + 2^-960) → distinguishing advantage estimate
```

Every link in that chain is either empirical or open. The C1 figure of at least
40 bits lost per step was **withdrawn** on 2026-11-29: the claim of at least 1
bit per division is false
([C1 gap 1](C1/gap1_kop_shannon_bound.md)).
The C3 and C4 exponents (`2^960`, `2^-960`) are also **withdrawn** for
generated keys (2026-12-04): `keygen` draws keys from a 256-bit seed, so the
search space is at most `2^256` (Lean `keygen_image_le`) and Grover over the
seeds needs `O(2^128)` queries. The precise, conditional C3 statement is in
[C3](C3/readme.md#precise-statement-q17-2026-12-04).

The first link fails as written. At the level of the full state the
integration is **not** irreversible: `Integrator.lean` proves that the rounded
Verlet step has an exact inverse, so no information is lost per step, and
`kelvin-core/tests/verlet_reversal.rs` confirms the inverse on the Rust step
bit for bit. Information can only be lost where the state is reduced, at the
SHAKE256 extraction, so any one-wayness has to come from there
([`THREAT_MODEL.md`](../../THREAT_MODEL.md) §3.1; `TODO.md`, items 4 and 12).

> **Caveat on C4.** The `2⁻⁹⁶⁰` term comes from a Grover search over the
> theoretical configuration space ($2^{1920}$). The reachable keyspace is
> limited by the OS CSPRNG ($2^{256}$), and the Grover oracle may have
> exploitable structure. The effective post-quantum security, bounded by
> SHAKE256's Grover resistance, is **128-bit**. See
> `stream_cipher_security.md` §1.

---

## 3. Proof levels

| Level | What is checked | Where |
|-------|-----------------|-------|
| **L0: Safety** | No overflow for bounded add/sub; no overflow in `compute_accelerations` for validated configurations | [`FixedPoint.lean`](../../proofs/lean/src/KelvinProofs/FixedPoint.lean) + Kani `verify_add_no_overflow`, `verify_sub_no_overflow`, `verify_mul_range`; [`QuotientRange.lean`](../../proofs/lean/src/KelvinProofs/QuotientRange.lean) (`floor_mul_fits`, `accel_component_fits`) + Kani `verify_select_divisor` and narrow cases (`TODO.md` item 9) |
| **L1: Functional eq.** | Division/remainder identities | [`FixedPoint.lean`](../../proofs/lean/src/KelvinProofs/FixedPoint.lean) + Kani `verify_c1_division_remainder` |
| **L2: Composite** | Pairwise momentum cancellation | [`Gravity.lean`](../../proofs/lean/src/KelvinProofs/Gravity.lean) |
| **L3: Pipeline** | Verlet scheduling, domain framing | [`Integrator.lean`](../../proofs/lean/src/KelvinProofs/Integrator.lean), [`Entropy.lean`](../../proofs/lean/src/KelvinProofs/Entropy.lean) |
| **L4: Determinism** | Bit-identical across targets | `tests/kelvin_tests/determinism.rs` |

These are implementation facts, not security proofs.

Empirical estimates and plausibility arguments (not proofs):

| Level | Description | Type |
|-------|-------------|------|
| [C1: Information Loss](C1/readme.md) | Fixed-point rounding and information loss | State level settled: a Verlet step loses nothing (exact inverse, Lean). Per-operation lower bound withdrawn; loss at the extraction open |
| [C2: Lyapunov](C2/readme.md) | Shadow-orbit error budget, Kaplan–Yorke | Chaos-theory estimate |
| [C3: Quantum](C3/readme.md) | Grover bound over $\Theta$ | Quantum-search estimate |
| [C4: Keystream](C4/readme.md) | Extraction, domain separation | Plausibility argument |
| [C5: Config](C5/readme.md) | Validation, estimated cardinality | Counting estimate |

---

## 4. System definition

### 4.1 Q32.64 fixed-point arithmetic

- **Representation:** `x_raw = round(x · 2^64)`, `1.0 = 2^64` raw, stored in `i128`
- **Addition/subtraction:** exact on `i128`
- **Multiplication:** `(a × b)_raw = (a_raw × b_raw) >> 64`
- **Division:** restoring division; bounded ULP error
- **Square root:** binary digit-by-digit; bounded ULP error
- **Physical domain:** positions ∈ [−100, 100] AU, masses ∈ (0, 1] M☉,
  velocities ∈ [−100, 100] AU/yr

### 4.2 Simulation loop

```
simulate(bodies, steps, dt, softening, g):
    for _ in 0..steps {
        verlet_step(bodies, dt, softening, g);
    }
```

- **Total steps:** `config.total_steps` (default 1,000,000)
- **Timestep:** from `DT` (Verlet) or `--euler` timestep
- **Stability monitoring:** `simulate_with_monitoring()` at the KDF layer

### 4.3 Entropy extraction

```
seed_bytes = extract_shake256(
    &shake256_of(state.positions, state.velocities, G, softening)
);
```

SHAKE256 XOF → 2048-byte entropy pool (`kelvin-kdf/src/extractor.rs`).

### 4.4 Key schedule

```
Pool → HKDF-SHA512(domain_sep, pool) → (KEY, NONCE, reseed_counter) → BLAKE3 → new_pool
```

---

## 5. L0: Safety

- **Lean:** `FixedPoint.add_no_overflow`, `sub_no_overflow`,
  `phys_add_fits_i128`, `phys_sub_fits_i128`.
- **Kani:** `verify_add_no_overflow`, `verify_sub_no_overflow`, `verify_mul_range`
  (`kelvin-core/src/fixed_math.rs`).
- **Scope:** physical-domain bounds. Multiplication is checked by Kani, not Lean.
- **Acceleration (2026-12-04, Q11):** far pairs whose separation does not fit
  get no force, and the divisor is chosen so that each pair stays below
  `2^(127-k)` raw with `2^k > n - 1`. Lean `accel_component_fits` proves every
  partial sum fits in `i128` (up to `2^28` bodies) for the divisor the Rust code
  computes; Kani checks `select_divisor` for all inputs below `2^127` and `mul_mag` against
  `Fixed::mul` for one factor below `2^16`. The far-pair detection and the
  full-width `mul_mag` are tested, not proved; the Lean-to-Rust link is by
  reading (`TODO.md` item 9).

## 6. L1: Functional equivalence

- **Lean:** `div_rem_identity`, `rem_bounds`.
- **Kani:** `verify_c1_division_remainder`.
- **Scope:** division/remainder identities. A full error-bound proof for `div`
  and `sqrt` against a real-valued specification does **not** exist.

## 7. L2: Composite correctness

- **Lean:** `Gravity.pair_momentum_cancel`, `accel_zero_mass`.
- **Kani:** `verify_c3_step_damping`, `verify_c3_two_step_dispersion`
  (division-rounding checks).
- **Scope:** pairwise momentum cancellation. Newton's third law in full vector
  form, and the force magnitude, are not formalised.

## 8. L3: Pipeline integrity

- **Lean:** `Integrator.step_fst`, `step_snd`, `step_reversible`,
  `simulate_zero`; `Entropy.domain_separation`;
  `KeySchedule.infoString_injective`.
- **Kani:** the `verify_c1_*` harnesses.
- **Scope:** update scheduling and framing. "Executes the correct number of
  steps" and "uses the correct domain separators" are checked by inspection.

## 9. L4: Determinism

- **18 tests** in `tests/kelvin_tests/determinism.rs`
- Checks bit-identical results across SSE2/AVX/AVX2 for Verlet and Euler.
- Cross-target (2026-12-02, `docker/build-multiarch.sh`): the 18 tests pass on
  x86_64 and, under QEMU, on aarch64, riscv64 and big-endian s390x; the
  golden hash matches on s390x; the Flare and Quantum known-answer tests pass
  on i686 and aarch64. One Rust toolchain; tested, not proved.

---

## 10. C1–C5 gap documentation

See [`formal_verification/PROOF_INDEX.md`](PROOF_INDEX.md)
for the gap-by-gap mapping. Current totals: 0 proved, 2 partial, 3 empirical,
15 open, 3 withdrawn.

| Section | Files | Description |
|---------|-------|-------------|
| **C1: Information Loss** | `formal_verification/C1/readme.md`, `gap{1..7}_*.md` | Information loss (none per Verlet step on the full state) |
| **C2: Lyapunov** | `formal_verification/C2/readme.md`, `gap{1..6}_*.md` | Chaos certification |
| **C3: Quantum Hardness** | `formal_verification/C3/readme.md`, `gap{1..3}_*.md` | Grover search bounds |
| **C4: Keystream** | `formal_verification/C4/readme.md`, `gap{1..3}_*.md` | Indistinguishability |
| **C5: Config Space** | `formal_verification/C5/readme.md`, `gap{1..4}_*.md` | Cardinality estimation |

---

## References

- Benettin, G., Galgani, L., Giorgilli, A., & Strelcyn, J.-M. (1980). "Lyapunov Characteristic Exponents for Smooth Dynamical Systems and for Hamiltonian Systems." *Meccanica*, 15, 9–20.
- Kaplan, J. L., & Yorke, J. A. (1979). "Chaotic behavior of multidimensional difference equations." *Functional Differential Equations and Approximation of Fixed Points*, 204–227.
- Poincaré, H. (1899). *Les Méthodes Nouvelles de la Mécanique Céleste*, Vol. 3.
- Shannon, C. E. (1949). "Communication Theory of Secrecy Systems." *Bell System Technical Journal*, 28(4), 656–715.
- Zalka, C. (1999). "Grover's quantum searching algorithm is optimal." *Phys. Rev. A* 60, 2746.

---

## Building the proofs

```bash
cd proofs/lean
lake build
```

Requires `elan`/`lake` with the toolchain in `lean-toolchain`. No Mathlib.
See [`proofs/lean/README.md`](../../proofs/lean/README.md).

Kani:

```bash
docker compose -f docker/docker-compose.yml build kani
docker compose -f docker/docker-compose.yml run --rm kani
```
