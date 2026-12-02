/-
# The `ln` estimate of `LyapunovEstimator::estimate` (open item C2)

`kelvin-kdf/src/lyapunov.rs` estimates `ln(ratio)` in Q32.64 by dividing the
ratio by 10 until it is at most 10, adding a constant `c ≈ ln 10` per division,
and finishing with the Padé form `2(x - 1)/(x + 1)`. Its comment claims the
estimate never exceeds `ln(ratio)` (fail-closed).

## What is proved (integers only)

* `2 * num` is exact in Q32.64 (`mul_two_exact`), so the Padé term is computed
  as `⌊2(x - 1)·2^64 / (x + 1)⌋` in raw units (`padeRaw_eq`), which is at most
  the exact Padé value (`padeRaw_le_exact`);
* the computed Padé term never decreases as `x` grows (`padeRaw_monotone`);
* `k` divisions by 10 leave exactly `⌊ratio / 10^k⌋` (`divide_by_ten_iter`).

So the estimate is at most `k·c + Padé(ratio / 10^k)` with exact arithmetic.

## What is not proved

* `Padé(x) ≤ ln x` for `x ≥ 1`. With `z = (x - 1)/(x + 1)`,
  `ln x = 2(z + z³/3 + z⁵/5 + …)`, whose terms are all non-negative; this needs
  real numbers, which this library does not have (no Mathlib).
* `c ≤ ln 10`. The code now uses the floor of `ln(10) · 2^64` (checked to 60
  digits outside Lean). The earlier constant was about 4,004 raw units too high,
  and the estimate could then exceed `ln(ratio)` by up to `k · (c - ln 10)`
  (TODO item 1).
-/
import KelvinProofs.RoundingLoss

namespace KelvinProofs.LyapunovLn

open KelvinProofs.RoundingLoss

/-- Multiplying by `2.0` in Q32.64 is exact: the rounding term adds nothing. -/
theorem mul_two_exact (n : Nat) : mulMag (2 * scale) n = 2 * n := by
  unfold mulMag
  have h : 2 * scale * n + 2 ^ 63 = 2 * n * scale + 2 ^ 63 := by
    rw [Nat.mul_assoc, Nat.mul_comm scale n, ← Nat.mul_assoc]
  rw [h, Nat.add_comm, Nat.add_mul_div_right _ _ scale_pos]
  have : 2 ^ 63 / scale = 0 := by decide
  omega

/-- The Padé term as the code computes it, for a raw `x ≥ 1.0`:
`two * (x - 1) / (x + 1)`. -/
def padeRaw (x : Nat) : Nat := divMag (mulMag (2 * scale) (x - scale)) (x + scale)

theorem padeRaw_eq (x : Nat) :
    padeRaw x = 2 * (x - scale) * scale / (x + scale) := by
  unfold padeRaw divMag
  rw [mul_two_exact]

/-- Rounding only lowers it: `padeRaw x ≤ 2(x - 1)/(x + 1)` exactly. -/
theorem padeRaw_le_exact (x : Nat) :
    padeRaw x * (x + scale) ≤ 2 * (x - scale) * scale := by
  rw [padeRaw_eq]
  exact Nat.div_mul_le_self _ _

/-- The exact-floor Padé term never decreases as `x` grows, for any scale `S`. -/
theorem pade_floor_monotone {S x y : Nat} (hS : 0 < S) (hx : S ≤ x) (hxy : x ≤ y) :
    2 * (x - S) * S / (x + S) ≤ 2 * (y - S) * S / (y + S) := by
  obtain ⟨a, rfl⟩ := Nat.exists_eq_add_of_le hx
  obtain ⟨b, rfl⟩ := Nat.exists_eq_add_of_le hxy
  rw [Nat.add_sub_cancel_left, show S + a + b - S = a + b by omega,
    show S + a + b + S = S + (a + b) + S by omega]
  rw [Nat.le_div_iff_mul_le (by omega)]
  generalize hq : 2 * a * S / (S + a + S) = q
  have h1 : q * (S + a + S) ≤ 2 * a * S := by
    rw [← hq]; exact Nat.div_mul_le_self _ _
  -- q ≤ 2 S
  have h2 : q ≤ 2 * S := by
    rw [← hq]
    apply Nat.div_le_of_le_mul
    have : a ≤ S + a + S := by omega
    have := Nat.mul_le_mul_left (2 * S) this
    calc 2 * a * S = 2 * S * a := by rw [Nat.mul_right_comm]
      _ ≤ 2 * S * (S + a + S) := this
      _ = (S + a + S) * (2 * S) := Nat.mul_comm _ _
  have h3 : q * b ≤ 2 * S * b := Nat.mul_le_mul_right _ h2
  have e1 : q * (S + (a + b) + S) = q * (S + a + S) + q * b := by
    rw [show S + (a + b) + S = S + a + S + b by omega, Nat.mul_add]
  have e2 : 2 * (a + b) * S = 2 * a * S + 2 * S * b := by
    rw [Nat.mul_add, Nat.add_mul, Nat.mul_right_comm 2 b S]
  rw [e1, e2]
  omega

/-- So the Padé term as computed never decreases as `x` grows (for `x ≥ 1.0`). -/
theorem padeRaw_monotone {x y : Nat} (hx : scale ≤ x) (hxy : x ≤ y) :
    padeRaw x ≤ padeRaw y := by
  rw [padeRaw_eq, padeRaw_eq]
  exact pade_floor_monotone scale_pos hx hxy

/-- The loop's `x /= ten` is `Div` by the integer 10: `⌊x / 10⌋` raw. -/
theorem divide_by_ten (x : Nat) : divMag x (10 * scale) = x / 10 :=
  divMag_integer x 10

/-- `k` divisions by 10 leave exactly `⌊ratio / 10^k⌋`. -/
theorem divide_by_ten_iter (k r : Nat) :
    Nat.repeat (fun x => x / 10) k r = r / 10 ^ k := by
  induction k with
  | zero => rw [Nat.pow_zero, Nat.div_one]; rfl
  | succ k ih =>
    show Nat.repeat (fun x => x / 10) k r / 10 = r / 10 ^ (k + 1)
    rw [ih, Nat.div_div_eq_div_mul, Nat.pow_succ]

end KelvinProofs.LyapunovLn
