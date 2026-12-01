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
  them (`default_g_large_divisors_collide`);
* with every divisor at most `U` and `m * U ≤ g * 2^64`, two divisors with the
  same quotient differ by less than `U / m`, so each quotient has at most
  `(U - 1) / m + 1` preimages (`divisor_fibre_width`, `divisor_fibre_span`).
  For the default `G` that is at most 2 preimages up to `dist_cubed = 8.0` and
  fewer than `2^35` up to `2^20` (`default_g_span_up_to_8`,
  `default_g_span_up_to_2_20`). For any distribution of `dist_cubed` on that
  range, one division lowers the min-entropy by at most the log of that count
  (this last step by reading);
* along a chain of steps with one varying input, where the first is monotone,
  fibre widths multiply, so min-entropy losses add (`fibreWidth_comp`); `Mul`
  and `Div` are monotone in the varying operand (`mulMag_monotone`,
  `divMag_monotone`), and division by an integer `k` has width `k`
  (`divMag_integer_width`, `two_integer_divisions_width`);
* the same with an antitone first step on a range (`fibreWidth_comp_anti`). For
  the force factor times a mass of at least 1.0, as in `compute_accelerations`,
  the result merges no more values of `dist_cubed` than the division alone
  (`force_factor_times_mass_span`).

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

/-! ## How wide a fibre can be (open item C1)

For `factor = G / dist_cubed`, with `N = G * 2^64` and every divisor at most `U`,
two divisors with the same quotient are close: if `m * U ≤ N`, they differ by
less than `U / m` raw units. A quotient therefore has at most `(U - 1) / m + 1`
preimages in `1 .. U`.

This bounds what one division can forget, for *any* distribution of
`dist_cubed` on `1 .. U`: the probability of a quotient is at most that many
times the largest probability of a divisor, so the min-entropy drops by at most
`log2 ((U - 1) / m + 1)` bits. The step from the count to min-entropy is by
reading, not machine-checked. -/

/-- **Fibre width.** Two divisors up to `U` with the same quotient differ by
less than `U / m`, where `m * U ≤ N`. -/
theorem divisor_fibre_width {N U m d₁ d₂ : Nat} (hd₁ : 0 < d₁) (h12 : d₁ ≤ d₂)
    (hU : d₂ ≤ U) (hm : m * U ≤ N) (hq : N / d₁ = N / d₂) :
    m * (d₂ - d₁) < U := by
  have a1 : N / d₂ * d₂ ≤ N := Nat.div_mul_le_self N d₂
  have a2 : N < d₁ * (N / d₁ + 1) := Nat.lt_mul_div_succ N hd₁
  rw [← hq] at a1
  generalize N / d₁ = q at a1 a2
  obtain ⟨k, rfl⟩ := Nat.exists_eq_add_of_le h12
  rw [Nat.add_sub_cancel_left]
  rw [Nat.mul_add] at a1
  rw [Nat.mul_add, Nat.mul_one, Nat.mul_comm d₁ q] at a2
  -- q * k < d₁
  have b : q * k < d₁ := by omega
  -- m ≤ q, from m * U ≤ N < (q + 1) * d₁ ≤ (q + 1) * U
  have c1 : (q + 1) * d₁ ≤ (q + 1) * U := Nat.mul_le_mul_left _ (by omega)
  have c2 : m * U < (q + 1) * U := by
    simp only [Nat.add_mul, Nat.one_mul] at c1 ⊢
    omega
  have c3 : m < q + 1 := Nat.lt_of_mul_lt_mul_right c2
  have c4 : m * k ≤ q * k := Nat.mul_le_mul_right _ (by omega)
  omega

/-- The same bound as a count: every fibre in `1 .. U` spans at most
`(U - 1) / m + 1` divisors. -/
theorem divisor_fibre_span {N U m d₁ d₂ : Nat} (hm0 : 0 < m) (hd₁ : 0 < d₁)
    (h12 : d₁ ≤ d₂) (hU : d₂ ≤ U) (hm : m * U ≤ N) (hq : N / d₁ = N / d₂) :
    d₂ - d₁ ≤ (U - 1) / m := by
  have h := divisor_fibre_width hd₁ h12 hU hm hq
  rw [Nat.le_div_iff_mul_le hm0, Nat.mul_comm]
  omega

/-- Default `G`, `dist_cubed ≤ 8.0` (distance up to 2 AU): fibres span at most
one step, so at most 1 bit is lost (`default_g_injective_up_to_six` sharpens this
below `6.0`). -/
theorem default_g_span_up_to_8 {d₁ d₂ : Nat} (hd₁ : 0 < d₁) (h12 : d₁ ≤ d₂)
    (hU : d₂ ≤ 2 ^ 67) (hq : defaultG * scale / d₁ = defaultG * scale / d₂) :
    d₂ - d₁ ≤ 1 := by
  have := divisor_fibre_span (m := 91031033247826411520) (by decide) hd₁ h12 hU
    (by decide) hq
  have e : (2 ^ 67 - 1) / 91031033247826411520 = 1 := by decide
  omega

/-- Default `G`, `dist_cubed ≤ 2^20` (distance up to about 101 AU): fibres span
at most `2^35` raw units, so at most 35 bits are lost per division. -/
theorem default_g_span_up_to_2_20 {d₁ d₂ : Nat} (hd₁ : 0 < d₁) (h12 : d₁ ≤ d₂)
    (hU : d₂ ≤ 2 ^ 84) (hq : defaultG * scale / d₁ = defaultG * scale / d₂) :
    d₂ - d₁ < 2 ^ 35 := by
  have := divisor_fibre_span (m := 694511667235003) (by decide) hd₁ h12 hU
    (by decide) hq
  have e : (2 ^ 84 - 1) / 694511667235003 < 2 ^ 35 := by decide
  omega

/-! ## Losses along a chain of one-input steps add (open item C1)

A step `f` that is monotone in its input, and whose fibres span fewer than `W`
inputs, is the shape of `Mul` by a fixed factor and of `Div` by a fixed divisor.
Running two such steps one after the other gives fibres spanning fewer than
`W₁ * W₂` inputs: in bits, the min-entropy losses add. Only the first step has
to be monotone. A first step that is antitone on a range (`Div` with the divisor
as input, on `1 .. U`) is handled by the mirror-image argument further down.

This covers chains where each step has one varying input. It does not cover a
step whose operands both depend on the state, as in `dx * factor` within a
Verlet step. -/

/-- `f` never decreases. -/
def Monotone (f : Nat → Nat) : Prop := ∀ a b, a ≤ b → f a ≤ f b

/-- Every fibre of `f` spans fewer than `W` inputs. -/
def FibreWidth (f : Nat → Nat) (W : Nat) : Prop :=
  ∀ a b, a ≤ b → f a = f b → b - a < W

/-- Inputs whose images differ by at most `n` span at most `(n + 1) * W`
points. -/
theorem span_of_image_gap {f : Nat → Nat} {W : Nat} (hf : Monotone f)
    (hw : FibreWidth f W) :
    ∀ n a b, a ≤ b → f b - f a ≤ n → b - a + 1 ≤ (n + 1) * W := by
  intro n
  induction n with
  | zero =>
    intro a b hab hgap
    have : f a = f b := by have := hf a b hab; omega
    have := hw a b hab this
    omega
  | succ n ih =>
    intro a b hab hgap
    by_cases hb : b < a + W
    · have : W ≤ (n + 1 + 1) * W := Nat.le_mul_of_pos_left W (by omega)
      omega
    · -- the point `a + W` already has a larger image than `a`
      have hc : a + W ≤ b := by omega
      have hfa : f a < f (a + W) := by
        have h1 := hf a (a + W) (by omega)
        rcases Nat.lt_or_eq_of_le h1 with h | h
        · exact h
        · have := hw a (a + W) (by omega) h
          omega
      have hfb := hf (a + W) b hc
      have := ih (a + W) b hc (by omega)
      have e : (n + 1 + 1) * W = (n + 1) * W + W := by
        rw [Nat.add_mul, Nat.one_mul]
      omega

/-- **Composition.** A monotone step with fibre width `W₁` followed by any step
with fibre width `W₂` gives a chain with fibre width `W₁ * W₂`. -/
theorem fibreWidth_comp {f g : Nat → Nat} {W₁ W₂ : Nat}
    (hf : Monotone f) (hwf : FibreWidth f W₁) (hwg : FibreWidth g W₂) :
    FibreWidth (fun x => g (f x)) (W₁ * W₂) := by
  intro a b hab hgf
  have hfab := hf a b hab
  have hgap : f b - f a < W₂ := by
    have := hwg (f a) (f b) hfab hgf
    exact this
  have := span_of_image_gap hf hwf (W₂ - 1) a b hab (by omega)
  have e : (W₂ - 1 + 1) * W₁ = W₁ * W₂ := by
    rw [Nat.sub_add_cancel (by omega), Nat.mul_comm]
  omega

/-- Monotone steps compose to a monotone step. -/
theorem monotone_comp {f g : Nat → Nat} (hf : Monotone f) (hg : Monotone g) :
    Monotone (fun x => g (f x)) :=
  fun a b h => hg _ _ (hf a b h)

/-- `Mul` by a fixed factor is monotone in the other operand. -/
theorem mulMag_monotone (c : Nat) : Monotone (fun a => mulMag a c) := by
  intro a₁ a₂ h
  unfold mulMag
  exact Nat.div_le_div_right (Nat.add_le_add_right (Nat.mul_le_mul_right c h) _)

/-- `Div` by a fixed divisor is monotone in the dividend. -/
theorem divMag_monotone (b : Nat) : Monotone (fun a => divMag a b) := by
  intro a₁ a₂ h
  unfold divMag
  exact Nat.div_le_div_right (Nat.mul_le_mul_right _ h)

/-- Division by an integer `k` has fibres of width `k`. -/
theorem divMag_integer_width {k : Nat} (hk : 0 < k) :
    FibreWidth (fun a => divMag a (k * scale)) k := by
  intro a b hab h
  simp only [divMag_integer] at h
  have h1 : a / k * k ≤ a := Nat.div_mul_le_self a k
  have h2 : b < k * (b / k + 1) := Nat.lt_mul_div_succ b hk
  rw [← h, Nat.mul_add, Nat.mul_one, Nat.mul_comm k] at h2
  omega

/-- Example: dividing by `k₁` and then by `k₂` (as integers) has fibres of width
`k₁ * k₂`, so at most `log2 (k₁ * k₂)` bits are lost. -/
theorem two_integer_divisions_width {k₁ k₂ : Nat} (h₁ : 0 < k₁) (h₂ : 0 < k₂) :
    FibreWidth (fun a => divMag (divMag a (k₁ * scale)) (k₂ * scale)) (k₁ * k₂) :=
  fibreWidth_comp (divMag_monotone _) (divMag_integer_width h₁)
    (divMag_integer_width h₂)

/-- Mirror image of `span_of_image_gap`, for a step that never increases on
`L .. U`. -/
theorem span_of_image_gap_anti {f : Nat → Nat} {W L U : Nat}
    (hf : ∀ a b, L ≤ a → a ≤ b → b ≤ U → f b ≤ f a)
    (hw : ∀ a b, L ≤ a → a ≤ b → b ≤ U → f a = f b → b - a < W) :
    ∀ n a b, L ≤ a → a ≤ b → b ≤ U → f a - f b ≤ n → b - a + 1 ≤ (n + 1) * W := by
  intro n
  induction n with
  | zero =>
    intro a b hL hab hU hgap
    have : f a = f b := by have := hf a b hL hab hU; omega
    have := hw a b hL hab hU this
    omega
  | succ n ih =>
    intro a b hL hab hU hgap
    by_cases hb : b < a + W
    · have : W ≤ (n + 1 + 1) * W := Nat.le_mul_of_pos_left W (by omega)
      omega
    · have hc : a + W ≤ b := by omega
      have hfa : f (a + W) < f a := by
        have h1 := hf a (a + W) hL (by omega) (by omega)
        rcases Nat.lt_or_eq_of_le h1 with h | h
        · exact h
        · have := hw a (a + W) hL (by omega) (by omega) h.symm
          omega
      have hfb := hf (a + W) b (by omega) hc hU
      have := ih (a + W) b (by omega) hc hU (by omega)
      have e : (n + 1 + 1) * W = (n + 1) * W + W := by
        rw [Nat.add_mul, Nat.one_mul]
      omega

/-- **Composition with an antitone first step.** If `f` never increases on
`L .. U` and its fibres there span fewer than `W₁` inputs, and `g` has fibre
width `W₂`, then the fibres of `g ∘ f` on `L .. U` span fewer than `W₁ * W₂`. -/
theorem fibreWidth_comp_anti {f g : Nat → Nat} {W₁ W₂ L U : Nat}
    (hf : ∀ a b, L ≤ a → a ≤ b → b ≤ U → f b ≤ f a)
    (hwf : ∀ a b, L ≤ a → a ≤ b → b ≤ U → f a = f b → b - a < W₁)
    (hwg : FibreWidth g W₂) :
    ∀ a b, L ≤ a → a ≤ b → b ≤ U → g (f a) = g (f b) → b - a < W₁ * W₂ := by
  intro a b hL hab hU hgf
  have hfab := hf a b hL hab hU
  have hgap : f a - f b < W₂ := hwg (f b) (f a) hfab hgf.symm
  have := span_of_image_gap_anti hf hwf (W₂ - 1) a b hL hab hU (by omega)
  have e : (W₂ - 1 + 1) * W₁ = W₁ * W₂ := by
    rw [Nat.sub_add_cancel (by omega), Nat.mul_comm]
  omega

/-- `G / d` never increases as the divisor `d` grows. -/
theorem divMag_antitone (g : Nat) {a b : Nat} (ha : 0 < a) (hab : a ≤ b) :
    divMag g b ≤ divMag g a := by
  unfold divMag
  exact Nat.div_le_div_left hab ha

/-- `Mul` by a factor of at least `1.0` has fibres of width 1. -/
theorem mulMag_width_one {c : Nat} (hc : scale ≤ c) :
    FibreWidth (fun a => mulMag a c) 1 := by
  intro a b _ h
  have := mul_injective hc h
  omega

/-- **The force factor times a mass**, as in `compute_accelerations`:
`(G / dist_cubed) * m` with `m ≥ 1.0` and `dist_cubed` in `1 .. U`. Two values
of `dist_cubed` with the same result differ by at most `(U - 1) / k`, where
`k * U ≤ G * 2^64`: multiplying by the mass loses nothing more than the
division. -/
theorem force_factor_times_mass_span {G U k c d₁ d₂ : Nat} (hk : 0 < k)
    (hkU : k * U ≤ G * scale) (hc : scale ≤ c)
    (hd₁ : 1 ≤ d₁) (h12 : d₁ ≤ d₂) (hU : d₂ ≤ U)
    (h : mulMag (divMag G d₁) c = mulMag (divMag G d₂) c) :
    d₂ - d₁ ≤ (U - 1) / k := by
  have hw := fibreWidth_comp_anti (f := fun d => divMag G d)
    (g := fun a => mulMag a c) (W₁ := (U - 1) / k + 1) (W₂ := 1) (L := 1) (U := U)
    (fun a b hL hab _ => divMag_antitone G (by omega) hab)
    (fun a b hL hab hb hq => by
      have := divisor_fibre_span (N := G * scale) hk (by omega) hab hb hkU hq
      omega)
    (mulMag_width_one hc) d₁ d₂ hd₁ h12 hU h
  omega

end KelvinProofs.RoundingLoss
