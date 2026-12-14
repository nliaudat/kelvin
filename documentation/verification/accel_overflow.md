# Force factor and acceleration-sum overflow (TODO item 9)

Open status: [TODO.md item 9](../../TODO.md). Lean: `proofs/lean/src/KelvinProofs/QuotientRange.lean`; code: `kelvin-core/src/integrator.rs`.

## Work log (from TODO.md)

Moved verbatim from [TODO.md](../../TODO.md) on 2026-12-04 (Q22); TODO.md keeps the
open items and a one-paragraph status.

### TODO item 9 — force factor and acceleration-sum overflow

- Found (2026-11-29): when `dist_sq < 48,441,734` raw units (bodies closer than
  about 1.31e-6 AU with the default softening), `G / dist_cubed` does not fit in
  `i128` and `Div` silently keeps the low 128 bits
  (`QuotientRange.lean`).
- Reproduced once in Rust (throwaway probe, not committed): two bodies `2^-20`
  AU apart pass `OrbitalConfig::new` and `detect_collapse`, and
  `compute_accelerations` pushes them apart instead of together.
  `MIN_SEPARATION` (about 6e-8 AU) is below the overflow range.
- The result is the same on every run, so this is wrong physics, not
  non-determinism. Whether a simulated trajectory gets that close has not been
  examined.
- Fixed (2026-11-30): `compute_accelerations` floors `dist_cubed` so that both
  `G / dist_cubed` and its product with the heavier mass of the pair fit in
  `i128`. A first version covered only the quotient, and bodies of mass 1.25
  still repelled (found by the Greptile review of pull request 93).
- Apart from rounding at the boundary itself, inputs whose products already fit
  give identical output. The previously wrapping cases change.
- Regression test `close_pair_attracts` covers masses 1, 1.25 and 100.
- Proved (2026-11-30): `floor_mul_fits` in `QuotientRange.lean`. For a divisor
  at least the floor, `G / D` and its product with any mass up to the heavier
  one fit in `i128`, provided `G * heavier` fits. The link to the Rust code
  (`min_dist_cubed`, `Fixed::div`, `Fixed::mul`) is by reading.
- Done (2026-11-30): `OrbitalConfig::validate` rejects a configuration where
  `G` times any mass does not fit in Q32.64 (`ConfigError::GravityMassOverflow`),
  which discharges that hypothesis for validated configurations.
- Checked (2026-11-30): in a release build (rustc 1.97, x86_64) the `max` calls
  compile to conditional moves (`cmovl`, `cmovle`, `cmovge`); the only jumps in
  the pair loop are the fixed-count loops of `sqrt` and `Div`. Other targets and
  compilers are not checked, and no timing was measured.
- Superseded options: raising the softening to `2^45` raw, rejecting such
  separations, or saturating `Div` each change the output for the affected
  inputs, and the first changes it for every input.

- Found (2026-12-02): even with the floor, the `i128` sum of accelerations in
  `compute_accelerations` can overflow for a close pair. In a debug build
  (overflow checks on) `verlet_reversal.rs` hit `attempt to add with overflow`
  (`fixed_math.rs` `AddAssign`) in 2 of 300 close-encounter trajectories within
  20 steps; those trajectories were abandoned in the test and counted. Release
  builds wrap instead, so the release run completes all 6,000 steps and the
  step stays exactly invertible (wrapping add/sub cancel), but the physics there
  is wrong. Not fixed; no pinned value changed.
- Fixed (2026-12-04, Q11, S1). **Cause:** not the close pair itself. In both
  trajectories an earlier close encounter had ejected a body to about 2^21 AU;
  after the drift the `dist_sq * dist` of its pairs wrapped (`dist_cubed` above
  2^63 AU^3), the wrapped value met the floor, and a pair millions of AU apart
  received the largest possible force, which overflowed the sum. The floor also
  never bounded `dx * (G/D * m)` nor the sum over pairs. **Change**
  (`kelvin-core/src/integrator.rs`, `compute_accelerations`, `mul_mag`,
  `select_divisor`):
  - *far pairs get no force*: if `r_j - r_i`, a squared component, the squared
    length plus `eps^2`, or `dist_cubed` does not fit in `i128` (default
    softening: separation of about 2^21 AU or more), the pair contributes 0.
    The true acceleration there is below about 2^-30 AU/yr^2 for the default G
    and masses up to 100. This is a stated cut-off, not a silent saturation;
  - *per-pair budget*: the divisor is the largest of `dist_cubed`, the old floor
    `G*H/2^63 + 1`, and `G*H*|dx|_max / 2^(62-k) + 1` with `2^k > n - 1`
    (saturated to `i128::MAX` if the product overflows). Each component of one
    pair's acceleration is then below `2^(127-k)` raw and the sum of `n - 1` of
    them below `2^127`. The new term only binds when one pair would exceed
    about `2^(62-k)` AU/yr^2; with the default softening and masses up to 100 a
    pair stays below 2^47 AU/yr^2 (`close_pair_acceleration_scale`). Proved for
    up to 2^28 bodies (`debug_assert` above that).
  - **Which outputs change:** only inputs where the former code overflowed
    somewhere (wrapped in release, panicked in debug) or where the new term
    binds. `kelvin-core/tests/accel_overflow.rs` compares against the former code with
    every operation checked: identical on every input where it fits (45,000
    random configurations, close/ordinary/far/near-`i128`-limit positions,
    masses to 2^10 and to 100, two softenings).
  - Deterministic, no floats, selection by masks and `max` (no new
    data-dependent branch in the source; assembly not re-inspected).
  - **Regression tests:** `accel_overflow.rs::former_overflow_trajectories_step_without_panic`
    (the two failing states, one step before the panic, then 50 steps);
    `verlet_reversal.rs::unstep_inverts_verlet_step_close_encounters` now
    requires all 6,000 steps with 0 aborted in debug as well as release;
    `extreme_inputs_do_not_overflow` (100 coincident bodies, positions at
    `i128::MIN/MAX`, heaviest mass `validate` accepts, softening up to
    `i128::MAX`); unit tests `mul_mag_matches_checked_mul` (200,000 random
    pairs + boundaries) and `select_divisor_cases`.
  - **Lean** (`QuotientRange.lean`, 7 new theorems, suite 182 after rebasing on Q8/Q15/Q17):
    `lt_of_sq_fits` (a component whose square fits is < 2^96), `budget_of_floor`,
    `budget_of_saturated`, `pair_accel_le` (one pair < 2^(s+65)),
    `sum_natAbs_le`, `sum_natAbs_lt` (fewer than 2^k terms < 2^(127-k) sum to
    < 2^127, so every partial sum fits), `accel_component_fits` (combines them
    with `floor_mul_fits` for the divisor the Rust code computes). Not modelled:
    the far-pair detection itself (tested), and that signed `Fixed::mul` has
    magnitude `mulMag` (by reading, as before).
  - **Kani** (2 new harnesses in `integrator.rs`, added to `run-kani.sh`, now
    84 with Q8): `verify_select_divisor` (all `dist_cubed, floor < 2^127`, any `gmx`,
    overflow flag, `far`, shifts 34..61: divisor in `1..=i128::MAX`, equal to
    `i128::MAX` when far or saturated, else exactly the max of the three terms)
    SUCCESSFUL, 79 checks, 0.7 s; `verify_mul_mag_matches_fixed_mul_narrow`
    (`a < 2^127`, `b < 2^16`: `mul_mag` equals `Fixed::mul`) SUCCESSFUL, 24
    checks, 124 s. Full-width `mul_mag` is not Kani-checked (Q27, 2026-12-06: a full-width harness got no verdict in 2 h and stays unlisted) (128x128 multiplier
    equivalence; see Q8's 35 h run): covered by the random unit test only.
    Q8's `check_pair` harnesses state the pre-Q11 divisor `max(dist_cubed,
    floor)`; they still apply because the Q11 divisor is at least that (a
    larger divisor only shrinks `G / D`).
  - Reading taken for "extend the floor or another rule you justify": the far
    cut-off is the rule for pairs whose separation does not fit; the budget
    term is the extended floor. No pinned test value changed.

- Kani (Q8, 2026-12-04, Kani 0.68.0, one harness per container, 30 min
  limit). This ties the Rust code to the Lean model for the narrow cases
  only:
  - `verify_q64_product_fits_matches_reference` (`kelvin-kdf/src/config.rs`):
    `q64_product_fits(a, b)` equals the four-limb reference `reference_fits`
    for **all** `i128` pairs a, b, with no bound. SUCCESSFUL, 1,030 s.
    `reference_fits` moved out of the test module (now `cfg(any(test, kani))`)
    so the harness can call it. Two cheaper variants also pass:
    `verify_q64_product_fits_default_g` (a = default G, b any; 22 s) and
    `verify_q64_product_fits_b_below_2_64` (b any `i64` raw; 11 s). The
    full-width harness finished, so no bound was needed.
  - `dist_cubed` floor (`kelvin-core/src/integrator.rs`, `kani_proofs`). A
    helper `check_pair` repeats the expressions of `compute_accelerations`
    (heavier mass, `G * heavier`, `min_dist_cubed`, `G / max(dc, floor)`,
    `factor * m` for both masses). It asserts that `G * heavier` and both
    `factor * m` fit (128-bit limb check of the rounded product, since `Mul`
    wraps), and that the quotient and products are non-negative. Results:
    `verify_dist_cubed_floor_any_dc_heavy_pair` (masses 100, 100, **any**
    positive `dist_cubed`; 27 s), `verify_dist_cubed_floor_any_dc_mixed_pair`
    (masses 100, 1, any positive `dist_cubed`; 27 s) and
    `verify_dist_cubed_floor_concrete_cases` (mass pairs from {1, 100},
    `dist_cubed` in {1 raw, floor, 1.0}; 74 s): all SUCCESSFUL. Two windowed
    variants (`dist_cubed` in a 2^16-raw window around the floor, masses fixed)
    also passed; they were dropped because the any-`dist_cubed` harnesses cover
    them.
  - Did not finish: with symbolic masses in [1, 100], CBMC hit the 30 min
    limit both for the floor alone (no division: `floor == (gm >> 63) + 1`,
    `G * heavier` fits) and for a 2^16 window of `dist_cubed`. Those two
    harnesses were removed. The full-width harness
    `verify_dist_cubed_floor_no_overflow` (any masses in [1, 100], any positive
    `dist_cubed`, unwind 200) has run in its own container since 2026-12-02
    22:03 UTC: **Kani did not finish after 35 hours** (still running at the
    time of this commit, no verdict). It stays in `integrator.rs` but is not in
    `run-kani.sh`, and it is **not** claimed as proved.
  - Split: the full-width statement (any `G * heavier` that fits, any divisor
    at least the floor) is the Lean theorem `floor_mul_fits`
    (`QuotientRange.lean`); `OrbitalConfig::validate` discharges its
    hypothesis for validated configurations. Kani checks the Rust expressions
    themselves, but only for the mass pairs (100, 100), (100, 1) and the
    concrete cases, with default G. For other masses the link from the Rust code
    to the Lean model is still by reading.
  - Not covered by either: the acceleration sum found above. Covered since by
    Q11 (Lean `accel_component_fits`, Kani `verify_select_divisor` and
    `verify_mul_mag_matches_fixed_mul_narrow`; see the Q11 entry above). All
    Q8 and Q11 harnesses passed again in the full 84-harness run of
    2026-12-04 (Q13).
- Stopped by the user without a verdict (2026-12-04, recorded in Q6):
  - gracious_beaver: Kani `verify_dist_cubed_floor_no_overflow`, full width,
    about 36 h, no verdict; the Lean theorem `floor_mul_fits` covers the
    statement.
  - `verify_sum_floor_root` (docker-kani-run-de373dbee3f1): about 21 h, no
    verdict; the Lean theorem `sum_natAbs_lt` covers it.
  - The collision-based CryptoVerif run
    (kelvin-formal-cryptoverif-run-76560d8d3a85): 14 h+, no verdict, obsolete,
    replaced by the extraction model of Q16.
