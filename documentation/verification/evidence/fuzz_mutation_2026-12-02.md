# Fuzzing and mutation testing (2026-12-02 to 2026-12-04)

Open status: [TODO.md items 13 and 14](../../../TODO.md).

## Work log (from TODO.md)

Moved verbatim from [TODO.md](../../../TODO.md) on 2026-12-04 (Q22); TODO.md keeps the
open items and a one-paragraph status.

### TODO item 13 — fuzzing and mutation testing (2026-12-02)

**Fuzzing.** The four targets in `fuzz/fuzz_targets/` are proptest tests, not
cargo-fuzz targets. `fuzz/libfuzzer/*.rs` now wraps each in a libFuzzer target
(feature `libfuzzer`, so plain `cargo test` is unaffected). Run in
`kelvin-rust-tools` (nightly 2026-11-23), one container per target, 2 h each:
`cargo fuzz run -s none --features libfuzzer <target> -- -max_total_time=7200`.
`-s none` is needed: with ASan this nightly fails to link (`__sancov_gen_`
undefined, rust-lld and bfd alike); safe Rust loses little.

| Target | Runs in 2 h | Crashes |
|--------|-------------|---------|
| `deserialize_config` | 79,191,524 | 0 |
| `simulate_state` | 6,874,464 | 0 |
| `api_encrypt` | 738,158 | 0 |
| `differential_accel` | 431,390,925 (last run, 2 h, after the 4 fixes) | 4 before the fixes (all in the f64 reference model, none in `kelvin-core`) |

`differential_accel` crashed within seconds, four times; each time the
minimised input was a defect of the test's reference, not of `Fixed`:
(1) zero softening with coincident bodies gives NaN in the f64 reference
(`Fixed` floors `dist^3`, TODO 9); (2) a relative-error check with no absolute
noise floor (5e-17 on 4e-9); (3) rounding error scales with the sum of the
absolute pair contributions, not with their cancelled sum; (4) a sign
"mismatch" between 0 and -9e-16. Each is a regression test in
`fuzz/fuzz_targets/differential_accel.rs`; the check now uses
`1e-8 * max(|a|, |b|, sum|terms|) + 1e-14` and ignores signs below 1e-14.
The target was restarted after each fix; the last run (2 h from 23:10) ended
with 431,390,925 executions and no crash artifact.

**Mutation testing** (`cargo mutants -p kelvin-core -p kelvin-kdf --features
kelvin-kdf/serde --jobs 8` in `kelvin-rust-tools`; `scripts/mutation-check.ps1`
is the Kani-harness mutation script and does not use cargo-mutants).

| | Mutants | Caught | Missed | Unviable |
|--|---------|--------|--------|----------|
| First run (all, incl. `#[cfg(kani)]` code that tests never compile) | 1,493 | 501 | 938 (575 outside `cfg(kani)`) | 51 |
| Last run (kani excluded) | 1,153 | 526 | 118 | 508 |

New tests kill the security-relevant survivors: key schedule (independent
HKDF-SHA512/BLAKE3 reference; constant `key_info`/`nonce_info` had survived),
extractor (`extract_seed_extended` returning `vec![]` had survived),
signature verifiers (`Ed25519Verifier::verify -> Ok(())` and the ML-DSA one had
survived), `OrbitalConfig` binary/JSON round trips and every validation bound,
the f64 integrators, `Vec3`/`Fixed` operations and the pinned protocol
constants. `kelvin-core` has no survivors left. The 118 survivors: 63 in
`lyapunov.rs` and 43 in `orbital_state.rs` (the Lyapunov estimate and energy
diagnostics, which do not enter the keystream), 9 in `config.rs`
(`Drop` zeroisation, `q64_product_fits` limb arithmetic, `len < 4` where `<=`
is equivalent), 2 in `asymmetric.rs` (`total_steps < min_chaos_steps` boundary
needs a configuration with `total_steps == min_chaos_steps`), 1 `Drop`.
Many `|`/`^` and `>`/`>=` mutants in the constant-time `sqrt`/`div` loops are
equivalent (the low bits are zero after the shift; `trial >= 1`).

**Bugs found.**
- `Fixed::checked_mul` returned `None` for almost every input (even `1 * 1`:
  the raw `i128` product overflows) and `Fixed::checked_div` returned wrong
  values (`12 / 4 = 0`: `checked_shl(64)` rejects only the shift count). No
  caller uses either. Both now agree with `*` and `/` and report real overflow
  (`kelvin-core/tests/mutation_gaps.rs`).
- `OrbitalState::chaotic_default()` is unbound at step 0 (the moon-like body):
  `check_stability()` fails on it, so `euler_steps(n)` on the default state
  returns `BodyEjected` at its first check. The f64 path is therefore not
  usable from the default state; not changed here.
- `verify_pade_ln_bound` asserted strict positivity for x > 1, false at
  x = 1 + 2^-64 (see Q3 below).

**Kani, older `kelvin-kdf` harnesses (Q3).** `verify_lyapunov_division` (since
renamed `verify_lambda_division_no_overflow`, see the Kani section),
`verify_perturbation_linear_regime` verified unchanged;
`verify_pade_ln_bound` verified after replacing the false claim by
`pade <= x - 1`; all three joined `docker/run-kani.sh` (49 harnesses at the time, 76 with the later additions; docs
updated; the 46-harness full run of `8b19158` predates them, so the three were
run individually). `verify_c5_non_positive_mass`, `_identical_positions`,
`_too_few_bodies` failed under Kani (unsupported constructs) and carried no
symbolic input; replaced by unit tests in `config.rs`.
`verify_extraction_deterministic` and `verify_domain_separation_functional`
pushed bodies through SHA3 (12.5 M and 4.3 M variables). Both runs ended
after the solver calls with Kani's panic "No exit code?" and no verdict, even
with hours of CPU; the second had no symbolic input. They were removed and are
unit tests in `extractor.rs`. Determinism and domain separation of the
extractor are tested, not proved.

**Clippy on the fuzz crate (Q18, 2026-12-04).** `cargo clippy --workspace
--all-targets -- -D warnings` failed only in `kelvin-fuzz` (test
`differential_accel`: 8 uses of `f64::abs`/`f64::sqrt`, banned by
`clippy.toml`). The f64 model there is the independent reference the Fixed
Q32.64 code is compared against, so it stays: `fuzz/fuzz_targets/differential_accel.rs`
and its libFuzzer twin `fuzz/libfuzzer/differential_accel.rs` now carry a
file-level `#![allow(clippy::disallowed_methods)]` with that reason (as in
`kelvin-core/examples/partial_knowledge_reversal.rs`). Nothing the target
tests changed. Workspace tests: 543 passed, 0 failed. The command now passes on the whole workspace, fuzz crate
included (host clippy, exit 0). Reading taken: "whole workspace" means the
default features; the `libfuzzer` feature bins were not linted, because
`libfuzzer-sys` does not build on the Windows host (custom build fails); the
twin got the same allow so a Linux `--features libfuzzer` run should not hit
this lint.

### TODO item 14 — mutation testing, second pass (Q7)

- Run (2026-12-03, cargo-mutants 27.1.0, `-p kelvin-core -p kelvin-kdf`, files
  `fixed_math.rs`, `integrator.rs`, `config.rs`, `schedule.rs`, `extractor.rs`,
  `lyapunov.rs`): 1055 mutants, 475 survived on the tree after the first
  mutation-testing pass. About 400 of them were inside `#[cfg(kani)]`-style
  harness modules (`kani_proofs`, `kani_framing`), which `cargo test` never runs;
  Kani checks that code, so they are not counted. The real survivors were in
  `Lyapunov::estimate` (61), `Fixed::sqrt`, `Div`, `Mul`, `checked_mul`,
  `checked_div`, `total_energy`, `total_momentum`, `from_binary` and
  `q64_product_fits`.
- Added: `kelvin-kdf/tests/lyapunov_golden.rs` (recorded values of `estimate`
  on a five-body system, both integrators, 20 shadow-step counts across the
  confidence thresholds and the early-return path, plus a configuration whose
  Lyapunov time is below one step); `kelvin-core/tests/mutation_q7.rs` (`sqrt`
  of a negative, `checked_mul` and `checked_div` at the `i128` boundary);
  `energy_momentum_tests` in `integrator.rs`; a binary round trip with non-zero
  neighbour bytes and a randomised/boundary `q64_product_fits` test in
  `config.rs`. The Lyapunov values are recorded from the current code, so they
  catch changes, not an error that was already there.
- Re-run on the touched functions (462 mutants): 34 survived, down from about
  140; a second run on `estimate` alone: 7. Judged irrelevant, one line each:
  - `sqrt` 132 `<` to `<=` (sqrt of 0 is 0 either way); 141, 143, 149, 152,
    160, 165, 168 `|` to `^` (the OR-ed bits are disjoint); 147, 163 `>` to
    `>=` (the trial value is at least 1, so the equal case cannot occur);
  - `Div` 354 and `Mul` 300 `<` to `<=` (sign of a zero operand: the result
    is 0 either way); 374, 380, 381, 392, 393 `|` to `^` (disjoint bits); 377,
    389 `>` to `>=` (divisor is non-zero); `checked_mul` 204 (same sign case);
  - `compute_accelerations` 59 and `total_energy` 187, `(i + 1)` to `(i * 1)`:
    a pair of a body with itself has zero separation and adds nothing;
  - `from_binary` 467 `<` to `<=`: a 4-byte input is rejected by a later check
    instead; only the message changes;
  - `estimate` 233 (`ratio > 1` at exactly 1 the Padé term is 0), 254
    (`time > 0` was excluded by the early return), 290 (average divergence is
    positive after the early return), 294 (`10 + x` equals 10 only when it
    makes no difference); 242 `x > 10` to `>=` and 257 `exponent > 0` to `>=`
    differ only for a ratio of exactly 10.0 or an exponent that rounds to
    exactly 0, which no input to the public API produces that I found;
  - `Drop` and `fmt` mutants were excluded: a `Drop` that zeroizes cannot be
    observed without unsafe code, and `fmt` text is not security relevant.
- Found: `Fixed`'s `subtle::ConstantTimeEq` (feature `subtle-ct`) did not
  compile, because `subtle` has no `ConstantTimeEq for i128`. It now compares
  the two 64-bit halves; `ct_eq_is_equality` tests it (run with
  `--features subtle-ct`). Nothing depended on the feature.
- Not done: `schedule.rs` and `extractor.rs` had no survivors outside the
  Kani modules and the `Drop` of `KeySchedule`; they were not re-run.
