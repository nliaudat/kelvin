/-
# Q32.64 rounding: which inputs collide

An exact account of what a single fixed-point division or multiplication can
forget about one operand when the other is held fixed. It models the integer
function computed by `Div` and `Mul` in `kelvin-core/src/fixed_math.rs`:

* `Div` returns `sign * (|a| * 2^64 / |b|)`, rounding the magnitude down;
* `Mul` returns `sign * ((|a| * |b| + 2^63) / 2^64)`, rounding the magnitude to
  nearest.

## What is proved

* two dividends with the same quotient magnitude differ by less than
  `|b| / 2^64` raw units (`div_collision_spread`);
* division by a divisor with `|b| ≤ 1.0` is injective in the dividend
  (`div_injective`);
* division by an integer `k` has exactly the `k` magnitudes `q*k .. q*k+k-1` as
  preimages of `q` (`div_integer_fibre`);
* the zero quotient collects both signs (`div_eq_zero_iff`);
* two magnitudes with the same product differ by less than `2^64 / |c|` raw
  units, so multiplication by `|c| ≥ 1.0` is injective on magnitudes
  (`mul_collision_spread`, `mul_injective`).

With the dividend `g` fixed and the divisor `d` varying, as in
`factor = G / dist_cubed`:

* every divisor with `d * (d + 1) ≤ g * 2^64` has a quotient of its own
  (`divisor_injective`), so on that range the division loses nothing;
* the divisors with quotient `q > 0` are exactly the interval from
  `g * 2^64 / (q + 1)` (excluded) to `g * 2^64 / q` (`divisor_fibre`);
* for the default `G`, this makes the division injective up to `dist_cubed = 6.0`
  (`default_g_injective_up_to_six`), while just below `dist_cubed = 8,000,000`
  two divisors `10^12` apart share a quotient, and so does everything between
  them (`default_g_large_divisors_collide`).

## What is not proved

* anything when the true result does not fit in `i128`: the model is unbounded,
  while the Rust `Div` and `Mul` keep only the low bits;
* an entropy bound for a Verlet step or a trajectory. These are statements about
  one operation with one operand fixed. In the simulation the operands depend on
  each other, and losses do not simply add (open item C1);
* that the Rust bit-by-bit loops compute these quotients (compared by reading;
  differential tests are in `kelvin-core/tests/fixed_differential.rs`).
-/
import Init

namespace KelvinProofs.RoundingLoss

/-- `1.0` in raw units. -/
def scale : Nat := 2 ^ 64

theorem scale_pos : 0 < scale := by decide

/-- Quotient magnitude of `Div`. -/
def divMag (a b : Nat) : Nat := a * scale / b

/-- `Div` on raw values (`b ≠ 0`; the Rust code panics on zero). -/
def divRaw (a b : Int) : Int :=
  if decide (a < 0) != decide (b < 0) then -(divMag a.natAbs b.natAbs : Int)
  else (divMag a.natAbs b.natAbs : Int)

/-- Product magnitude of `Mul`. -/
def mulMag (a c : Nat) : Nat := (a * c + 2 ^ 63) / scale

theorem div_collision_spread {a₁ a₂ b : Nat} (hb : 0 < b)
    (h : divMag a₁ b = divMag a₂ b) : (a₂ - a₁) * scale < b := by
  have low : divMag a₁ b * b ≤ a₁ * scale := Nat.div_mul_le_self _ _
  have high : a₂ * scale < divMag a₂ b * b + b := Nat.lt_div_mul_add hb
  rw [← h] at high
  rw [Nat.sub_mul]
  omega

/-- A product below `m` with `m ≤ n` as one factor `n` forces the other to be
zero. -/
theorem eq_zero_of_mul_lt {d m n : Nat} (h : d * n < m) (hmn : m ≤ n) : d = 0 := by
  rcases Nat.eq_zero_or_pos d with h0 | hpos
  · exact h0
  · have : n ≤ d * n := Nat.le_mul_of_pos_left n hpos
    omega

theorem divMag_injective {a₁ a₂ b : Nat} (hb : 0 < b) (hsmall : b ≤ scale)
    (h : divMag a₁ b = divMag a₂ b) : a₁ = a₂ := by
  have h1 := eq_zero_of_mul_lt (div_collision_spread hb h) hsmall
  have h2 := eq_zero_of_mul_lt (div_collision_spread hb h.symm) hsmall
  omega

theorem divMag_pos {a b : Nat} (ha : 0 < a) (hb : 0 < b) (hsmall : b ≤ scale) :
    0 < divMag a b :=
  Nat.div_pos (Nat.le_trans hsmall (Nat.le_mul_of_pos_left scale ha)) hb

/-- Dividing by a value of magnitude at most `1.0` loses nothing about the
dividend. -/
theorem div_injective {a₁ a₂ b : Int} (hb : b ≠ 0) (hsmall : b.natAbs ≤ scale)
    (h : divRaw a₁ b = divRaw a₂ b) : a₁ = a₂ := by
  have hbpos : 0 < b.natAbs := by omega
  have hmag : divMag a₁.natAbs b.natAbs = divMag a₂.natAbs b.natAbs := by
    unfold divRaw at h
    split at h <;> split at h <;> omega
  have habs : a₁.natAbs = a₂.natAbs := divMag_injective hbpos hsmall hmag
  rcases Nat.eq_zero_or_pos a₁.natAbs with h0 | hpos
  · omega
  · have hq := divMag_pos hpos hbpos hsmall
    unfold divRaw at h
    rw [← habs] at h
    by_cases s1 : a₁ < 0 <;> by_cases s2 : a₂ < 0 <;> by_cases s3 : b < 0 <;>
      simp [s1, s2, s3] at h <;> omega

theorem divMag_integer (a k : Nat) : divMag a (k * scale) = a / k :=
  Nat.mul_div_mul_right a k scale_pos

/-- Dividing by the integer `k` maps exactly `k` magnitudes to each quotient. -/
theorem div_integer_fibre {a k q : Nat} (hk : 0 < k) :
    divMag a (k * scale) = q ↔ q * k ≤ a ∧ a < q * k + k := by
  rw [divMag_integer]
  constructor
  · intro h
    subst h
    exact ⟨Nat.div_mul_le_self _ _, Nat.lt_div_mul_add hk⟩
  · intro ⟨low, high⟩
    apply Nat.div_eq_of_lt_le
    · exact low
    · rw [Nat.succ_mul]
      exact high

/-- The quotient is zero exactly on the window `|a| * 2^64 < |b|`, which covers
both signs of `a`. -/
theorem div_eq_zero_iff {a b : Int} (hb : b ≠ 0) :
    divRaw a b = 0 ↔ a.natAbs * scale < b.natAbs := by
  have hbpos : 0 < b.natAbs := by omega
  have hz : divRaw a b = 0 ↔ divMag a.natAbs b.natAbs = 0 := by
    unfold divRaw
    split <;> omega
  rw [hz]
  unfold divMag
  rw [Nat.div_eq_zero_iff]
  omega

theorem mul_collision_spread {a₁ a₂ c : Nat} (h : mulMag a₁ c = mulMag a₂ c) :
    (a₂ - a₁) * c < scale := by
  have low : mulMag a₁ c * scale ≤ a₁ * c + 2 ^ 63 := Nat.div_mul_le_self _ _
  have high : a₂ * c + 2 ^ 63 < mulMag a₂ c * scale + scale :=
    Nat.lt_div_mul_add scale_pos
  have := scale_pos
  rw [← h] at high
  rw [Nat.sub_mul]
  omega

/-- Multiplying magnitudes by a factor of at least `1.0` loses nothing. -/
theorem mul_injective {a₁ a₂ c : Nat} (hc : scale ≤ c)
    (h : mulMag a₁ c = mulMag a₂ c) : a₁ = a₂ := by
  have h1 := eq_zero_of_mul_lt (mul_collision_spread h) hc
  have h2 := eq_zero_of_mul_lt (mul_collision_spread h.symm) hc
  omega

/-! ## Fixed dividend, varying divisor -/

theorem divisor_step {n d : Nat} (hd : 0 < d) (h : d * (d + 1) ≤ n) :
    n / (d + 1) < n / d := by
  have low : n / (d + 1) * (d + 1) ≤ n := Nat.div_mul_le_self _ _
  rw [Nat.mul_succ] at low
  have key : (n / (d + 1) + 1) * d ≤ n := by
    rw [Nat.succ_mul]
    rcases Nat.lt_or_ge (n / (d + 1)) d with hlt | hge
    · have h1 : (n / (d + 1) + 1) * d ≤ d * d := Nat.mul_le_mul_right d hlt
      rw [Nat.succ_mul] at h1
      rw [Nat.mul_succ] at h
      omega
    · omega
  exact (Nat.le_div_iff_mul_le hd).mpr key

/-- Small divisors never share a quotient with any other divisor. -/
theorem divisor_injective {g d e : Nat} (hd : 0 < d)
    (hsmall : d * (d + 1) ≤ g * scale) (hne : d < e) :
    divMag g e < divMag g d := by
  unfold divMag
  exact Nat.lt_of_le_of_lt (Nat.div_le_div_left hne (Nat.succ_pos d))
    (divisor_step hd hsmall)

/-- Equal quotients at two divisors force the same quotient in between. -/
theorem divisor_between {g d e m : Nat} (hd : 0 < d) (hdm : d ≤ m) (hme : m ≤ e)
    (h : divMag g d = divMag g e) : divMag g m = divMag g d := by
  unfold divMag at *
  have upper : g * scale / m ≤ g * scale / d := Nat.div_le_div_left hdm hd
  have lower : g * scale / e ≤ g * scale / m :=
    Nat.div_le_div_left hme (Nat.lt_of_lt_of_le hd hdm)
  omega

/-- The divisors sharing the quotient `q` form one interval. -/
theorem divisor_fibre {g d q : Nat} (hd : 0 < d) (hq : 0 < q) :
    divMag g d = q ↔ g * scale / (q + 1) < d ∧ d ≤ g * scale / q := by
  unfold divMag
  rw [Nat.div_lt_iff_lt_mul (Nat.succ_pos q), Nat.le_div_iff_mul_le hq,
    Nat.mul_comm d q, Nat.mul_comm d (q + 1)]
  constructor
  · intro h
    subst h
    refine ⟨?_, Nat.div_mul_le_self _ _⟩
    rw [Nat.succ_mul]
    exact Nat.lt_div_mul_add hd
  · intro ⟨high, low⟩
    exact Nat.div_eq_of_lt_le low high

/-- `DEFAULT_G` (about `4π²`) in raw units, as in `constants.rs`. -/
def defaultG : Nat := 0x277A79937C8BBC0000

/-- With the default `G`, the division is injective for every divisor up to
`6.0`. -/
theorem default_g_injective_up_to_six {d e : Nat} (hd : 0 < d)
    (hsix : d ≤ 6 * scale) (hne : d < e) :
    divMag defaultG e < divMag defaultG d := by
  have hbound : 6 * scale * (6 * scale + 1) ≤ defaultG * scale := by decide
  exact divisor_injective hd
    (Nat.le_trans (Nat.mul_le_mul hsix (Nat.succ_le_succ hsix)) hbound) hne

/-- Just below `dist_cubed = 8,000,000`, divisors `10^12` raw units apart still give
the same quotient. -/
theorem default_g_large_divisors_collide :
    divMag defaultG (8000000 * scale - 2 * 10 ^ 12) =
      divMag defaultG (8000000 * scale - 10 ^ 12) := by
  decide

end KelvinProofs.RoundingLoss
