# Formal Verification Documentation Index

> **Where am I?** Index of findings and how to run the tools. Current counts and the C1 to C6 table: [STATUS.md](STATUS.md). System definition and proof levels: [architecture.md](architecture.md). All documentation: [../README.md](../README.md).

This directory documents what is and is not formally verified about the Kelvin
cryptosystem.

> **Read this first.** No security claim about the orbital construction
> (C1–C6) is machine-checked. What *is* machine-checked:
> - 182 Lean theorems: arithmetic, scheduling, framing, cycle detection, the
>   behaviour of single fixed-point operations, the exact invertibility of
>   the rounded Verlet step on the full state, that the acceleration sum fits
>   in `i128`, that the Lyapunov `ln` estimate never exceeds `ln` (not the
>   Lyapunov spectrum), and the counting behind C3 (not the quantum bound);
> - 84 Kani harnesses over fixed-point arithmetic, model arithmetic, key
>   derivation inputs, framing, loop invariants and the force-factor and
>   divisor arithmetic of `compute_accelerations`, all 84 passing in one run;
> - symbolic models (Tamarin, ProVerif) of the key schedule and the hybrid key
>   derivation, and computational ones (CryptoVerif): key secrecy of the key
>   schedule for two epochs under stated PRF assumptions, and secrecy of the
>   extracted seed and first key with SHAKE256 as a random oracle and a uniform
>   configuration (conditional; C4 is not proved).
>
> Everything else is empirical, an explicit assumption, or open.

**Last updated:** 2026-12-04

## Status summary

| Category | Gaps | Proved | Partial | Empirical | Open | Withdrawn |
|----------|------|--------|---------|-----------|------|-----------|
| C1 Information loss | 7 | 0 | 1 | 0 | 3 | 3 |
| C2 Lyapunov chaos | 6 | 0 | 0 | 2 | 4 | 0 |
| C3 Quantum hardness | 3 | 0 | 0 | 0 | 3 | 0 |
| C4 Keystream indistinguishability | 3 | 0 | 1 | 0 | 2 | 0 |
| C5 Configuration space | 4 | 0 | 0 | 1 | 3 | 0 |
| **Total** | **23** | **0** | **2** | **3** | **15** | **3** |

- **Proved** — machine-checked artifact establishes the stated claim.
- **Partial** — a strictly weaker related fact is machine-checked.
- **Empirical** — measured or taken from literature, not proved.
- **Open** — no artifact.
- **Withdrawn** — the claim is false or unsupported and is no longer made.

## What Lean checks

182 theorems (155 in these modules, 27 in the entry point and legacy adapters),
with no `sorry`, `admit`, `axiom` or `native_decide`. The modules model the Rust
code; the link between the two is by reading, not a verified refinement.

| Module | Statement |
|--------|-----------|
| [`FixedPoint`](../../proofs/lean/src/KelvinProofs/FixedPoint.lean) | Bounded add/sub cannot overflow `i128`; division and remainder identities |
| [`Integrator`](../../proofs/lean/src/KelvinProofs/Integrator.lean) | Kick-drift-kick schedule and exact reversibility of the model |
| [`Gravity`](../../proofs/lean/src/KelvinProofs/Gravity.lean) | Pairwise momentum cancellation |
| [`KeySchedule`](../../proofs/lean/src/KelvinProofs/KeySchedule.lean) | Distinct indices give distinct info strings |
| [`Entropy`](../../proofs/lean/src/KelvinProofs/Entropy.lean) | Distinct domain tags give distinct framed inputs |
| [`PeriodDetection`](../../proofs/lean/src/KelvinProofs/PeriodDetection.lean) | Floyd loop invariants |
| [`FloydCorrectness`](../../proofs/lean/src/KelvinProofs/FloydCorrectness.lean) | A transcription of `find_cycle` is sound, complete and terminating |
| [`LyapunovLn`](../../proofs/lean/src/KelvinProofs/LyapunovLn.lean) | The integer parts of the Lyapunov `ln` estimate |
| [`LnBound`](../../proofs/lean/src/KelvinProofs/LnBound.lean) | The whole `ln` estimate is at most `ln(ratio)` (Padé ≤ ln, `c ≤ ln 10`, super-additivity); `y ≤ ln x` stated on every Taylor partial sum of `exp y` |
| [`QuantumSearchSpace`](../../proofs/lean/src/KelvinProofs/QuantumSearchSpace.lean) | C3 counting only: a 256-bit seed gives at most `2^256` keys; exponent arithmetic of the query bound. Not the quantum bound |
| [`RoundingLoss`](../../proofs/lean/src/KelvinProofs/RoundingLoss.lean) | Which operands one `Div` or `Mul` merges; how many divisors share a quotient, which caps the min-entropy one division removes; losses along a chain of one-input steps add |
| [`QuotientRange`](../../proofs/lean/src/KelvinProofs/QuotientRange.lean) | When `G / dist_cubed` fits in Q32.64; the `dist_cubed` floor keeps the force factor and its products with the masses in range; with the Q11 divisor every per-pair term and partial sum of the acceleration fits in `i128` (`accel_component_fits`) |

## Latest results (2026-12-04)

| Check | Result |
|-------|--------|
| `proofs/lean/check.sh` | passes, 182 theorems (with `QuantumSearchSpace.lean`, Q17, and the Q11 acceleration-sum theorems), no `sorry`/`admit`/`axiom`/`native_decide` (2026-12-04) |
| Kani, 84 harnesses in `docker/run-kani.sh` | all 84 SUCCESSFUL in one `--all` run on `a25a1b3`, Kani 0.68.0, 70 min, every cover property satisfied ([record](../../proofs/kani/RESULTS_2026-12-04.md); earlier runs: 46 of 46 on `8b19158`, [`RESULTS_2026-12-02.md`](../../proofs/kani/RESULTS_2026-12-02.md), and [`RESULTS_2026-11-25.md`](../../proofs/kani/RESULTS_2026-11-25.md)). Not listed and not counted: the full-width `verify_dist_cubed_floor_no_overflow`, which has no verdict ([`TODO.md`](../../TODO.md), item 9) |
| `docker/build-multiarch.sh` | builds pass on x86_64, aarch64, riscv64, wasm32 and s390x; pinned-hash determinism tests pass on all four executable targets, and the golden hash matches on big-endian s390x ([record](../../proofs/kani/RESULTS_2026-12-02.md)) |
| ProVerif, `formal/proverif/kelvin_{key_schedule,hybrid_keys}.pv` | all secrecy and independence queries true; reachability and state-compromise traces found as expected ([record](../../proofs/kani/RESULTS_2026-12-02.md)) |
| Tamarin, `formal/tamarin/kelvin_{key_schedule,hybrid_keys}.spthy` | verified (5 and 6 lemmas); the controls with a shared label or tag are falsified ([`TODO.md`](../../TODO.md), item 7) |
| CryptoVerif, `formal/cryptoverif/kelvin_key_schedule*.ocv` | key 1 and key 2 secret given the public nonces and the next seed, under assumptions A1–A4 in [`TODO.md`](../../TODO.md), item 7. The key schedule only: C4 is **not** proved |
| CryptoVerif, `formal/cryptoverif/kelvin_extraction*.ocv` | extracted seed, key 1 and a keystream block secret up to `8·qH/\|config\|` (+`2·Pf`), with SHAKE256 as a random oracle, a uniform configuration and a bijective `Φ^t` (assumptions E1–E6, [`TODO.md`](../../TODO.md), item 7); the control with a shared header is not proved. The configuration's entropy is not bounded: C4 is **not** proved |
| Known-answer tests, `docker/build-multiarch.sh --kat` | Flare and Quantum outputs on i686 (native and QEMU) and aarch64 (QEMU) match the pinned x86_64 values ([`TODO.md`](../../TODO.md), items 10 and 11) |
| `kelvin-core/tests/verlet_reversal.rs` | the inverse step of `Integrator.lean` undoes the Rust `verlet_step` bit for bit on 12,000 steps; velocity-flip reversal returns to the start after 10^4 and 10^6 steps (TODO items 4 and 12) |
| `kelvin-kdf/src/lyapunov_ln_tests.rs` | `ln_estimate` equals the `LyapunovLn.lean` closed form bit for bit, and never exceeds an 80-digit `ln` on 574 reference ratios (TODO item 1) |
| NIST SP 800-90B EntropyAssessment, photon / quantum / secure | IID track, 7.865–7.878 bits per byte on 10^6 bytes, same range as an OS-RNG control. Measures the SHAKE256/ChaCha20 output, not the entropy of the orbital state ([record](evidence/nist_ea_2026-12-02.md)) |
| Floyd, `period_observed.rs` (ignored test) | no period within 10^7 steps on four 3-body configurations. An observation, not a proof of a long period ([record](evidence/period_observed_2026-12-02.md)) |

## Findings (2026-11-29)

| Finding | State |
|---------|-------|
| "At least 1 bit lost per division" is false: with the default `G` the division is injective for `dist_cubed ≤ 6` (`RoundingLoss`) | C1 gaps 1 and 4 **withdrawn**, with the figures built on them; gap 2 (uniformity) too, because its test rejects it |
| In very close encounters `G / dist_cubed` does not fit and `Div` keeps the low bits, so the force is wrong (`QuotientRange`; reproduced once in Rust) | **Fixed** by a floor on `dist_cubed` (pull request 93); the floor is proved in the model (`floor_mul_fits`), and `G * mass` is now checked at validation: [`TODO.md`](../../TODO.md), item 9 |
| Even with the floor, the `i128` acceleration sum overflowed in 2 of 300 close-encounter trajectories (debug panic, release wrap); cause: a far pair whose `dist_cubed` wrapped (2026-12-02) | **Fixed** (2026-12-04, Q11): far pairs get no force and the divisor bounds each pair; Lean `accel_component_fits`, Kani `verify_select_divisor`; output identical wherever the former code fit: [`TODO.md`](../../TODO.md), item 9 |
| Flare scheme keys were related by a public value ([audit](../security/side_channel_audit_2026-11-29.md), by reading and one test) | **Fixed**; keys from `generate_fhe_key` changed. Not machine-checked |
| Quantum (H) mode simulates its orbits in `f64`, not only the reseed ([audit](../security/side_channel_audit_2026-11-29.md)) | **Open**; the known-answer test of the x86_64 output passes on i686 and aarch64 (2026-12-02); x87-only targets are untested: [`TODO.md`](../../TODO.md), item 11 |
| A Verlet step loses no information on the full state: the rounded step has an exact inverse (`Integrator.lean`), confirmed on the Rust code (`verlet_reversal.rs`) | **Settled** (2026-12-01/02). The integration is not one-way; any one-wayness must come from the extraction ([`TODO.md`](../../TODO.md), items 4 and 12) |

The side-channel audit measured no timing; no path is shown to be constant-time.

## Where the artifacts are

| Artifact | Location | How to run |
|----------|----------|-----------|
| Lean 4 proofs | [`proofs/lean/`](../../proofs/lean/README.md) | `cd proofs/lean && lake build` |
| Kani harnesses (in-crate) | `kelvin-core/src/fixed_math.rs`, `integrator.rs` (`#[cfg(kani)]`) | `docker compose -f docker/docker-compose.yml run --rm kani` |
| Kani harnesses (included from `proofs/kani/`) | `kelvin-core/src/kani_harnesses.rs` | same; `--list` names all 84 |
| Kani harnesses (`kelvin-kdf`) | `kelvin-kdf/src/schedule.rs`, `extractor.rs`, `lyapunov.rs`, `config.rs` | same |
| Kani harnesses (`kelvin`) | `kelvin/src/authenticated.rs` | same |
| Protocol models (Tamarin, ProVerif, CryptoVerif) | [`docker/formal/`](../../docker/formal/README.md), [`formal/`](../../formal/README.md) | `docker compose -f docker/docker-compose.formal.yml run --rm proverif ...` |

## Quick links

| Document | Description |
|----------|-------------|
| [`PROOF_INDEX.md`](PROOF_INDEX.md) | Gap-by-gap mapping to artifacts |
| [`HARNESS_REVIEW.md`](HARNESS_REVIEW.md) | What each of the 49 harnesses run before the 27 former templates were added actually constrains |
| [`architecture.md`](architecture.md) | Architecture and threat model |
| [`code_verification.md`](code_verification.md) | Dynamic error-bound strategy |

---

## C1: Information Loss (7 gaps)

**Location:** [`C1/`](C1/readme.md)

Irreversibility of fixed-point rounding.

| Gap | Claim | Status |
|-----|-------|--------|
| [`C1/gap1_kop_shannon_bound.md`](C1/gap1_kop_shannon_bound.md) | $k_{op} \ge 1$ bit per division | **Withdrawn** — false (`RoundingLoss.lean`) |
| [`C1/gap2_uniform_distribution.md`](C1/gap2_uniform_distribution.md) | Uniformity of $d^3$ | **Withdrawn** — unsupported (K–S test rejects it) |
| [`C1/gap3_saturation_bound.md`](C1/gap3_saturation_bound.md) | Cumulative loss saturates | **Open** |
| [`C1/gap4_epsilon_bound.md`](C1/gap4_epsilon_bound.md) | $k_{op} \ge 1-\varepsilon$ | **Withdrawn** — false (`RoundingLoss.lean`) |
| [`C1/gap5_error_independence.md`](C1/gap5_error_independence.md) | Error independence (Lemma A3) | **Open** — assumption |
| [`C1/gap6_hartley_min_entropy.md`](C1/gap6_hartley_min_entropy.md) | Hartley vs min-entropy | **Open** |
| [`C1/gap7_verlet_double_effect.md`](C1/gap7_verlet_double_effect.md) | Verlet double computation | **Partial** — `Integrator.lean` proves the two-kick schedule |

**Lean modules:** [`FixedPoint.lean`](../../proofs/lean/src/KelvinProofs/FixedPoint.lean),
[`Integrator.lean`](../../proofs/lean/src/KelvinProofs/Integrator.lean)

---

## C2: Lyapunov Chaos Certification (6 gaps)

**Location:** [`C2/`](C2/readme.md)

| Gap | Claim | Status |
|-----|-------|--------|
| [`C2/gap1_discrete_lyapunov_bound.md`](C2/gap1_discrete_lyapunov_bound.md) | Discrete Lyapunov error bound | **Open** |
| [`C2/gap2_positive_lambda_certification.md`](C2/gap2_positive_lambda_certification.md) | Positive $\lambda$ lower bound | **Empirical** ($\lambda \approx 0.7\,\text{yr}^{-1}$) |
| [`C2/gap3_q3264_lyapunov_spectrum.md`](C2/gap3_q3264_lyapunov_spectrum.md) | Full spectrum in Q32.64 | **Empirical** |
| [`C2/gap4_kaplan_yorke_entropy.md`](C2/gap4_kaplan_yorke_entropy.md) | Kaplan–Yorke entropy bound | **Open** |
| [`C2/gap5_shadow_orbit_bias.md`](C2/gap5_shadow_orbit_bias.md) | Shadow-orbit bias constant | **Open** |
| [`C2/gap6_lipschitz_lambda.md`](C2/gap6_lipschitz_lambda.md) | Lipschitz constant of $\lambda$ | **Open** |

The former template `proofs/kani/lyapunov_proofs.rs` (deleted 2026-12-02, see TODO.md "Cleanup") was deleted in Q4
(2026-12-02; see "Former Kani templates" below).

---

## C3: Quantum Hardness (3 gaps)

**Location:** [`C3/`](C3/readme.md)

| Gap | Claim | Status |
|-----|-------|--------|
| [`C3/gap1_ambainis_adversary.md`](C3/gap1_ambainis_adversary.md) | Ambainis adversary method | **Open** |
| [`C3/gap2_quantum_query_lower_bound.md`](C3/gap2_quantum_query_lower_bound.md) | $\Omega(2^{S k/2})$ lower bound | **Open** |
| [`C3/gap3_c1_c3_link.md`](C3/gap3_c1_c3_link.md) | Link $k$ to the C1 $\varepsilon$-bound | **Open** |

Precise statement (2026-12-04, Q17, [C3 overview](C3/readme.md#precise-statement-q17-2026-12-04)):
a quantum query bound in the random-oracle model, over the seeds `keygen`
actually draws from (at most `2^256`), so `Θ(2^128)` queries, not
`Ω(2^960)`. It is neither integer arithmetic nor statistical; Lean
(`QuantumSearchSpace.lean`) checks only the counting and the exponent
arithmetic. The bound itself stays open.

The Grover/Ambainis argument is prose. It depends on Grover optimality (Zalka
1999) and the configuration-space size, neither of which is formalised.

---

## C4: Keystream Indistinguishability (3 gaps)

**Location:** [`C4/`](C4/readme.md)

| Gap | Claim | Status |
|-----|-------|--------|
| [`C4/gap1_game_based_reduction.md`](C4/gap1_game_based_reduction.md) | Game-based reduction | **Open** |
| [`C4/gap2_domain_separation_all_modes.md`](C4/gap2_domain_separation_all_modes.md) | Domain separation across 6 modes | **Partial** — framing injectivity proved; XOF separation conditional |
| [`C4/gap3_advantage_bound.md`](C4/gap3_advantage_bound.md) | Advantage bound | **Open** |

**Lean module:** [`Entropy.lean`](../../proofs/lean/src/KelvinProofs/Entropy.lean)

---

## C5: Configuration Space Cardinality (4 gaps)

**Location:** [`C5/`](C5/readme.md)

| Gap | Claim | Status |
|-----|-------|--------|
| [`C5/gap1_cardinality_bound.md`](C5/gap1_cardinality_bound.md) | $|\Theta_5| \ge 2^{1920}$ | **Open** |
| [`C5/gap2_min_entropy.md`](C5/gap2_min_entropy.md) | $H_{\min} \ge 1800$ bits | **Open** |
| [`C5/gap3_stability_reduction.md`](C5/gap3_stability_reduction.md) | Stability reduction ≈ 1 | **Empirical** |
| [`C5/gap4_symbolic_kani_config.md`](C5/gap4_symbolic_kani_config.md) | Symbolic Kani config | **Open** |

---

## Building

### Lean

```bash
cd proofs/lean
lake build
```

No Mathlib required. See [`proofs/lean/README.md`](../../proofs/lean/README.md).

To run the CI-style check (build + reject `sorry`/`admit`/`axiom` +
`native_decide` + count theorems):

```bash
cd proofs/lean
./check.sh                 # or: powershell -ExecutionPolicy Bypass -File .\check.ps1
```

### Kani

```bash
docker compose -f docker/docker-compose.yml build kani
docker compose -f docker/docker-compose.yml run --rm kani --list
docker compose -f docker/docker-compose.yml run --rm kani --proof verify_add_no_overflow
docker compose -f docker/docker-compose.yml run --rm kani
```

---

## License

Apache License, Version 2.0 or MIT at your option.

## Former Kani templates (2026-12-02)

The 14 uncompiled files in `proofs/kani/` were each compiled in and every
harness run alone with `cargo kani --harness` (Kani 0.68.0, 900 s limit): 53
harnesses, 27 verified. Those 27 are in `acceleration_proofs.rs`,
`fixed_equivalence.rs`, `integrator_proofs.rs` and `vec3_proofs.rs` and run with
the rest. Deleted, with reasons (details in `TODO.md`, "Cleanup"): harnesses
whose specification was wrong (single body "no change", energy sign, zero or
negative mass, Padé at 1), harnesses that did not finish in 900 s
(multiplication commutativity, `Div` inverse, `sqrt` inverse, dot and cross
products, action-reaction), vacuous ones (assertions on constants, a concrete
input), and files written against an older API or with no harness.
The 27 were first verified one at a time; all of them passed in the full
84-harness `--all` run of 2026-12-04.
