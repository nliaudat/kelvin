# C1 Gap 4: Epsilon-Bound `k_op ≥ 1 − ε`

**Status:** Partial. The claim is false as a universal statement: the division
is injective for `dist_cubed ≤ 6` with the default `G`
([gap 1](gap1_kop_shannon_bound.md)).

**Claim:** for the Q32.64 division `q = g / dist_cubed` with softening
$\varepsilon_{\text{soft}} = 10^9$, the per-operation information loss satisfies
$k_{op} \ge 1-\varepsilon \approx 0.98$ bits.

## What is checked

For the map from the divisor to the quotient,

$$x \mapsto \left\lfloor \frac{g_{\text{raw}} \cdot 2^{64}}{x} \right\rfloor,$$

`RoundingLoss.lean` proves that `x (x + 1) ≤ g_raw · 2^64` implies a quotient
shared with no other divisor, and that the divisors sharing a quotient form one
interval. Near `dist_cubed = 8,000,000` that interval holds about
$1.6 \times 10^{12}$ raw values (computed from `divisor_fibre`). The Kani
harness `verify_c1_large_divisors_collide` runs the real division on two
divisors $10^{12}$ apart and checks that the quotients are equal.

An earlier harness, `verify_c1_epsilon_bound`, asserted that at most 8,000,000
inputs share a quotient. It evaluated $\lceil d / 2^{64} \rceil$ without calling
the division. That number counts collisions between *dividends* for a fixed
divisor `d`, not between divisors, and has been removed.

Converting "preimage size ≤ K" into "at least $1-\varepsilon$ bits lost" needs:

1. a distribution over `dist_cubed`;
2. a definition of $k_{op}$ (mutual information? min-entropy loss?);
3. a proof that the quotient and the discarded remainder are conditionally
   independent given the input.

None of the three exists. The number $0.98$ comes from Monte-Carlo
measurement, not from the harness.

## Why the earlier "proof" was removed

An earlier revision quoted a Lean theorem `c1_epsilon_bound` whose final line
was `exact ⟨⟩` — a term that closes no goal — preceded by
`-- Empirical measurement confirms this bound`. It was not in the sources and
could not have compiled.

## What is proved

- `FixedPoint.div_rem_identity`: $a / b \cdot b + a \% b = a$.
- `FixedPoint.rem_bounds`: $0 \le a \% b < b$ for $b > 0$.

## References

- [C1 gap 1](gap1_kop_shannon_bound.md) (ideal case)
- [C1 overview](readme.md)
- [`RoundingLoss.lean`](../../../proofs/lean/src/KelvinProofs/RoundingLoss.lean)
- `kelvin-core/src/fixed_math.rs` (`verify_c1_large_divisors_collide`)
- [PROOF_INDEX.md](../PROOF_INDEX.md)
