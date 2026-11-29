/-
# When `G / dist_cubed` fits in Q32.64

`Div` keeps only the low 128 bits of the quotient (`kelvin-core/src/fixed_math.rs`).
This module says for which divisors the quotient used by
`compute_accelerations`, `g / (dist_sq * dist_sq.sqrt())`, fits in an `i128`.

## What is proved, for the default `G`

* the quotient fits exactly when `dist_cubed ≥ 79` raw units
  (`default_g_fits_iff`);
* that holds for every `dist_sq ≥ 48,441,734` raw units
  (`default_g_fits_of_dist_sq`), and the threshold is sharp
  (`default_g_threshold_sharp`);
* the default softening only guarantees `dist_sq ≥ 2^24` raw units, which is
  below the threshold: there the quotient needs 130 bits
  (`default_softening_too_small`), and at `dist_sq = 2^25` the low 128 bits read
  as a negative number (`default_g_wraps_negative`);
* a softening of at least `2^45` raw units (twice the default) keeps
  `dist_sq` above the threshold, provided the squared length is added without
  overflow (`doubled_softening_suffices`).

## What is not proved

* that a trajectory ever brings two bodies that close;
* anything about overflow of `dist_sq`, `dist_cubed` or the later products;
* that the Rust loops compute `divMag`, `mulMag` and the square root as
  specified here (compared by reading).
-/
import KelvinProofs.RoundingLoss

namespace KelvinProofs.QuotientRange

open KelvinProofs.RoundingLoss

/-- Magnitudes that fit in a non-negative `i128`. -/
def Fits (q : Nat) : Prop := q < 2 ^ 127

/-- `r` is the raw square root of the raw value `t`: `Fixed::sqrt` returns
`floor(sqrt(t * 2^64))`. -/
def IsSqrt (r t : Nat) : Prop := r * r ≤ t * scale ∧ t * scale < (r + 1) * (r + 1)

theorem fits_iff {g d : Nat} (hd : 0 < d) :
    Fits (divMag g d) ↔ g * scale < 2 ^ 127 * d := by
  unfold Fits divMag
  exact Nat.div_lt_iff_lt_mul hd

/-- With the default `G`, the quotient fits exactly from 79 raw units up. -/
theorem default_g_fits_iff {d : Nat} (hd : 0 < d) :
    Fits (divMag defaultG d) ↔ 79 ≤ d := by
  rw [fits_iff hd]
  have low : 2 ^ 127 * 78 ≤ defaultG * scale := by decide
  have high : defaultG * scale < 2 ^ 127 * 79 := by decide
  constructor
  · intro h
    apply Decidable.byContradiction
    intro hlt
    have : 2 ^ 127 * d ≤ 2 ^ 127 * 78 := Nat.mul_le_mul_left _ (by omega)
    omega
  · intro h
    exact Nat.lt_of_lt_of_le high (Nat.mul_le_mul_left _ h)

/-- A larger squared distance has at least as large a square root. -/
theorem sqrt_mono {r₀ r t₀ t : Nat} (h₀ : IsSqrt r₀ t₀) (h : IsSqrt r t)
    (ht : t₀ ≤ t) : r₀ ≤ r := by
  apply Decidable.byContradiction
  intro hlt
  have hle : r + 1 ≤ r₀ := by omega
  have h1 : (r + 1) * (r + 1) ≤ r₀ * r₀ := Nat.mul_le_mul hle hle
  have h2 : t₀ * scale ≤ t * scale := Nat.mul_le_mul_right _ ht
  have h3 := h₀.1
  have h4 := h.2
  omega

theorem mulMag_mono {a b c d : Nat} (hab : a ≤ b) (hcd : c ≤ d) :
    mulMag a c ≤ mulMag b d := by
  unfold mulMag
  exact Nat.div_le_div_right (Nat.add_le_add_right (Nat.mul_le_mul hab hcd) _)

/-- Smallest raw `dist_sq` whose quotient fits. -/
def threshold : Nat := 48441734

theorem sqrt_threshold : IsSqrt 29893013725362 threshold := by
  unfold IsSqrt
  decide

/-- Every squared distance from the threshold up gives a quotient that fits. -/
theorem default_g_fits_of_dist_sq {t r : Nat} (ht : threshold ≤ t)
    (hr : IsSqrt r t) : Fits (divMag defaultG (mulMag t r)) := by
  have hroot := sqrt_mono sqrt_threshold hr ht
  have base : mulMag threshold 29893013725362 = 79 := by decide
  have h79 : 79 ≤ mulMag t r := base ▸ mulMag_mono ht hroot
  exact (default_g_fits_iff (by omega)).mpr h79

/-- One raw unit below the threshold the quotient does not fit. -/
theorem default_g_threshold_sharp :
    IsSqrt 29893013416816 (threshold - 1) ∧
      mulMag (threshold - 1) 29893013416816 = 78 ∧
      ¬ Fits (divMag defaultG 78) := by
  unfold IsSqrt Fits
  decide

/-- With the default softening (`2^44` raw), two bodies at the same position
give `dist_sq = 2^24`, `dist_cubed = 16`, and a quotient that needs 130 bits, so
that even its low 128 bits differ from it. -/
theorem default_softening_too_small :
    mulMag (2 ^ 44) (2 ^ 44) = 2 ^ 24 ∧
      IsSqrt (2 ^ 44) (2 ^ 24) ∧
      mulMag (2 ^ 24) (2 ^ 44) = 16 ∧
      2 ^ 129 ≤ divMag defaultG 16 := by
  unfold IsSqrt
  decide

/-- At `dist_sq = 2^25` the bits that `Div` keeps have the sign bit set, so a
positive `g / dist_cubed` comes out negative. -/
theorem default_g_wraps_negative :
    IsSqrt 24879108095803 (2 ^ 25) ∧
      mulMag (2 ^ 25) 24879108095803 = 45 ∧
      2 ^ 127 ≤ divMag defaultG 45 % 2 ^ 128 := by
  unfold IsSqrt
  decide

/-- With a softening of at least `2^45` raw units the quotient always fits. The
hypothesis on `t` says that `dist_sq` is the squared length plus the squared
softening, without overflow. -/
theorem doubled_softening_suffices {s lenSq t r : Nat} (hs : 2 ^ 45 ≤ s)
    (ht : t = lenSq + mulMag s s) (hr : IsSqrt r t) :
    Fits (divMag defaultG (mulMag t r)) := by
  have base : threshold ≤ mulMag (2 ^ 45) (2 ^ 45) := by decide
  have hsq := mulMag_mono hs hs
  exact default_g_fits_of_dist_sq (by omega) hr

end KelvinProofs.QuotientRange
