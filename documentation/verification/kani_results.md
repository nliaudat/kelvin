# Kani Verification Results

> **Correction (2026-11-23).** This file previously claimed that three new
> harnesses (`C1_verify_information_loss_total`, `C2_verify_lyapunov_spectrum`,
> `C3_verify_quantum_reduction`) had been "VERIFIED SUCCESSFULLY", with "6/6
> harnesses" passing each. That was false.
>
> - The files were not part of a Cargo target, so `cargo kani` never compiled
>   them.
> - `docker/run-kani.sh` ignored `--proof`, so each reported "run" executed the
>   same pre-existing harnesses regardless of the name passed.
> - Several files asserted constants chosen inside the harness (for example
>   `assert!(QUANTUM_QUERY_LOWER_BOUND > 10)`), which verifies nothing about
>   Kelvin.
>
> The files have since been restored, rewritten to state properties Kani can
> actually check, and wired into the crate through
> `kelvin-core/src/kani_harnesses.rs`. Nothing was deleted permanently.

## What runs

84 harnesses run (`docker/run-kani.sh --list`): 12 in `kelvin-kdf`, 3 in
`kelvin` and 69 compiled into `kelvin-core`. All 84 passed together in one
run on 2026-12-04 ([record](../../proofs/kani/RESULTS_2026-12-04.md)). The core ones:

- **8** in `kelvin-core/src/fixed_math.rs` under `#[cfg(kani)]`;
- **56** in `proofs/kani/*.rs`, included by `kelvin-core/src/kani_harnesses.rs`
  under `#[cfg(kani)]` (29, plus 27 integrated from former templates on
  2026-12-02);
- **5** in `kelvin-core/src/integrator.rs` (Q8 and Q11).

The per-run "Update" notes below are history: the counts in them (43, 46)
were right for those dates and are not the current number.

```bash
docker compose -f docker/docker-compose.yml build kani
docker compose -f docker/docker-compose.yml run --rm kani --list
docker compose -f docker/docker-compose.yml run --rm kani --proof <name>
docker compose -f docker/docker-compose.yml run --rm kani          # all 49
```

Per-harness logs land in `proofs/kani/results/`.

## What they check

### Arithmetic and range (`fixed_math.rs`)

| Harness | Claim checked |
|---------|---------------|
| `verify_add_no_overflow` | `i128` addition is in range for physical-domain inputs |
| `verify_sub_no_overflow` | `i128` subtraction is in range for physical-domain inputs |
| `verify_mul_range` | the fixed-point multiply stays within its documented range |
| `verify_c1_preimage_bound` | the division merges no two of the 1026 smallest divisors (rewritten 2026-11-27) |
| `verify_c1_large_divisors_collide` | two large divisors share a quotient (replaced `verify_c1_epsilon_bound` on 2026-11-29) |
| `verify_c1_division_remainder` | `0 ≤ remainder < denominator` for the real division (rewritten 2026-11-29) |
| `verify_c3_step_damping` | for 6 concrete large denominators, a 1-ULP divisor change moves the quotient by at most 1 ULP |
| `verify_c3_two_step_dispersion` | a 1-ULP stage-1 quotient difference does not grow through a second division |

### Saturation model (C1)

`verify_information_loss_total`, `verify_information_loss_monotone`,
`verify_saturation_point`, `verify_information_loss_saturating`,
`verify_information_loss_cap_boundary`: the model `L = min(S·k, H_max)` never
exceeds `H_max`, is monotone in `S`, and saturates at 96 steps for `k = 40`.

### Estimator arithmetic (C2)

`verify_lyapunov_spectrum_comprehensive`, `verify_lyapunov_division`,
`verify_lyapunov_error_bounds`, `verify_lyapunov_quantization`,
`verify_shadow_orbit_bias`, `verify_perturbation_in_range`: the Padé ratio lies
in `[0,1]`, `λ = ln(ratio)/time` is in `[0, ln(ratio)]`, the quantization term
is below one raw unit, and the shadow-orbit budget is positive.

### Exponent arithmetic (C3, C4)

`verify_c3_quantum_reduction`, `verify_c3_exponent_arithmetic`,
`verify_c3_exponent_law`, `verify_c3_contraction_arithmetic`,
`verify_shake256_grover_arithmetic`, `verify_bound_is_min_of_two`:
`2^a·2^b = 2^(a+b)`, `sqrt(2^1920)` has exponent 960, Grover on 256 bits leaves
128, and the operational bound is the smaller exponent.

### Framing and branch-free primitives (C4, C5)

`verify_domain_separation`, `verify_framing_deterministic`,
`verify_ct_select_i128`, `verify_ct_select_sign_bits`, `verify_ct_is_zero_u64`,
`verify_ct_select_u64`, `verify_ct_select_u64_is_exact`: distinct tags give
distinct framed inputs, and branch-free select/inequality return the expected
value for every input.

### Floyd invariants (C6)

`verify_floyd_cycle_detection`, `verify_hare_leads`: after `k` iterations of an
abstract model the tortoise advanced `k` and the hare `2k`.

`verify_find_cycle_is_complete_and_correct`,
`verify_find_cycle_is_sound_for_any_budget`, `verify_find_cycle_zero_budget`:
for every step map on 6 states and every start state,
`kelvin_core::find_cycle` finds the true pre-period and minimal period within a
budget of 6, never reports a wrong cycle with a smaller budget, and takes no
step with a zero budget.

### Key derivation (`kelvin-kdf`)

`verify_schedule_info_injective`, `verify_schedule_key_and_nonce_info_separated`,
`verify_schedule_first_indices`, `verify_schedule_limit_invariant` (16-bit
parameters): HKDF info strings are distinct per index and purpose, and the key
schedule stops at its limits without overflow.

`verify_extraction_header_injective`, `verify_extraction_body_injective`:
within small bounds, distinct arguments or bodies give distinct hash input.
Domain separators are not length-prefixed, so this relies on no separator being a
prefix of another. The hash functions themselves are not modelled.

### Chunk protocol (`kelvin`)

`verify_chunk_prefix_injective`, `verify_chunk_open_all_or_nothing`,
`verify_chunk_opens_only_in_place` (2-byte chunks): a rejected chunk changes
neither data nor state, and a sealed chunk opens only at its own index with its
own final flag. The last two assume an ideal tag; KMAC128 is not modelled.

## What is *not* verified by Kani

- C1 per-operation or per-step entropy loss.
- C2 Lyapunov exponent, spectrum, or Kaplan–Yorke bound.
- C3 Grover/Ambainis query lower bound (only its exponent arithmetic).
- C4 keystream indistinguishability / advantage bound.
- C5 configuration-space cardinality, and constant-time execution (only
  branch-free primitives are checked; timing needs dudect/ctgrind).
- C6 period length of the real simulator (`find_cycle` is checked on 6 states only).

The remaining `proofs/kani/*.rs` files that are not in the list above
(`acceleration_proofs.rs`, `lyapunov_proofs.rs`, `configuration_proofs.rs`,
`extraction_proofs.rs`, `fixed_equivalence.rs`, `fixed_safety.rs`,
`information_loss.rs`, `integrator_proofs.rs`, `keystream_proofs.rs`,
`orbital_state_proofs.rs`, `pipeline_proofs.rs`, `quantum_hardness.rs`,
`stability_proofs.rs`, `vec3_proofs.rs`) are **templates**: not included by
`kani_harnesses.rs`, never compiled, and not to be cited as verified.

## Historical note

An earlier revision of this file listed "20 Kani harnesses", "18 verified today",
"24/25 gaps proved". None of those numbers came from a tool. The honest totals
were (2026-11-23): 46 runnable harnesses, 0 proved security gaps, 3 partial, 5
empirical, 15 open. Today (2026-12-04): **84 listed harnesses, all passing in
one run**, still **0 proved security gaps**, 2 partial, 3 empirical, 15 open,
3 withdrawn. See
[`documentation/verification/PROOF_INDEX.md`](PROOF_INDEX.md).

**Last updated:** 2026-11-23

## Run log, 2026-11-25 (Docker, Kani 0.67.0)

Run individually with `--proof`:

- `verify_floyd_cycle_detection`, `verify_hare_leads`, `verify_periodicity_no_steps`: successful.
- `verify_periodicity_detection` and `verify_periodicity_min_period_bound`: **failed** on `origin/dev` because the stub compares 32-byte hashes with `memcmp` and the harnesses set `#[kani::unwind(8)]`. Raised to `unwind(40)`; both now succeed.
- Full suite: the first 12 harnesses succeeded. `verify_lyapunov_division` (13th) had not finished after more than 20 minutes (128-bit division is expensive for the SAT backend) and the run was stopped. Harnesses 14-37 were not run in that pass, except the three periodicity harnesses above. Treat them as unconfirmed on this toolchain until re-run.

`kelvin-core::find_cycle` / `detect_orbital_period` (a real Floyd detector for the Verlet simulation) now exist; they are unit-tested but **not** covered by any Kani harness, which still targets the stub.

Update, 2026-11-26: all 37 harnesses now on `dev` have a SUCCESSFUL verdict, collected over three separate runs rather than one `--all` pass. Details, source commits and the two replaced C3 harnesses are in [`proofs/kani/RESULTS_2026-11-25.md`](../../proofs/kani/RESULTS_2026-11-25.md).

Update, 2026-11-27: a single `--all` run on `dev` at `7ae03a9` passed all 37 harnesses (about 1 h 23 min).

Update, 2026-11-27 (later): the three stub harnesses (`verify_periodicity_*`) and the stub were removed and replaced by the three `verify_find_cycle_*` harnesses above. The five C6 harnesses were run individually and succeeded; planted off-by-one errors in `find_cycle` made them fail. The other 32 harnesses were not re-run for this change.

Update, 2026-11-27: the six `kelvin-kdf` harnesses were added and run individually; all succeeded (the slowest, `verify_extraction_header_injective`, in about 2.5 minutes), and a planted bug made each fail. A full `--all` run of the 43 followed (next entry).

Update, 2026-11-27: a single `--all` run on `dev` at `326c911` passed all 43 harnesses (about 1 h 25 min); details in [`proofs/kani/RESULTS_2026-11-25.md`](../../proofs/kani/RESULTS_2026-11-25.md). One of them is weak: `verify_c1_preimage_bound` asserts that at most 9 of 9 compared values match, which cannot fail.

Update, 2026-11-27: `verify_c1_preimage_bound` was rewritten to assert that adjacent divisors in the window give distinct quotients. Run individually: successful (45 s); it fails when the division result is truncated.

Update, 2026-11-27: the three `verify_chunk_*` harnesses were added and run individually with `-Z stubbing`; all succeeded (the slowest in 28 s), and planted bugs made each fail. A full `--all` run of the 46 followed (next entry).

Update, 2026-11-28: a single `--all` run on `dev` at `2f8945b` passed all 46 harnesses (about 1 h 12 min), with every cover property satisfied; details in [`proofs/kani/RESULTS_2026-11-25.md`](../../proofs/kani/RESULTS_2026-11-25.md).

Update, 2026-11-28: the two `find_cycle` correctness harnesses used assumptions that dropped paths with period 1 before the cycle-start check, so a wrong start there could pass. They now guard each check with `if`. All three cycle harnesses were re-run individually and succeeded; a planted wrong start passes the old harness and fails the new one. The full 46-harness run above predates this change.

Update, 2026-11-28 (later): a single `--all` run on `dev` at `e17c23c`, which includes that change, passed all 46 harnesses (about 1 h 10 min), with every cover property satisfied; details in [`proofs/kani/RESULTS_2026-11-25.md`](../../proofs/kani/RESULTS_2026-11-25.md).

Update, 2026-11-29: a single `--all` run on `dev` at `8e1e599` passed all 46 harnesses (about 59 min), with every cover property satisfied. It does not cover the later Clippy fixes (`08115c5`); details in [`proofs/kani/RESULTS_2026-11-25.md`](../../proofs/kani/RESULTS_2026-11-25.md).

Update, 2026-11-29 (later): a single `--all` run on `dev` at `639d3b4`, which includes the Clippy fixes, passed all 46 harnesses (about 67 min), with every cover property satisfied; details in [`proofs/kani/RESULTS_2026-11-25.md`](../../proofs/kani/RESULTS_2026-11-25.md).

Update, 2026-11-29 (C1): a single `--all` run on `dev` at `0232d4e` plus the C1 harness changes passed all 46 harnesses (about 56 min), with every cover property satisfied; details in [`proofs/kani/RESULTS_2026-11-25.md`](../../proofs/kani/RESULTS_2026-11-25.md).

## Work log (from TODO.md)

Moved verbatim from [TODO.md](../../TODO.md) on 2026-12-04 (Q22); TODO.md keeps the
open items and a one-paragraph status.

### TODO "Kani" section (harness list, runs, Q14 note, name-collision fix)

84 harnesses (69 in `kelvin-core`, 12 in `kelvin-kdf`, 3 in `kelvin`):

- 8 in `kelvin-core/src/fixed_math.rs` under `#[cfg(kani)]`;
- 56 in `proofs/kani/*.rs`, included by `kelvin-core/src/kani_harnesses.rs`
  under `#[cfg(kani)]` (29, plus 27 integrated 2026-12-02, see "Cleanup");
- 5 in `kelvin-core/src/integrator.rs` (3 from Q8, 2 from Q11) and 3 in
  `kelvin-kdf/src/config.rs` (Q8), all 2026-12-04, item 9;
- 12 in `kelvin-kdf` in all: 4 in `schedule.rs`, 2 in `extractor.rs`, 3 in
  `lyapunov.rs` (Q3), 3 in `config.rs`.

The list below names the 57 harnesses outside the 27 former templates; those
27 are named under "Cleanup" and in
`documentation/verification/PROOF_INDEX.md` (K-INC).

```
# fixed_math.rs
verify_add_no_overflow
verify_sub_no_overflow
verify_mul_range
verify_c1_preimage_bound
verify_c1_large_divisors_collide
verify_c1_division_remainder
verify_c3_step_damping
verify_c3_two_step_dispersion

# included from proofs/kani/
verify_information_loss_total          verify_information_loss_monotone
verify_saturation_point                verify_information_loss_saturating
verify_information_loss_cap_boundary   verify_lyapunov_spectrum_comprehensive
verify_lyapunov_division               verify_lyapunov_error_bounds
verify_lyapunov_quantization           verify_shadow_orbit_bias
verify_perturbation_in_range           verify_c3_quantum_reduction
verify_c3_exponent_arithmetic          verify_c3_exponent_law
verify_c3_contraction_arithmetic       verify_domain_separation
verify_framing_deterministic           verify_shake256_grover_arithmetic
verify_bound_is_min_of_two             verify_ct_select_i128
verify_ct_select_sign_bits             verify_ct_is_zero_u64
verify_ct_select_u64                   verify_ct_select_u64_is_exact
verify_floyd_cycle_detection           verify_hare_leads
verify_find_cycle_is_complete_and_correct
verify_find_cycle_is_sound_for_any_budget
verify_find_cycle_zero_budget

# kelvin-kdf (schedule.rs, extractor.rs, lyapunov.rs)
verify_schedule_info_injective
verify_schedule_key_and_nonce_info_separated
verify_schedule_first_indices
verify_schedule_limit_invariant
verify_extraction_header_injective
verify_extraction_body_injective
verify_pade_ln_bound
verify_lambda_division_no_overflow
verify_perturbation_linear_regime

# kelvin-kdf (config.rs) and kelvin-core (integrator.rs), item 9
verify_q64_product_fits_matches_reference
verify_q64_product_fits_default_g
verify_q64_product_fits_b_below_2_64
verify_dist_cubed_floor_concrete_cases
verify_dist_cubed_floor_any_dc_heavy_pair
verify_dist_cubed_floor_any_dc_mixed_pair
verify_select_divisor
verify_mul_mag_matches_fixed_mul_narrow

# kelvin (authenticated.rs)
verify_chunk_prefix_injective
verify_chunk_open_all_or_nothing
verify_chunk_opens_only_in_place
```

```bash
docker compose -f docker/docker-compose.yml build kani
docker compose -f docker/docker-compose.yml run --rm kani --list
docker compose -f docker/docker-compose.yml run --rm kani --proof <name>
docker compose -f docker/docker-compose.yml run --rm kani          # all 84
```

Latest full run (Q13, 2026-12-04, `a25a1b3`, Kani 0.68.0, CBMC 6.11.0): all
84 listed harnesses passed in one `--all` run, 84 of 84 SUCCESSFUL, every
cover property satisfied, 70 min wall time. The slowest were
`verify_lyapunov_division` (905 s) and `verify_q64_product_fits_matches_reference`
(892 s) ([record](../../proofs/kani/RESULTS_2026-12-04.md)). Q13 asked for "all 76";
since then Q8 and Q11 had brought the list to 84, so the run covered all 84
(the 76 are a subset). The two unlisted long jobs (`verify_dist_cubed_floor_no_overflow`,
`verify_sum_floor_root`) were still running in their own containers and are
not part of this result. Previous full run: 2026-12-02, `8b19158`, 46 of 46,
about 28 min ([record](../../proofs/kani/RESULTS_2026-12-02.md)).

Documentation touch-up (Q14, 2026-12-04, S1): README, SECURITY.md,
THREAT_MODEL.md, `documentation/verification/*`, `proofs/lean/README.md`
and this file now give 84 Kani harnesses (all passing in the Q13 run), 182 Lean
theorems (`check.sh` count re-run by grep: 182, 155 primary), the Q11 fix
(item 9) and the conditional CryptoVerif extraction model (Q16, items 2 and 7).
Reading taken: Q7 and Q12 changed tests and build flags, not proof counts, so
they needed no doc change beyond their own TODO entries; the 2026-12-02
records (HARNESS_REVIEW scope, Q3 history) keep their historical counts.

Fixed (2026-12-02): the `kelvin-kdf` harness added from `lyapunov.rs` was also
named `verify_lyapunov_division`, like the `kelvin-core` one in
`proofs/kani/C2_verify_lyapunov_spectrum.rs`. `run-kani.sh` picks the crate by
name, so both list entries ran the kdf harness (and wrote the same log), and
the core harness had stopped running. The kdf harness is now
`verify_lambda_division_no_overflow`; the list has 76 distinct names. After
the fix both ran through `run-kani.sh --proof` in the right crate and passed:
`lyapunov::kani_proofs::verify_lambda_division_no_overflow` (42 s) and
`kani_harnesses::c2_lyapunov::verify_lyapunov_division` (1,313 s, machine
shared with other jobs).

### TODO "Cleanup" — Q4, the former templates

- Done (2026-12-02, Q4): the 14 uncompiled `proofs/kani/*.rs` templates were
  each compiled into `kani_harnesses.rs` and every harness run alone
  (`cargo kani --harness`, Kani 0.68.0, 900 s limit, 53 harnesses). 27 passed
  and state a property of the code; they are now in `run-kani.sh` (76
  harnesses in all). All 27 passed again in the full 84-harness `--all` run of
  2026-12-04 (Q13); not mutation tested. The rest was deleted:
  - failed because the specification was wrong, not the code: the single-body
    "no change" harnesses (a lone body still drifts at its velocity), total
    energy of the two-body system, kinetic energy and momentum with a mass that
    can be zero or negative, `verify_pade_ln_bound` (pade rounds to 0 just above
    1) and `check_fixed_zero` (no `kani::proof` path);
  - 900 s timeout: `verify_acceleration_action_reaction`, `verify_mul_commutative`,
    `verify_div_inverse`, `verify_sqrt_inverse`, `verify_vec3_dot_equivalence`,
    `verify_vec3_dot_commutative` and three `verify_vec3_cross_*`;
  - vacuous: all of `orbital_state_proofs.rs` (asserts on constants), and the
    perturbation harness in `lyapunov_proofs.rs` (no symbolic input);
    `verify_lyapunov_division` there duplicated the integrated one;
  - stale API: `stability_proofs.rs`, `extraction_proofs.rs`; needs `sha3`,
    which `kelvin-core` does not have: `pipeline_proofs.rs`;
  - no harness at all or only a comment: `configuration_proofs.rs`,
    `keystream_proofs.rs`, `quantum_hardness.rs`; withdrawn C1 claim:
    `information_loss.rs` (the C1 harnesses are in `C1_verify_...rs`).
  The deleted files are in git history. Documentation counts updated to 73.
