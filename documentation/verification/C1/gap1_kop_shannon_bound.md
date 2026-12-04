# C1 Gap 1: Per-Operation Information Loss `k_op ≥ 1` Bit

**Status:** Withdrawn (2026-11-29). The claim is false.

**Withdrawn claim:** each Q32.64 division `q = g / dist_cubed` discards at least
1 bit of Shannon entropy.

## Why it was withdrawn

`RoundingLoss.default_g_injective_up_to_six` proves that with the default `G`,
distinct values of `dist_cubed` up to `6.0` (distance up to about 1.8 AU) give
distinct quotients. For any distribution supported on that range, `q`
determines `d^3` and therefore `r`, so $H(r \mid q) = 0$.

## What is withdrawn with it

- the per-step figure $k_{\text{step}} = 2N(N-1)\,k_{op} \ge 40$ bits for
  $N=5$, and the weaker $k_{\text{step}} \ge N-1$ of
  [gap 5](gap5_error_independence.md);
- the saturation horizon of about 96 steps
  ([gap 3](gap3_saturation_bound.md));
- the link to the C3 exponent ([C3 gap 3](../C3/gap3_c1_c3_link.md)) and the
  term $2^{-S k / 2}$ of the C4 advantage bound
  ([C4 gap 3](../C4/gap3_advantage_bound.md)).

No replacement figure is claimed.

## The argument that was made

For the division

$$q_{\text{raw}} = \left\lfloor \frac{g_{\text{raw}} \cdot 2^{64}}
  {d^3_{\text{raw}}} \right\rfloor,$$

the remainder $r = (g_{\text{raw}} \cdot 2^{64}) \bmod d^3_{\text{raw}}$ is
discarded. The claim was that

$$k_{op} = I(d^3;\, r \mid q) = H(r \mid q) \ge 1 \text{ bit}.$$

Its support was two identities about `Int` division in `FixedPoint.lean`:

```lean
theorem div_rem_identity (a b : Int) : a / b * b + a % b = a
theorem rem_bounds (a b : Int) (hb : 0 < b) : 0 ≤ a % b ∧ a % b < b
```

They do not mention entropy, a distribution or independence. Discarding a
remainder loses nothing when the quotient already determines it.

## What can still be said

Above `dist_cubed = 6` some divisors do share quotients (`divisor_fibre` gives
the exact interval). A new bound could be stated for a distribution that puts
enough weight there. It would need that distribution, a definition of the loss,
and a proof. None exists.

The Kani harness `verify_c1_division_remainder` checks that the real division
returns the floor quotient on a window of 1025 large divisors. It does not check
entropy.

## References

- [C1 overview](readme.md)
- [`RoundingLoss.lean`](../../../proofs/lean/src/KelvinProofs/RoundingLoss.lean)
- [C1 gap 2](gap2_uniform_distribution.md) — uniformity (withdrawn)
- [C1 gap 4](gap4_epsilon_bound.md) — ε-version (withdrawn)
- [`../../../proofs/lean/src/KelvinProofs/FixedPoint.lean`](../../../proofs/lean/src/KelvinProofs/FixedPoint.lean)
- [PROOF_INDEX.md](../PROOF_INDEX.md)
