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
