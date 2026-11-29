# C1 Gap 4: Epsilon-Bound `k_op ≥ 1 − ε`

**Status:** Withdrawn (2026-11-29). The claim is false: the division is
injective for `dist_cubed ≤ 6` with the default `G`
([gap 1](gap1_kop_shannon_bound.md), which lists what is withdrawn with it).

**Withdrawn claim:** for the Q32.64 division `q = g / dist_cubed` with softening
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

## Where the figure 0.98 came from

No measurement produced it. It is $1 - 1/\log_2(\text{MAX}/\text{MIN})$, a formula
in the two ends of the range. `tests/information_loss/` evaluated a variant of it
from a constant ($1 - 1/36$) and printed it next to its measurements; it no
longer does.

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
