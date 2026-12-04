# C1: Fixed-Point Information Loss

> **Status:** Partial. The per-operation claims (gaps 1 and 4) were withdrawn on
> 2026-11-29 because they are false, and every figure in bits built on them went
> with them. The uniformity claim (gap 2) was withdrawn the same day: its only
> check rejects it. One gap has a machine-checked *related* fact. No entropy
> claim is proved.
> **Gap documents:** `gap1`–`gap7` in this directory
> **Last updated:** 2026-11-29

---

## Motivation

The L1/L2 work verifies that each fixed-point operation produces a
mathematically correct result within a bounded error. Functional equivalence is
**not** sufficient for cryptographic security. C1 tries to quantify
irreversibility: each rounding operation discards state information, so the
forward map should be many-to-one.

The argument below is a *sketch*. It is not a proof, and the current Lean/Kani
artifacts do not establish it.

## State space

$$X = (\mathbb{Z}/2^{128})^{6N}$$

Each of the $6N$ state components is a 128-bit `i128` in raw fixed-point
representation. If every state were reachable and equally likely, the state
space would hold

$$H_{\max} = \log_2 |X| = 6N \times 128 \text{ bits},$$

i.e. $3840$ bits for $N=5$. Reachability and uniformity are **not** established.

## Rounding operations per step

The Verlet integrator evaluates accelerations twice per step
(kick-drift-kick):

```rust
let diff = bodies[j].position - bodies[i].position;  // exact
let dist_sq = diff.length_squared() + softening_sq;  // exact
let dist = dist_sq.sqrt();                           // 1 rounding op
let dist_cubed = dist_sq * dist;                     // exact
let factor = g / dist_cubed;                         // 1 rounding op
```

| Integrator | Ops per pair | Pairs | Total ops | For N=5 |
|------------|--------------|-------|-----------|---------|
| Verlet | $2 \times 2 = 4$ | $N(N-1)/2$ | $2N(N-1)$ | 40 |
| Euler | $1 \times 2 = 2$ | $N(N-1)/2$ | $N(N-1)$ | 20 |

## The withdrawn per-operation loss

The division discards the remainder
$r = (g_{\text{raw}} \cdot 2^{64}) \bmod d^3_{\text{raw}}$. The sketch argued
that this loses at least 1 bit of Shannon entropy ($k_{op} \ge 1$, or $0.98$ in
the ε-version).

**That is false.** With the default `G`, the quotient determines the divisor for
every `dist_cubed` up to `6.0`, so nothing is lost there
(`RoundingLoss.default_g_injective_up_to_six`). Larger divisors do share
quotients, but no bound in bits has been derived for any stated distribution.

## Withdrawn per-step and saturation figures

The sketch continued with

$$k_{\text{step}} = 2N(N-1) \times k_{\text{op}}, \qquad
  L_{\text{total}}(S) = \min(S \cdot k_{\text{step}},\; H_{\max} - \log_2 A),$$

giving 40 bits per step for $N=5$ and saturation at about 96 steps. Both numbers
are **withdrawn**. The `min` formula remains a modelling assumption with no
value for $k_{\text{step}}$.

## Gap status

| # | Gap | File | Status |
|---|-----|------|--------|
| 1 | $k_{op} \ge 1$ bit | [`gap1_kop_shannon_bound.md`](gap1_kop_shannon_bound.md) | **Withdrawn** — false |
| 2 | Uniformity of $d^3$ | [`gap2_uniform_distribution.md`](gap2_uniform_distribution.md) | **Withdrawn** — unsupported |
| 3 | Cumulative loss saturation | [`gap3_saturation_bound.md`](gap3_saturation_bound.md) | **Open** |
| 4 | $\varepsilon$-bound $k_{op} \ge 1-\varepsilon$ | [`gap4_epsilon_bound.md`](gap4_epsilon_bound.md) | **Withdrawn** — false |
| 5 | Rounding error independence (Lemma A3) | [`gap5_error_independence.md`](gap5_error_independence.md) | **Open** — assumption |
| 6 | Hartley vs min-entropy | [`gap6_hartley_min_entropy.md`](gap6_hartley_min_entropy.md) | **Open** |
| 7 | Verlet double-computation | [`gap7_verlet_double_effect.md`](gap7_verlet_double_effect.md) | **Partial** — schedule modelled |

## Kani harnesses (integrated)

Three run under `#[cfg(kani)]` in `kelvin-core/src/fixed_math.rs`, and five more
are included from `proofs/kani/` by `kelvin-core/src/kani_harnesses.rs`:

| Harness | What it checks |
|---------|----------------|
| `verify_c1_preimage_bound` | the 1026 smallest divisors give pairwise distinct quotients |
| `verify_c1_large_divisors_collide` | two divisors $10^{12}$ apart share a quotient |
| `verify_c1_division_remainder` | $0 \le r < \text{den}$ for the real division, 1025 large divisors |
| `verify_information_loss_total` | model loss never exceeds $H_{\max}$ |
| `verify_information_loss_monotone` | model loss is monotone in $S$ |
| `verify_saturation_point` | arithmetic of the model with the withdrawn rate: $96 \times 40 = 3840$ |
| `verify_information_loss_saturating` | capped loss is the cap or the uncapped value |
| `verify_information_loss_cap_boundary` | larger per-step loss saturates no later |

Run with:

```bash
docker compose -f docker/docker-compose.yml run --rm kani --proof verify_c1_division_remainder
```

The harnesses check fixed-point and model arithmetic. They do **not** check an
entropy statement, and the model harnesses do not support the withdrawn rate.

## References

- [`../../../proofs/lean/src/KelvinProofs/FixedPoint.lean`](../../../proofs/lean/src/KelvinProofs/FixedPoint.lean)
- [`RoundingLoss.lean`](../../../proofs/lean/src/KelvinProofs/RoundingLoss.lean)
- [`../../../proofs/lean/src/KelvinProofs/Integrator.lean`](../../../proofs/lean/src/KelvinProofs/Integrator.lean)
- `kelvin-core/src/fixed_math.rs` (`#[cfg(kani)]` module)
- [`../PROOF_INDEX.md`](../PROOF_INDEX.md)

## See also

- [PROOF_INDEX.md](../PROOF_INDEX.md)
- [C1 gap documents](.)
- [Lean proofs](../../../proofs/lean/README.md)

## Work log (from TODO.md)

Moved verbatim from [TODO.md](../../../TODO.md) on 2026-12-04 (Q22); TODO.md keeps the
open items and a one-paragraph status.

### TODO item 4 — C1, entropy accounting

- Done: the placeholder `kelvin-core/src/information_loss.rs` (which returned
  `steps * 1.0`) and its public export were deleted.
- Done (2026-11-29): `RoundingLoss.lean` characterises the collisions of one
  `Div` and one `Mul` with the other operand fixed.
- Done (2026-11-29): the claim that every division loses at least 1 bit (C1
  gaps 1 and 4) is withdrawn, with the 40 bits/step and 96-step figures and the
  C3 and C4 terms built on it. With the default `G` the division is injective
  for `dist_cubed ≤ 6` (distance up to about 1.8 AU).
- Done (2026-11-29): the claim that `dist_cubed` is uniformly distributed (C1
  gap 2) is withdrawn. `tests/information_loss` rejects it (K–S p = 0.000000).
- Done (2026-11-29): C1 gap 5 (independence of rounding errors) is relabelled
  Open, since no measurement supports it.
- Done (2026-12-01): an upper bound on the loss of one division, for every
  distribution of `dist_cubed` on `1 .. U`. Each quotient has at most
  `(U - 1) / m + 1` preimages, `m = ⌊G·2^64 / U⌋` (`divisor_fibre_span`), so the
  min-entropy drops by at most `log2` of that. Default `G`: at most 1 bit up to
  `dist_cubed = 8.0`, under 35 bits up to `2^20`. The step from the count to
  min-entropy is by reading.
- Done (2026-12-01): along a chain of steps that each have one varying input,
  the first monotone, fibre widths multiply, so the min-entropy losses add
  (`fibreWidth_comp`).
- Remaining: a Verlet step is not such a chain. `dx * factor` and the sums over
  bodies take two inputs that both depend on the state, which this does not
  cover. A lower bound (that information *is* lost) is not claimed.
- Done (2026-12-01): **at the level of the whole state, a Verlet step loses
  nothing.** `Integrator.lean` (`unstepR_stepR`, `iterate_stepR_injective`)
  proves that the step as the Rust code rounds it, with the acceleration,
  half-kick and drift as arbitrary functions, has an exact inverse, so any
  number of steps is injective on the full state (positions and velocities of
  every body). The rounding losses inside one operation, bounded above, are
  recovered from the variables the step keeps. They do not aggregate across
  steps: the min-entropy of the full state is preserved exactly. Information can
  only be lost where the state is reduced: the extraction that hashes or
  truncates it. This is the proof of the bit-for-bit Verlet reversal measured
  in item 12.
- Done (2026-12-02): `kelvin-core/tests/verlet_reversal.rs` runs the inverse on
  the real Rust step: `unstep` mirrors `unstepR` (undo kick, drift, kick with the
  same `Fixed` operations) and `unstep(verlet_step(s)) == s` held bit for bit on
  6,000 steps of 300 random 2–5 body configurations, and on 300 more with
  bodies placed within a few raw units of each other or coincident (the
  `dist_cubed` floor). A test on finitely many inputs; the proof is the Lean one.
- Consequence: any claim that the integration itself is one-way, or that
  information loss accumulates with the number of steps, is false for the full
  state. One-wayness has to come from the extraction.
- Done (2026-12-01): an antitone first step on a range (`fibreWidth_comp_anti`).
  `(G / dist_cubed) * mass` with mass at least 1.0 merges no more values of
  `dist_cubed` than the division alone (`force_factor_times_mass_span`).
