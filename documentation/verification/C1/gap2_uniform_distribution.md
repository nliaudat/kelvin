# C1 Gap 2: Uniformity of `dist_cubed`

**Status:** Withdrawn (2026-11-29). Nothing supports the claim, and the one check
in the repository rejects it.

**Withdrawn claim:** under the physical domain constraints, `dist_cubed` is
uniformly distributed over `[MIN_DIST³, MAX_DIST³]`.

## Why it was withdrawn

- `cargo run -p information_loss` reports a K–S p-value of 0.000000 and rejects
  uniformity (5 bodies, 1000 steps, 1000 samples from one trajectory). Earlier
  revisions of this page reported p > 0.05.
- Its three entropy estimates are all 9.96 bits, which is about
  $\log_2 1000$: they reflect the sample count, not the distribution.
- Earlier revisions also cited Monte-Carlo sampling with $10^6$ draws. This page
  names no program for it.
- A natural model does not give it either: for two independent positions uniform
  in a cube, the density of the cubed distance falls to zero at the largest
  separation.

The K–S test covers one trajectory, so by itself it does not settle what happens
under every distribution of initial configurations. No such distribution was ever
stated.

## What depended on it

- [C1 gap 1](gap1_kop_shannon_bound.md) used it to argue for one bit of loss per
  division. That claim is withdrawn too.
- [C1 gap 5](gap5_error_independence.md) cites the K–S test as evidence.
- [C1 gap 6](gap6_hartley_min_entropy.md) lists it as a prerequisite.

## What a replacement would need

- An explicit probability distribution over initial configurations.
- A derivation of the induced distribution of pairwise separations.
- A statement (and proof) that the rounding error is independent of the
  quotient, which would **not** follow from uniformity of the input alone.

## References

- `tests/information_loss/` (K–S test)
- [C1 overview](readme.md)
- [PROOF_INDEX.md](../PROOF_INDEX.md)
