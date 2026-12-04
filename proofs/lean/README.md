# Kelvin — Lean 4 proofs

Machine-checked Lean 4 formalisation of the parts of Kelvin that can be stated
as plain integer arithmetic.

## Build

```bash
cd proofs/lean
lake build
```

Requirements: `elan`/`lake` with the toolchain pinned in `lean-toolchain`
(`leanprover/lean4:v4.36.0`). There are **no external dependencies** — in
particular Mathlib is not required, so a clean build needs no multi-gigabyte
download.

A successful build ends with:

```
Build completed successfully (37 jobs).
```

Every theorem is closed with `omega`, `simp`, `decide`, or definitional
equality. There are no `sorry`s, `admit`s, `axiom`s, or `native_decide` uses.

## Checking the proofs (the "test" step)

Lean has no separate runtime test layer: the kernel checks every proof while the
module elaborates, so `lake build` *is* the test. Two scripts wrap that check and
add a guard against escape hatches:

```bash
./check.sh          # POSIX shell / CI
```
```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\check.ps1   # Windows
```

They run `lake build`, fail if `sorry` / `admit` / `axiom` / `native_decide`
appears anywhere under `src/`, and print the theorem count.

`src/Sanity.lean` adds kernel-checked `example` declarations for the constants
the documentation quotes (`2^64`, `100 * 2^64`, `96 * 40 = 3840`,
`2 * 960 = 1920`, `i128::MAX/MIN`), so a typo in the prose or a change to the
model cannot silently contradict the numbers in the docs. These are checked by
`lake build` like any theorem.

## Layout

The library has two layers. The primary modules are under `KelvinProofs/`; the
legacy paths (`fixed_point/`, `n_body/`, `dynamics/`, `entropy_extraction/`,
`key_schedule/`) import them and restate the facts under the names the
documentation historically used. Both layers build, so the old file paths in the
docs are real.

| File | Contents |
|------|----------|
| `src/KelvinFormalVerif.lean` | Entry point; imports both layers |
| `src/Sanity.lean` | Kernel-checked constants quoted by the docs |
| `src/KelvinProofs.lean` | Imports every primary module |
| `src/KelvinProofs/FixedPoint.lean` | Q32.64 raw-integer arithmetic |
| `src/KelvinProofs/Integrator.lean` | Velocity Verlet scheduling and reversibility |
| `src/KelvinProofs/Gravity.lean` | Pairwise momentum cancellation |
| `src/KelvinProofs/KeySchedule.lean` | Index encoding; conditional key uniqueness |
| `src/KelvinProofs/Entropy.lean` | Domain-separated framing; conditional XOF separation |
| `src/KelvinProofs/PeriodDetection.lean` | Floyd loop invariants |
| `src/KelvinProofs/FloydCorrectness.lean` | Correctness of a transcription of `find_cycle` |
| `src/KelvinProofs/LyapunovLn.lean` | The `ln` estimate of the Lyapunov estimator: rounding, monotonicity, the division loop |
| `src/KelvinProofs/LnBound.lean` | The whole `ln` estimate never exceeds `ln` (Padé, `c ≤ ln 10`, super-additivity) |
| `src/KelvinProofs/QuantumSearchSpace.lean` | C3: at most `2^256` generated keys; exponent arithmetic of the query bound (not the bound) |
| `src/KelvinProofs/RoundingLoss.lean` | Which operands one `Div` or `Mul` merges; how many divisors share a quotient |
| `src/KelvinProofs/QuotientRange.lean` | When `G / dist_cubed` fits in Q32.64; the `dist_cubed` floor (`floor_mul_fits`); with the Q11 divisor every partial sum of the acceleration fits in `i128` (`accel_component_fits`) |
| `src/fixed_point/FixedPoint.lean` | Legacy adapter: bounds, division, sqrt postcondition |
| `src/n_body/NewtonianGravity.lean` | Legacy adapter: dot product, action–reaction |
| `src/dynamics/VerletIntegrator.lean` | Legacy adapter: schedule, reversibility |
| `src/dynamics/LyapunovExponents.lean` | Legacy adapter: Kaplan–Yorke arithmetic only |
| `src/entropy_extraction/Shake256Extraction.lean` | Legacy adapter: framing, conditional separation |
| `src/key_schedule/HKDFDerivation.lean` | Legacy adapter: info-string injectivity |

182 theorems in total: 155 in the primary modules, 27 in the entry point and the
legacy adapters.

## What is proved

These are facts about the integer model, and each one is checked by the kernel:

- **`FixedPoint`** — bounded `Int` addition/subtraction cannot overflow `i128`
  for physical-range inputs; Euclidean division satisfies
  `a / b * b + a % b = a`; the remainder lies in `[0, b)`; the square-root
  postcondition `q² ≤ n < (q+1)²` follows from a bounded remainder.
- **`Integrator`** — the drift uses the post-kick velocity; both kicks use the
  half timestep; the kick-drift-kick map is exactly reversible; `simulate` with
  zero steps is the identity.
- **`Gravity`** — the two acceleration contributions to a pair's momentum cancel
  exactly for arbitrary masses; a massless body exerts no acceleration; the dot
  product is symmetric and compatible with scaling.
- **`KeySchedule`** — distinct indices produce distinct info strings; if the PRF
  is injective in its index argument then distinct indices produce distinct
  keys.
- **`Entropy`** — distinct domain tags produce distinct framed inputs; if the
  XOF is injective then distinct tags produce distinct outputs.
- **`PeriodDetection`** — after `k` iterations the tortoise advanced `k` steps
  and the hare `2k` steps.
- **`FloydCorrectness`** — for every step function on any type with decidable
  equality, a returned `(mu, lambda)` is the exact pre-period and minimal
  period; a cycle with `mu + lambda ≤ max` is always returned; `none` means
  tortoise and hare never met; the two unbounded loops stop within `max`
  iterations; on `n` states a budget of `n` always succeeds.
- **`RoundingLoss`** — dividing by a value of magnitude at most 1.0 is injective
  in the dividend; for a fixed dividend `g`, divisors with
  `d (d + 1) ≤ g · 2^64` have distinct quotients and the divisors sharing a
  quotient form one interval; multiplying by a magnitude of at least 1.0 is
  injective on magnitudes. All for results that fit in `i128`.
- **`QuotientRange`** — with the default `G`, `g / dist_cubed` fits in `i128`
  exactly when `dist_cubed ≥ 79` raw units, hence whenever
  `dist_sq ≥ 48,441,734` raw units. The default softening only guarantees
  `dist_sq ≥ 2^24`, **below that threshold**: there `Div` keeps the low 128 bits
  of a larger quotient. A softening of at least `2^45` raw units (twice the
  default) would keep every quotient in range. The floor that
  `compute_accelerations` now puts on `dist_cubed`, `(G·m >> 63) + 1` with `m`
  the heavier mass (at least 1.0), keeps `G / D` and its product with either
  mass in range whenever `G·m` fits (`floor_mul_fits`).
- **`LyapunovLn`** — the Padé term is computed rounding down and never
  decreases with its argument; `k` divisions by 10 leave `⌊ratio / 10^k⌋`.
- **`LnBound`** — the `ln` estimate never exceeds `ln`: for every raw ratio
  `r` and `k` with `⌊r/10^k⌋ ≥ 2^64`,
  `(k·c + padeRaw ⌊r/10^k⌋) / 2^64 ≤ ln(r / 2^64)` (`estimate_lnGe`), from
  `2(X-1)/(X+1) ≤ ln X`, `c ≤ ln 10` and `u ≤ ln a ∧ v ≤ ln b → u+v ≤ ln ab`.
  With no reals, `y ≤ ln x` is stated as "every Taylor partial sum of
  `exp y` is at most `x`" (`LnGe`); reading that as `exp y ≤ x` uses the
  definition of `exp` by its series, the one step not in Lean.
- **`QuantumSearchSpace`** (C3) — counting and arithmetic only: a generator
  driven by a `b`-bit seed outputs at most `2^b` distinct keys
  (`generated_image_le`; `keygen` uses a 256-bit seed); the exponent form of a
  `c(q+1)²t/N` query bound (`query_exponent`); over `2^256` seeds that bound
  gives `q + 1 ≥ 2^128` and never more (`keygen_query_bound`,
  `generated_bound_le_2_128`). The quantum query bound itself is not proved.
- **`LyapunovExponents` (legacy)** — the Kaplan–Yorke dimension `j + S/g` is at
  least `j` and non-negative when `S ≥ 0` and `g > 0`. Nothing about the
  measured exponent.

## What is *not* proved

This is important, and it is the honest scope of the suite:

- **No cryptographic claim is machine-checked.** SHAKE256 preimage resistance,
  HMAC-SHA512 PRF security, and the keystream indistinguishability bound
  (`Adv ≤ negl(n) + 2^-128`) are **assumptions**, not theorems. The conditional
  lemmas above make the assumptions explicit; they do not discharge them.
- **No entropy accounting is proved.** The C1 "bits lost per step" bounds are
  not derived here. `RoundingLoss` describes single operations with one operand
  fixed, not a step of the simulation.
- **No Lyapunov / Kaplan–Yorke statement about Kelvin is proved.** The legacy
  Lyapunov file proves one arithmetic inequality about the Kaplan–Yorke formula;
  it does not show `λ > 0` or `D_KY ∈ [3,4]`.
- **No quantum lower bound is proved.** The Grover/Ambainis argument remains an
  informal argument in `documentation/formal_verification/C3/`.
- **The model is not a refinement of the Rust code.** These files model the
  update *schedules* and integer invariants. They do not extract or refine
  `kelvin-core`; the link to the implementation is by inspection, not by a
  verified translation.

Anything not listed under "What is proved" should be treated as unproven.

## History

An earlier revision of this directory contained seven files that (a) used a bare
slash-dash opener where a comment terminator was required, so the entire file
parsed as a comment, (b) imported Mathlib, which is not vendored, and (c) stated
theorems that were false of their own definitions (for example a `simulate` that
returned its input, a `derive_key` that ignored the key index, and a
Kaplan–Yorke "theorem" discharged by `use 3.5`). Those files have been rewritten
as the legacy adapters listed above; they now compile and state only what holds.
