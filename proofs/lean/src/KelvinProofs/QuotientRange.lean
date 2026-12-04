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

## The floor in `compute_accelerations` (TODO item 9)

* for any `G`, a mass `H ≥ 1.0` with `G * H` in range, any mass `m ≤ H`, and a
  divisor at least `(G * H) / 2^63 + 1`, both `G / D` and `(G / D) * m` fit
  (`floor_mul_fits`);
* with the default `G`, `G * H` is in range for masses up to 100
  (`default_g_mass_fits`), and the hypothesis cannot be dropped in general
  (`g_mass_can_overflow`).

## Each pair and the sum (Q11)

* with the extra divisor term `G·H·|dx|_max / 2^s + 1` (or its saturation), one
  pair's acceleration component is below `2^(s+65)` raw (`pair_accel_le`,
  `accel_component_fits`), and fewer than `2^k` such terms sum to below `2^127`
  (`sum_natAbs_lt`), so with `s = 62 - k` the accumulation fits.

## What is not proved

* that a trajectory ever brings two bodies that close;
* overflow of `dist_sq` or `dist_cubed` themselves: the Rust code detects it
  and gives that pair no force (tested, not modelled here);
* that `Fixed::mul` on signed values has the magnitude `mulMag` of the
  magnitudes (compared by reading);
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

/-! ## The floor used by `compute_accelerations` (TODO item 9)

`min_dist_cubed` takes `gm`, the raw magnitude of `G` times the heavier mass of
the pair (at least `1.0`), and returns `gm / 2^63 + 1`. The divisor is the larger
of `dist_cubed` and that floor. -/

/-- The floor computed by `min_dist_cubed`: `(gm >> 63) + 1`. -/
def floorOf (gm : Nat) : Nat := gm / 2 ^ 63 + 1

theorem floorOf_pos (gm : Nat) : 0 < floorOf gm := by
  unfold floorOf; omega

/-- If `gm` fits, the floor is at most `2^64` raw (`1.0`). -/
theorem floorOf_le {gm : Nat} (h : gm < 2 ^ 127) : floorOf gm ≤ 2 ^ 64 := by
  unfold floorOf
  have : gm / 2 ^ 63 < 2 ^ 64 := by
    rw [Nat.div_lt_iff_lt_mul (by decide)]
    have : (2:Nat) ^ 64 * 2 ^ 63 = 2 ^ 127 := by decide
    omega
  omega

/-- The quotient never exceeds its product with a factor of at least `1.0`. -/
theorem le_mulMag {q h : Nat} (hh : scale ≤ h) : q ≤ mulMag q h := by
  unfold mulMag
  rw [Nat.le_div_iff_mul_le scale_pos]
  have := Nat.mul_le_mul_left q hh
  omega

/-- **The floor works.** Let `H ≥ 1.0` be the heavier mass, `m ≤ H` either mass,
and suppose `G * H` fits (`hgm`). For every divisor `D` at least the floor, the
quotient `G / D` fits, and so does its product with `m`. -/
theorem floor_mul_fits {G H m D : Nat} (hH : scale ≤ H) (hm : m ≤ H)
    (hgm : mulMag G H < 2 ^ 127) (hD : floorOf (mulMag G H) ≤ D) :
    Fits (divMag G D) ∧ Fits (mulMag (divMag G D) m) := by
  -- names for the quantities
  have hf0 := floorOf_pos (mulMag G H)
  have hf64 := floorOf_le hgm
  -- (1) gm + 1 ≤ 2^63 * f
  have h1 : mulMag G H < 2 ^ 63 * floorOf (mulMag G H) :=
    Nat.lt_mul_div_succ _ (by decide)
  -- (2) G * H + 2^63 < scale * (gm + 1)
  have h2 : G * H + 2 ^ 63 < scale * (mulMag G H + 1) :=
    Nat.lt_mul_div_succ _ scale_pos
  -- (3) q * D ≤ G * scale, hence q * f ≤ G * scale
  have h3 : divMag G D * D ≤ G * scale := Nat.div_mul_le_self _ _
  have h4 : divMag G D * floorOf (mulMag G H) ≤ G * scale :=
    Nat.le_trans (Nat.mul_le_mul_left _ hD) h3
  -- (5) (q * H + 2^63) * f < 2^191 * f
  generalize hq : divMag G D = q at h3 h4 ⊢
  generalize hg : mulMag G H = gm at h1 h2 h4 hgm hf0 hf64 hD ⊢
  generalize hfv : floorOf gm = f at h1 h4 hf0 hf64 hD ⊢
  have h5 : q * H * f ≤ G * scale * H := by
    have := Nat.mul_le_mul_right H h4
    calc q * H * f = q * f * H := by rw [Nat.mul_right_comm]
      _ ≤ G * scale * H := this
  have h6 : G * scale * H = scale * (G * H) := by
    rw [Nat.mul_comm G scale, Nat.mul_assoc]
  have h7 : scale * (G * H + 2 ^ 63) < scale * (scale * (gm + 1)) :=
    Nat.mul_lt_mul_of_pos_left h2 scale_pos
  have h8 : scale * (gm + 1) ≤ scale * (2 ^ 63 * f) :=
    Nat.mul_le_mul_left _ (by omega)
  have h9 : scale * (scale * (2 ^ 63 * f)) = 2 ^ 191 * f := by
    unfold scale
    rw [← Nat.mul_assoc, ← Nat.mul_assoc]
  have h10 : scale * (scale * (gm + 1)) ≤ scale * (scale * (2 ^ 63 * f)) :=
    Nat.mul_le_mul_left _ h8
  have h11 : 2 ^ 63 * f ≤ scale * 2 ^ 63 := by
    unfold scale
    rw [Nat.mul_comm (2 ^ 64)]
    exact Nat.mul_le_mul_left _ hf64
  have key : (q * H + 2 ^ 63) * f < 2 ^ 191 * f := by
    rw [Nat.add_mul]
    have e1 : scale * (G * H + 2 ^ 63) = scale * (G * H) + scale * 2 ^ 63 :=
      Nat.mul_add _ _ _
    omega
  have hlt : q * H + 2 ^ 63 < 2 ^ 191 := Nat.lt_of_mul_lt_mul_right key
  have hmul : mulMag q H < 2 ^ 127 := by
    unfold mulMag scale
    rw [Nat.div_lt_iff_lt_mul (by decide)]
    have : (2:Nat) ^ 127 * 2 ^ 64 = 2 ^ 191 := by decide
    omega
  refine ⟨?_, ?_⟩
  · exact Nat.lt_of_le_of_lt (le_mulMag hH) hmul
  · exact Nat.lt_of_le_of_lt (mulMag_mono (Nat.le_refl q) hm) hmul

/-- With the default `G` and masses up to 100, `G * H` fits, so the floor
applies. -/
theorem default_g_mass_fits {H : Nat} (hH : H ≤ 100 * scale) :
    mulMag defaultG H < 2 ^ 127 := by
  have := mulMag_mono (Nat.le_refl defaultG) hH
  have : mulMag defaultG (100 * scale) < 2 ^ 127 := by decide
  omega

/-- The bound on `G * H` cannot be dropped: `mulMag G H` is the product the Rust
code computes, and above `2^127` it no longer fits in Q32.64. -/
theorem g_mass_can_overflow : ¬ mulMag (2 ^ 127 - 1) (2 * scale) < 2 ^ 127 := by
  decide

/-! ## Each pair and the sum (Q11, TODO item 9)

The floor above bounds `G / D` and its product with a mass, but not the product
with the separation `dx`, nor the sum over pairs. `compute_accelerations` now
also takes `D ≥ G·H·|dx|_max / 2^s + 1` with `s = 62 - k`, `2^k > n - 1`, and
gives pairs whose separation overflows no force. -/

/-- A component whose rounded square fits (no overflow in `dist_sq`) is below
`2^96` raw. -/
theorem lt_of_sq_fits {A : Nat} (h : mulMag A A < 2 ^ 127) : A < 2 ^ 96 := by
  apply Decidable.byContradiction
  intro hA
  have hA' : 2 ^ 96 ≤ A := by omega
  have h2 : mulMag (2 ^ 96) (2 ^ 96) ≤ mulMag A A := mulMag_mono hA' hA'
  have h3 : 2 ^ 127 ≤ mulMag (2 ^ 96) (2 ^ 96) := by decide
  omega

/-- The third floor term, `gmx / 2^s + 1`, gives `gmx < 2^s * D`. -/
theorem budget_of_floor {gmx T D : Nat} (hT : 0 < T) (hD : gmx / T + 1 ≤ D) :
    gmx < T * D :=
  Nat.lt_of_lt_of_le (Nat.lt_mul_div_succ gmx hT) (Nat.mul_le_mul_left _ hD)

/-- When `gmx` itself overflows, Rust saturates that floor term to `i128::MAX`;
then `gmx < 2^s * D` still holds as long as the component fits and `s ≥ 34`. -/
theorem budget_of_saturated {gm A T D : Nat} (hgm : gm < 2 ^ 127) (hA : A < 2 ^ 96)
    (hT : 2 ^ 34 ≤ T) (hD : 2 ^ 127 - 1 ≤ D) : mulMag gm A < T * D := by
  have h1 : mulMag gm A ≤ mulMag (2 ^ 127) (2 ^ 96) :=
    mulMag_mono (Nat.le_of_lt hgm) (Nat.le_of_lt hA)
  have h2 : mulMag (2 ^ 127) (2 ^ 96) < 2 ^ 34 * (2 ^ 127 - 1) := by decide
  have h3 : 2 ^ 34 * (2 ^ 127 - 1) ≤ T * D := Nat.mul_le_mul hT hD
  omega

/-- **One pair stays within its budget.** With `q = G / D`, either mass `m ≤ H`,
any component `d ≤ A` and `mulMag (G*H) A < 2^s * D`, the acceleration component
`d * (q * m)` is below `2^(s+65)` raw (`2^(127-k)` for `s = 62 - k`). -/
theorem pair_accel_le {G H m d A D gm gmx T : Nat} (hm : m ≤ H) (hd : d ≤ A)
    (hA : A < 2 ^ 96) (hD : 0 < D) (hT : 2 ^ 34 ≤ T)
    (hgm : gm = mulMag G H) (hgmx : gmx = mulMag gm A) (hbud : gmx < T * D) :
    mulMag d (mulMag (divMag G D) m) < 2 ^ 65 * T := by
  have hmono : mulMag d (mulMag (divMag G D) m) ≤ mulMag A (mulMag (divMag G D) H) :=
    mulMag_mono hd (mulMag_mono (Nat.le_refl _) hm)
  refine Nat.lt_of_le_of_lt hmono ?_
  generalize hq : divMag G D = q
  have h3 : q * D ≤ G * 2 ^ 64 := by
    rw [← hq]; exact Nat.div_mul_le_self _ _
  generalize hF : mulMag q H = F
  have h1 : F * 2 ^ 64 ≤ q * H + 2 ^ 63 := by
    rw [← hF]; exact Nat.div_mul_le_self _ _
  generalize hc : mulMag A F = c
  have h2 : c * 2 ^ 64 ≤ A * F + 2 ^ 63 := by
    rw [← hc]; exact Nat.div_mul_le_self _ _
  have h4 : G * H + 2 ^ 63 < 2 ^ 64 * (gm + 1) := by
    rw [hgm]; exact Nat.lt_mul_div_succ _ (by decide)
  have h5 : gm * A + 2 ^ 63 < 2 ^ 64 * (gmx + 1) := by
    rw [hgmx]; exact Nat.lt_mul_div_succ _ (by decide)
  -- F * D * 2^64 ≤ q * D * H + 2^63 * D ≤ G * H * 2^64 + 2^63 * D
  have e1 : F * D * 2 ^ 64 ≤ (q * D) * H + 2 ^ 63 * D := by
    have := Nat.mul_le_mul_right D h1
    rw [Nat.add_mul] at this
    calc F * D * 2 ^ 64 = F * 2 ^ 64 * D := Nat.mul_right_comm _ _ _
      _ ≤ q * H * D + 2 ^ 63 * D := this
      _ = (q * D) * H + 2 ^ 63 * D := by rw [Nat.mul_right_comm q H D]
  have e2 : (q * D) * H ≤ (G * H) * 2 ^ 64 := by
    calc (q * D) * H ≤ (G * 2 ^ 64) * H := Nat.mul_le_mul_right _ h3
      _ = (G * H) * 2 ^ 64 := Nat.mul_right_comm _ _ _
  -- so F * D ≤ 2^64 * gm + 2^64 + D
  have e3 : F * D ≤ 2 ^ 64 * gm + 2 ^ 64 + D := by omega
  -- c * D * 2^64 ≤ A * (F * D) + 2^63 * D
  have e4 : c * D * 2 ^ 64 ≤ A * (F * D) + 2 ^ 63 * D := by
    have := Nat.mul_le_mul_right D h2
    rw [Nat.add_mul] at this
    calc c * D * 2 ^ 64 = c * 2 ^ 64 * D := Nat.mul_right_comm _ _ _
      _ ≤ A * F * D + 2 ^ 63 * D := this
      _ = A * (F * D) + 2 ^ 63 * D := by rw [Nat.mul_assoc]
  have e5 : A * (F * D) ≤ 2 ^ 64 * (gm * A) + 2 ^ 64 * A + A * D := by
    have := Nat.mul_le_mul_left A e3
    rw [Nat.mul_add, Nat.mul_add] at this
    calc A * (F * D) ≤ A * (2 ^ 64 * gm) + A * 2 ^ 64 + A * D := this
      _ = 2 ^ 64 * (gm * A) + 2 ^ 64 * A + A * D := by
        rw [Nat.mul_left_comm, Nat.mul_comm A gm, Nat.mul_comm A (2 ^ 64)]
  -- gm * A < 2^64 * T * D
  have e6 : gm * A < 2 ^ 64 * (T * D) := by
    have : 2 ^ 64 * (gmx + 1) ≤ 2 ^ 64 * (T * D) := Nat.mul_le_mul_left _ hbud
    omega
  have e7 : A * D < 2 ^ 96 * D := Nat.mul_lt_mul_of_pos_right hA hD
  have e8 : 2 ^ 34 * D ≤ T * D := Nat.mul_le_mul_right _ hT
  -- c * D * 2^64 < 2^64 * (2^65 * T) * D
  have key : c * D * 2 ^ 64 < (2 ^ 65 * T) * D * 2 ^ 64 := by
    have : (2 ^ 65 * T) * D * 2 ^ 64 = 2 ^ 129 * (T * D) := by
      rw [show (2:Nat) ^ 129 = 2 ^ 65 * 2 ^ 64 by decide]
      ac_rfl
    rw [this]
    omega
  exact Nat.lt_of_mul_lt_mul_right (Nat.lt_of_mul_lt_mul_right key)

/-- Triangle inequality for a list sum. -/
theorem sum_natAbs_le (l : List Int) (B : Nat) (h : ∀ x ∈ l, x.natAbs ≤ B) :
    l.sum.natAbs ≤ l.length * B := by
  induction l with
  | nil => simp
  | cons x t ih =>
    have hx := h x (List.mem_cons_self ..)
    have ht := ih (fun y hy => h y (List.mem_cons_of_mem _ hy))
    have := Int.natAbs_add_le x t.sum
    simp only [List.sum_cons, List.length_cons, Nat.succ_mul]
    omega

/-- **The sum fits.** Fewer than `2^k` terms, each below `2^(127-k)` in magnitude:
the sum (and so every partial sum, a prefix) is below `2^127`. -/
theorem sum_natAbs_lt {k : Nat} (l : List Int) (hk : k ≤ 127)
    (h : ∀ x ∈ l, x.natAbs < 2 ^ (127 - k)) (hl : l.length < 2 ^ k) :
    l.sum.natAbs < 2 ^ 127 := by
  have h1 := sum_natAbs_le l (2 ^ (127 - k)) (fun x hx => Nat.le_of_lt (h x hx))
  have h2 : (l.length + 1) * 2 ^ (127 - k) ≤ 2 ^ k * 2 ^ (127 - k) :=
    Nat.mul_le_mul_right _ hl
  have h3 : 2 ^ k * 2 ^ (127 - k) = 2 ^ 127 := by
    rw [← Nat.pow_add, Nat.add_sub_cancel' hk]
  have h4 : 0 < 2 ^ (127 - k) := Nat.two_pow_pos _
  rw [Nat.succ_mul] at h2
  omega

/-- **The divisor of `compute_accelerations` (Q11).** `D` is at least the floor
of `floor_mul_fits` and at least `mulMag (G*H) A / 2^s + 1`, or that term was
saturated to `2^127 - 1`; `A` is the largest component of a pair whose `dist_sq`
did not overflow. Then `G / D`, `(G / D) * m` and every component of the pair's
acceleration fit, the latter below `2^(s+65)`. -/
theorem accel_component_fits {G H m d A D s : Nat} (hH : scale ≤ H) (hm : m ≤ H)
    (hd : d ≤ A) (hgm : mulMag G H < 2 ^ 127) (hA2 : mulMag A A < 2 ^ 127)
    (hs : 34 ≤ s) (hfloor : floorOf (mulMag G H) ≤ D)
    (hacc : mulMag (mulMag G H) A / 2 ^ s + 1 ≤ D ∨ 2 ^ 127 - 1 ≤ D) :
    Fits (divMag G D) ∧ Fits (mulMag (divMag G D) m) ∧
      mulMag d (mulMag (divMag G D) m) < 2 ^ (s + 65) := by
  have ⟨f1, f2⟩ := floor_mul_fits hH hm hgm hfloor
  have hA := lt_of_sq_fits hA2
  have hT : 2 ^ 34 ≤ 2 ^ s := Nat.pow_le_pow_right (by decide) hs
  have hD : 0 < D := Nat.lt_of_lt_of_le (floorOf_pos _) hfloor
  have hbud : mulMag (mulMag G H) A < 2 ^ s * D := by
    cases hacc with
    | inl h => exact budget_of_floor (Nat.two_pow_pos _) h
    | inr h => exact budget_of_saturated hgm hA hT h
  have := pair_accel_le hm hd hA hD hT rfl rfl hbud
  refine ⟨f1, f2, ?_⟩
  rw [Nat.pow_add, Nat.mul_comm]
  exact this

end KelvinProofs.QuotientRange
