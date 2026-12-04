# C6: observed periodicity, 10^7 steps (2026-12-02)

Test: `kelvin-core/tests/period_observed.rs::long_observation_1e7_steps`
(`#[ignore]`). It calls `detect_orbital_period` (Floyd on the exact
position/velocity/mass state of the real Verlet step) with `max_steps = 10^7`;
the hare therefore runs 2x10^7 steps. Four configurations ran in parallel
threads, `--release`, 255 s total.

| Configuration | Result |
|---|---|
| default 3-body (the config of the 20,000-step test; `DEFAULT_DT`, `SOFTENING_FACTOR`, `DEFAULT_G`) | no period found within 10,000,000 steps |
| same, dt = `DEFAULT_DT`/2 | no period found within 10,000,000 steps |
| `sample_key.json` (its own dt = 2^54 raw, softening = 2^48 raw, g) | no period found within 10,000,000 steps |
| `sample_key.json` bodies, `SOFTENING_FACTOR` | no period found within 10,000,000 steps |

## Scope

This is an observation, not a proof. "No period found within N steps" means no
state repeated in that window. It does not show that the period is long, and a
longer search might find one. `sample_key.json` has 3 bodies; the CLI wants 5, so
the CLI-generated 5-body configurations were not part of this run.
`FloydCorrectness.lean` proves the algorithm correct, so a `Some` result would
be a genuine repeat. The `None` results rest on the budget alone.

## Work log (from TODO.md)

Moved verbatim from [TODO.md](../../../TODO.md) on 2026-12-04 (Q22); TODO.md keeps the
open items and a one-paragraph status.

### TODO item 6 — C6, periodicity detection

- Done: `find_cycle` / `detect_orbital_period` run Floyd on the real simulator.
- Done: the Kani harnesses call `find_cycle` (bounded to 6 states); the
  unit-`State` stub is removed.
- Done (2026-11-29): `FloydCorrectness.lean` proves the algorithm correct with
  no bound on the number of states. The link to the Rust code is by reading,
  plus a one-off comparison on 4,000 random graphs.
- Done (2026-11-27): `kelvin-core/tests/period_observed.rs` runs it on the 3-body
  config: no repeat within 20,000 steps (`None`). This is an observation, not a
  proof of a long period.
- Done (2026-12-02): `long_observation_1e7_steps` (ignored test in the same
  file; `cargo test --release -p kelvin-core --test period_observed -- --ignored
  --nocapture`, 255 s) ran Floyd with a budget of 10^7 steps on four 3-body
  configurations in parallel: the default 3-body config, the same with dt/2,
  `sample_key.json` with its own dt, softening and g, and its bodies with the
  default softening. All four: **no period found within 10,000,000 steps**
  (the hare ran 2x10^7). This is an observation, not a proof: a period longer
  than 10^7 steps, or none within what a 128-bit-per-field state allows, is not
  excluded. Details in `documentation/verification/evidence/period_observed_2026-12-02.md`.
