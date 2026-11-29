# C1 Gap 6: Hartley vs Min-Entropy

> **Machine-checked status:** see [PROOF_INDEX.md](../PROOF_INDEX.md). The label
> below states what is actually established. The surrounding text is the written
> argument; it is not a proof unless the label says so.

> **Status:** Open. No machine-checked relation between Hartley and min-entropy for this system.

> **Withdrawn (2026-11-29):** the `k_step` figures below, and the bound
> `δ ≤ 0.0280`, which was derived from the withdrawn ε-bound
> ([gap 4](gap4_epsilon_bound.md)). The text is kept as a record of the argument.

> **Date:** 2026-05-30
> **Conjecture:** C1 — Fixed-Point Information Loss (Irreversibility)
> **Prerequisites:** Gap 2 (uniformity), Gap 4 (ε-bound), both withdrawn

---

## 1. Theorem Statement

**Theorem (Hartley–Min-Entropy Bound for Φ):**
Let `Φ: X → X` be the Verlet step map on the finite state space `X = (ℤ/2^128)^(6N)` with per-step information loss `k_step`. Let `P_S` be the preimage distribution after `S` steps: for any output state `y`, the probability that a uniformly random input `x` maps to `y` is `p_S(y) = |Φ^(−S)({y})| / |X|`. Then:

$$H_{\min}(P_S) \geq H_0(P_S) - δ$$

where:
- `H₀(P_S) = log₂(supp(P_S))` is the Hartley entropy (log of support size)
- `H∞(P_S) = −log₂(max_y p_S(y))` is the min-entropy
- `δ = log₂(max_y |Φ^(−S)({y})| / avg_y |Φ^(−S)({y})|)` is the uniformity deviation (max-to-average preimage ratio)
- The deviation `δ` is bounded by `δ ≤ log₂(1 + ε) ≈ 0.0280` where `ε = 1 / log₂(MAX/MIN)`

> **Correction (2026-10-10):** the previous revision wrote the δ
> definition with the max-scope `y` leaking into the denominator
> (ill-formed) and gave 0.0197 (missing the 1/ln 2 factor — see §2.3).

For the standard 5-body Verlet configuration, **δ ≤ 0.0280**, giving:

$$\boxed{H_{\min}(P_S) \geq H_0(P_S) - 0.0280}$$

**Physical interpretation:** The preimage distribution after `S` steps is nearly uniform — the most likely preimage has at most `2^δ ≈ 1.014` more weight than the average.

---

## 2. Proof

### 2.1 Entropy Definitions

| Entropy | Definition | Meaning | For Uniform Distribution |
|---------|-----------|---------|--------------------------|
| Hartley `H₀` | `H₀(P) = log₂(|{x : p(x) > 0}|)` | Support size | `log₂(|X|)` |
| Min-entropy `H∞` | `H∞(P) = −log₂(max_x p(x))` | Worst-case unpredictability | `log₂(|X|)` = `H₀` |
| Difference `δ` | `δ = H₀ − H∞` | Uniformity deviation | 0 |

For any distribution `P`, the inequality `H∞ ≤ H₀` always holds (min-entropy never exceeds the log of support size). The gap `δ` measures how far the distribution is from uniform:

$$δ = \log_2\left( \frac{\max_y p(y)}{\bar{p}} \right)$$

where `\bar{p} = 1 / |supp(P)|` is the mean probability mass.

### 2.2 The Preimage Distribution

After `S` steps, the preimage set for a target `y` is:

$$P_S(y) = \{x \in X : Φ^S(x) = y\}$$

For a uniformly random initial state `x`, the output distribution is:

$$p_S(y) = \frac{|Φ^{-S}(\{y\})|}{|X|}$$

The Hartley entropy of the output distribution equals the log of the number of states reachable in `S` steps: `H₀(P_S) ≈ log₂(|X| / |A|)` where `A` is the attractor (see Gap 3).

### 2.3 Bounding the Uniformity Deviation

The ratio between the largest and average preimage size is:

$$\frac{\max_y p_S(y)}{\bar{p}} = \frac{\max_y |Φ^{-S}(\{y\})|}{\text{avg}_y |Φ^{-S}(\{y\})|}$$

From the finite-state pigeonhole argument (Gap 3), single-division preimage sizes grow with the denominator (true width ≈ den²/C, up to ~2^40.6 at MAX — see gap1's 2026-10-10 correction, not the old 8M figure).

The ratio of maximum to average preimage is bounded by the fraction of inputs in the "resolving" regime of the division (Gap 4):

$$δ \leq \log_2\left(1 + \frac{1}{\log_2(\text{MAX/MIN})}\right) \approx 0.0280$$

> **Correction (2026-10-10):** the previous revision wrote `≈ 0.0197`,
> dropping the `1/ln 2 ≈ 1.4427` factor between natural and binary log
> (`\ln(1.0196)/\ln 2 ≈ 0.0280`). The conclusion below is updated
> accordingly (0.02 → 0.03 bits); the qualitative point — essentially
> uniform — is unaffected.

### 2.4 Explicit Bound

For the standard configuration with `Δ = 2^−64`, `MIN = 2^36`, `MAX = 8·10^6 · 2^64`:

$$δ \leq \log_2\left(1 + \frac{1}{\log_2(8·10^6 · 2^64 / 2^36)}\right) = \log_2(1.0196) \approx 0.0280$$

Therefore:

$$H_{\min}(P_S) \geq H_0(P_S) - 0.0280$$

The min-entropy is within 0.03 bits of the Hartley entropy — the preimage distribution is essentially uniform.

---

## 3. Implications for the C1 Security Argument

### 3.1 Information Loss in Meaningful Units

The C1 claim that "the simulation loses `k_step` bits of information per step" uses Hartley entropy (`log₂` of preimage size). The security implications (quantum adversary advantage bounds) use **min-entropy** because security is defined against the worst-case preimage, not the average.

Gap 6 proves that these two measures are nearly identical:

| Measure | Value | Uncertainty |
|---------|-------|-------------|
| Hartley `H₀` (per-step loss) | `k_step = 40 bits` | Used in analysis |
| Min-entropy `H∞` (per-step loss) | `k_step − δ ≈ 39.98 bits` | Used in security bounds |
| Relative difference | `δ / k_step ≈ 0.05%` | Negligible |

### 3.2 The reduction is:

$$Adv(A) ≤ negl(n) + 2^{−H_{min}(P_S)/2} ≈ negl(n) + 2^{−(H_0(P_S) − δ)/2}$$

The factor `2^{δ/2} ≈ 2^{0.01} ≈ 1.007` represents a negligible (0.7%) tightening of the security bound when switching from Hartley to min-entropy.

---

## 4. Where C1 actually stands

| # | Gap | Status |
|---|-----|--------|
| 1 | `k_op >= 1` bit Shannon derivation | Withdrawn |
| 2 | Uniformity of `dist_cubed` | Withdrawn |
| 3 | Cumulative loss saturation | Open |
| 4 | epsilon-bound `k_op >= 1 - epsilon` | Withdrawn |
| 5 | Error independence (Lemma A3) | Empirical / assumption |
| 6 | Hartley vs min-entropy | Open |

C1 is **not** resolved: no machine-checked artifact establishes an entropy
statement. The other gaps are distributed across C2-C5.

---

## 5. References

1. `documentation/formal_verification/C1/gap1_kop_shannon_bound.md` (Shannon derivation)
2. `documentation/formal_verification/C1/gap2_uniform_distribution.md` (uniformity)
3. `documentation/formal_verification/C1/gap3_saturation_bound.md` (saturation)
4. `documentation/formal_verification/C1/gap4_epsilon_bound.md` (ε-bound)
5. `documentation/formal_verification/C1/gap5_error_independence.md` (independence)
6. Renyi, A. (1961). "On Measures of Entropy and Information." *Proc. 4th Berkeley Symp. Math. Stat. Prob.*, 1, 547–561. — Hartley and min-entropy definitions.

---

## See Also

- [C1 Proof Sketch](readme.md)
