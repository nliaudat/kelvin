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
