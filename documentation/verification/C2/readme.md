# C2: Lyapunov Exponent Certification

> **Status:** Open. There is no formal model of the Lyapunov estimator and no
> machine-checked theorem about it. The error budget below is a design sketch.
> **Gap documents:** `gap1`–`gap6` in this directory
> **Last updated:** 2026-11-23

---

## Design sketch (not proved)

### Kaplan–Yorke bound

$$D_{KY} = j + \frac{\sum_{k=1}^{j} \lambda_k}{|\lambda_{j+1}|}$$

The sketch asserts $\log_2 A \le D_{KY} \cdot 64$. No artifact derives this, and
no artifact ties $D_{KY}$ to a measured spectrum.

### Shadow-orbit error budget

$$\lambda_{disc} = \frac{\ln(\bar d / \delta)}{S \cdot dt}$$

$$|\lambda_{disc}(S) - \lambda_{cont}|
  \le \frac{\varepsilon_{pade}}{S \cdot dt} + \varepsilon_q
     + \frac{\sigma\sqrt{3}}{\sqrt S}$$

| Term | Value | Source |
|------|-------|--------|
| $\varepsilon_{pade}$ | $\le 0.67$ | Padé (1,1) maximum absolute error |
| $\varepsilon_q$ | $2^{-64} \approx 5.4\times10^{-20}$ | Q32.64 quantization step |
| $\sigma$ | $\approx 0.07$ | Std. dev. across 3 perturbed axes |
| $S$ | 2000 | Default shadow steps |
| $dt$ | $2^{54}$ raw $= 2^{-10}$ yr | `DEFAULT_DT` |

Each term is plausible; none is derived from a checked model.

### Spectrum

The sketch asserts the f64 QR spectrum deviates from Q32.64 by at most
$\kappa(J)\cdot\varepsilon_q$. This is a standard conditioning heuristic, not a
theorem about this implementation.

## Gap status

| # | Gap | File | Status |
|---|-----|------|--------|
| 1 | $\lvert\lambda_{disc}-\lambda_{cont}\rvert$ error bound | [`gap1_discrete_lyapunov_bound.md`](gap1_discrete_lyapunov_bound.md) | **Open** |
| 2 | Positive $\lambda$ lower bound | [`gap2_positive_lambda_certification.md`](gap2_positive_lambda_certification.md) | **Empirical** ($\lambda \approx 0.7\,\text{yr}^{-1}$) |
| 3 | Full spectrum in Q32.64 | [`gap3_q3264_lyapunov_spectrum.md`](gap3_q3264_lyapunov_spectrum.md) | **Empirical** |
| 4 | Kaplan–Yorke entropy bound | [`gap4_kaplan_yorke_entropy.md`](gap4_kaplan_yorke_entropy.md) | **Open** |
| 5 | Shadow-orbit bias constant | [`gap5_shadow_orbit_bias.md`](gap5_shadow_orbit_bias.md) | **Open** |
| 6 | Lipschitz constant of $\lambda$ | [`gap6_lipschitz_lambda.md`](gap6_lipschitz_lambda.md) | **Open** |

## Kani harnesses

`proofs/kani/lyapunov_proofs.rs` (deleted 2026-12-02, see TODO.md "Cleanup") contains sketches with the same names as
three harnesses in `kelvin-kdf/src/lyapunov.rs`. **The sketches are templates**
(not compiled; do not cite them). The `kelvin-kdf` versions run and verify
(2026-12-02; `verify_pade_ln_bound` was corrected, see `HARNESS_REVIEW.md`).

What *does* run is a set of arithmetic harnesses over the quantities the
estimator manipulates, in `C2_verify_lyapunov_spectrum.rs` and
`verify_lyapunov_spectrum.rs` (included by `kelvin-core/src/kani_harnesses.rs`):

| Harness | What it checks |
|---------|----------------|
| `verify_lyapunov_spectrum_comprehensive` | Padé ratio $(x-1)/(x+1) \in [0,1]$ for $x \in [1,2]$ |
| `verify_lyapunov_division` | $\lambda = \ln r / t \in [0, \ln r]$ for $t \ge 2^{54}$ |
| `verify_lyapunov_error_bounds` | quantization term is below one raw unit |
| `verify_lyapunov_quantization` | $1 / t = 0$ in raw units for $t \ge 2^{54}$ |
| `verify_shadow_orbit_bias` | bias budget is below the accumulated time |
| `verify_perturbation_in_range` | the $2^{40}$ perturbation is positive and $< 1.0$ |

None of these certifies $\lambda > 0$, the spectrum, or $D_{KY}$.

## References

- [`../../../proofs/lean/src/KelvinProofs/`](../../../proofs/lean/src/KelvinProofs/) (Lean modules — none model the Lyapunov estimator)
- `kelvin-core/src/reference.rs` (f64 placeholder)
- [`../PROOF_INDEX.md`](../PROOF_INDEX.md)

## See also

- [PROOF_INDEX.md](../PROOF_INDEX.md)
- [C2 gap documents](.)
- [Lean proofs](../../../proofs/lean/README.md)

## Work log (from TODO.md)

Moved verbatim from [TODO.md](../../../TODO.md) on 2026-12-04 (Q22); TODO.md keeps the
open items and a one-paragraph status.

### TODO item 1 — C2, Lyapunov spectrum

- Integrate `lyapunov_proofs.rs` into `kelvin-kdf` under `#[cfg(kani)]`.
- Formalise the Padé error bound against a reference `ln`.
- Alternatively, state the discrete-vs-continuous bound as an assumption and
  document it as such.
- Found (2026-12-01): the `ln(10)` constant in `LyapunovEstimator::estimate`
  (`kelvin-kdf/src/lyapunov.rs`, `Fixed::from_parts(2, 0x4D763776AAA2C000)`) is
  above the true `ln(10)` by about 4,004 raw units (2.2e-16); it looks like an
  `f64` value rounded up. The comment says the estimate always underestimates
  `ln(ratio)` (fail-closed). That holds for the other parts:
  - Padé `2(x-1)/(x+1) ≤ ln x` for `x ≥ 1`: with `z = (x-1)/(x+1)`,
    `ln x = 2(z + z³/3 + z⁵/5 + …)`, and every term is non-negative
    (argument, not machine-checked: the Lean suite has no real `ln`);
  - `x /= 10` and the final division both round down, and Padé increases
    with `x`, so rounding only lowers the estimate.

  It fails for the constant: for a ratio just above a power of ten (≥ 100),
  the Padé error `≈ δ³/12` at `x = 1 + δ` can be smaller than `k · 2.2e-16`, so the
  estimate exceeds `ln(ratio)` by at most `k · 2.2e-16`. The effect on the
  Lyapunov time is at most about one step.
- Proved (2026-12-01, `LyapunovLn.lean`): the integer parts of that argument.
  `2 * num` is exact, the Padé term is `⌊2(x-1)·2^64/(x+1)⌋` and so at most
  the exact value, it never decreases as `x` grows, and `k` divisions by 10
  leave exactly `⌊ratio / 10^k⌋`. So the estimate is at most
  `k·c + Padé(ratio / 10^k)`. Padé ≤ ln stays in prose (no real `ln` in
  the Lean library).
- Fixed (2026-12-02): the constant is now the floor of `ln(10) · 2^64`,
  `Fixed::from_parts(2, 0x4D763776AAA2B05B)` (computed to 60 digits), in
  `LyapunovEstimator::estimate` and in the two Kani harnesses that compare
  against it. With it, the estimate is at most `ln(ratio)` up to the Padé
  argument above. `min_chaos_steps` can change by one step for configurations
  whose ratio is just above a power of ten. Workspace tests (release): 463
  passed, 0 failed; Clippy clean.
- Tested (2026-12-02): the `ln` computation is now its own function,
  `ln_estimate` in `kelvin-kdf/src/lyapunov.rs` (same code, called by
  `estimate`). `kelvin-kdf/src/lyapunov_ln_tests.rs` checks it in two ways:
  - Against the Lean model, bit for bit. The test computes the model's closed
    form `k·c + ⌊2(x - S)·S / (x + S)⌋`, with `x = ⌊r / 10^k⌋` and `k` the
    least count with `x ≤ 10·S`, in plain integers. It matches on edge cases
    (every `10^k·S ± 1`, `i128::MAX`), on the 574 table ratios and on 100,000
    pseudo-random ratios across every `k`.
  - Against `⌊ln(r / 2^64)·2^64⌋`, computed to 80 digits by
    `scripts/lyapunov_ln_reference.py` into `lyapunov_ln_reference.rs`.
    The estimate never exceeds it on any of the 574 ratios (just above 1.0
    and around every power of ten that fits, plus 400 random ones). The
    tightest rows are just above 1.0, at a margin of 0 raw units after the
    floor.
  - As a control, the same model with the old constant (`0x…C000`) exceeds
    the reference on 85 of the 574 rows, by up to 72,078 raw units.

  This checks the combined claim "estimate ≤ ln" on these ratios only;
  Padé ≤ ln is still not proved. Workspace tests (`cargo test --workspace
  --exclude kelvin-fuzz`): 469 passed, 0 failed, 16 ignored.
- Found (2026-12-02): `cargo clippy -p kelvin-kdf --all-targets -D warnings`
  (clippy 0.1.99, host) fails on `origin/dev` at `dbee23b`, in test code
  this change does not touch: two `unusual_byte_groupings` in
  `kelvin-kdf/src/config.rs` (lines 932 and 949) and five lints in
  `kelvin-kdf/src/orbital_state.rs` (lines 808 to 871). Not fixed here:
  other sessions are working on those files.
- Proved (2026-12-03, Q15, `proofs/lean/src/KelvinProofs/LnBound.lean`,
  37 theorems, no Mathlib, `check.sh` passes with 167 theorems): the `ln`
  estimate never exceeds `ln`.
  - How `ln` is stated: the Lean library has no reals, so `y ≤ ln x` is the
    `Rat` proposition `LnGe x y := ∀ N, Σ_{n≤N} yⁿ/n! ≤ x` (every Taylor
    partial sum of `exp y` is at most `x`). For `y ≥ 0` the partial sums
    increase to `exp y`, so this is exactly `exp y ≤ x`; that equivalence
    (the definition of `exp` by its series) is the only step outside Lean.
    No limit or approximation is used inside the proofs.
  - `pade_lnGe`: `2(X-1)/(X+1) ≤ ln X` for every rational `X ≥ 1`, from
    `E_N(2z)(1-z) + z·T_N(2z) ≤ 1+z` (`z = (X-1)/(X+1)`, induction on `N`).
  - `padeRaw_lnGe`: the term as the code computes it (`padeRaw`, Q32.64,
    rounded down) satisfies `padeRaw x / 2^64 ≤ ln(x / 2^64)` for every raw
    `x ≥ 2^64`.
  - `lnTen_lnGe`: `0x2_4D763776AAA2B05B / 2^64 ≤ ln 10`, from the tail bound
    `E_N(w) ≤ E_40(w) + T_40(w)` (`2w ≤ 41`) and one exact rational
    computation checked by the kernel (`decide +kernel`, not `native_decide`).
    The margin is about `3.6e-19`; the tail term is about `4e-34`.
  - `lnGe_add`: `u ≤ ln a ∧ v ≤ ln b → u + v ≤ ln(ab)`, via the binomial
    identity `T_n(u+v) = Σ_i T_i(u)T_{n-i}(v)` and
    `E_N(u+v) ≤ E_N(u)·E_N(v)`.
  - `estimate_lnGe`: for every raw ratio `r` and `k` with `⌊r/10^k⌋ ≥ 2^64`,
    `(k·c + padeRaw ⌊r/10^k⌋) / 2^64 ≤ ln(r / 2^64)`. `loop_keeps_ge_one`
    shows the Rust loop always stops with `⌊r/10^k⌋ ≥ 2^64` when
    `r > 2^64` (for `r ≤ 2^64` the code returns 0).
  - Not covered: the Rust code is tied to the model by the bit-for-bit test
    above, not by a proof; the Q32.64 additions are modelled as exact (no
    `i128` overflow: `k ≤ 18`, sum below `45·2^64`); and the Lyapunov
    spectrum (the rest of C2) is not proved.
  - Reading taken (Q15 asked for "a real-valued ln bound without Mathlib"):
    the Taylor-partial-sum characterisation of `exp` was chosen over an
    `atanh`-series definition of `ln`, because with the latter Padé ≤ ln is
    true by definition (Padé is its first term) and says nothing.
