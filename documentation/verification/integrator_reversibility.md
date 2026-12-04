# Neither integrator is hard to reverse (TODO item 12)

Open status: [TODO.md item 12](../../TODO.md). Lean: `proofs/lean/src/KelvinProofs/Integrator.lean`; test: `kelvin-core/tests/verlet_reversal.rs`. See also [C1](C1/readme.md).

## Work log (from TODO.md)

Moved verbatim from [TODO.md](../../TODO.md) on 2026-12-04 (Q22); TODO.md keeps the
open items and a one-paragraph status.

### TODO item 12 — neither integrator is hard to reverse

- Tested (2026-12-02): `verlet_reversal.rs` (a) exact inverse on random and
  close-encounter configurations, (b) velocity flip: N steps, flip, N steps,
  flip back equals the start bit for bit on three 5-body configurations (one
  with a close pair) for N = 10,000 (default test) and N = 1,000,000
  (`--release -- --ignored`, 168 s). Both pass.
- Found (2026-11-30): Q32.64 Verlet reverses bit for bit. Run N steps, flip
  every velocity, run N steps, flip back: the initial state returns exactly
  (checked up to N = 1,000,000), although a 1-raw-unit nudge grows by about
  13 orders of magnitude. Reasons: `+` on `i128` is exact, accelerations
  depend only on positions, and `Mul` rounds symmetrically
  (`round(-y) = -round(y)`). The same scheme in `f64` ends 7 AU off.
- Proved (2026-12-01): `Integrator.lean` shows, for any acceleration function
  and any rounding, that the Verlet step has an exact inverse
  (`unstepR_stepR`, so `iterate_stepR_injective`) and that a velocity flip
  runs it backwards whenever the drift rounds symmetrically
  (`stepR_time_reversal`). The measurement above is now a theorem. Euler is
  not covered: its stages are not of that form.
- Explicit Euler is not undone by a velocity flip, but each step inverts by
  fixed-point iteration (guess x, set v = v' - a(x)·dt, then x = x' - v·dt;
  3–7 iterations per step). At the fixed point the forward step reproduces
  the target bit for bit. Bit-exact recovery over 1,000,000 steps on
  `sample_key.json`.
- Rounding makes Euler occasionally many-to-one. On a 5-body system the
  inverse from the true state picked another valid preimage 1 raw unit away,
  229,000 steps back from step 1,000,000, and chaos then carried it 8.4 AU
  off. Most later backward steps stopped converging, so a wrong branch is
  detectable; a backtracking search was not tried.
- Positions only, no velocities: two consecutive positions fix
  `round(v·dt)`, so each velocity component is one of about `1/dt` (1024)
  raw values. Velocity changes between snapshots are known (accelerations
  depend only on positions), so k snapshots leave about `2048/k` candidates
  per component. Measured after 1,000,000 steps:

  | Known position snapshots | sample key | 5 bodies |
  |---|---|---|
  | 2 | 2^90 states | 2^150 states |
  | 10 | 2^66 | 2^115 |
  | 100 | 2^36 | 2^63 |
  | 1,000 | 2^12 | 2^19 |
  | 10,000 | 2^9 (Verlet), unique (Euler, from k = 5,000) | unique (Verlet) |

  Once unique, the run back to step 0 is exact (Verlet). The plateau on the
  planar test system (2^30) is z-velocities too small ever to move a
  position, so every candidate gives the same trajectory.
- Consequence: one-wayness cannot come from the integrator. It has to come
  from what the output reveals per step (hashing, truncation), which is
  the next thing to test.
- Remaining:
  - Done (2026-11-30): the comments that claimed otherwise were corrected. Originally: `kelvin-core/src/integrator.rs`
    (`euler_step`, "Harder to reverse"), `kelvin-kdf/src/orbital_state.rs`
    ("Harder to reverse = One-way function property"),
    `proofs/specs/verlet_spec.md` ("Not time-reversible"), `THREAT_MODEL.md`
    ("Numerical dissipation in Euler integration (one-way information loss)").
  - `step_reversible` (`proofs/lean/src/KelvinProofs/Integrator.lean`) uses
    exact `Int` multiplication. Proving it with the real rounding (symmetric
    `Mul` plus the velocity flip) would cover the code.
  - Run the positions-only attack against the actual keystream extraction
    output.
  - Try a backtracking Euler inverse at collision points.
- Reproduce: `cargo run --release --example euler_reversal -p kelvin-core`
  and `cargo run --release --example partial_knowledge_reversal -p kelvin-core -- 1000000`
  (add `diag` as a second argument for the 5-body Euler check).
