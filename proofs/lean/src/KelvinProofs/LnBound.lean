/-
# The Lyapunov `ln` estimate never exceeds `ln` (open item C2, Q15)

`LyapunovLn.lean` proved the integer parts of `ln_estimate`
(`kelvin-kdf/src/lyapunov.rs`). This file proves the analytic part without
Mathlib, over `Rat`.

## How `ln` is stated without real numbers

`E w N = Σ_{n ≤ N} wⁿ/n!` is the `N`-th Taylor partial sum of `exp`, and

    LnGe x y  :=  ∀ N, E y N ≤ x.

For `y ≥ 0` the partial sums increase to `exp y`, so `LnGe x y` holds exactly
when `exp y ≤ x`, i.e. `y ≤ ln x` (for `x > 0`). That equivalence is the
definition of `exp` as the limit of its series; it is the one fact used here
that is not in Lean. Everything about the estimate is proved over every
partial sum, with no limit and no approximation.

## What is proved

* `pade_lnGe`: `2(X - 1)/(X + 1) ≤ ln X` for every rational `X ≥ 1`
  (key step: `E_N(2z)·(1 - z) ≤ 1 + z` for `z ≥ 0`, all `N`);
* `padeRaw_lnGe`: the Padé term as the Rust code computes it, `padeRaw x`
  (Q32.64, rounded down), satisfies `padeRaw x / 2^64 ≤ ln(x / 2^64)` for every
  raw `x ≥ 2^64`;
* `lnTen_lnGe`: the code's constant `0x2_4D763776AAA2B05B / 2^64 ≤ ln 10`
  (tail bound `E_N(w) ≤ E_40(w) + T_40(w)` plus an exact rational
  computation checked by the kernel);
* `lnGe_add`: `ln` is super-additive in the needed direction,
  `u ≤ ln a ∧ v ≤ ln b → u + v ≤ ln(ab)`, via the binomial identity
  `T_n(u + v) = Σ T_i(u) T_{n-i}(v)` (`T_add`) and `E_N(u+v) ≤ E_N(u)E_N(v)`;
* `estimate_lnGe`: for every raw ratio `r` and division count `k` with
  `⌊r/10^k⌋ ≥ 2^64`, the estimate `k·c + padeRaw ⌊r/10^k⌋` (raw) is at most
  `ln(r / 2^64)`; `loop_keeps_ge_one` shows the Rust loop always stops with
  `⌊r/10^k⌋ ≥ 2^64` when `r > 2^64`.

## Not covered

* The bridge `LnGe x y ↔ exp y ≤ x` (definition of `exp` by its series).
* The Q32.64 additions `ln_sum += ln_10` and `ln_sum + pade` are modelled as
  exact `Nat` additions: no overflow, since a raw `i128` ratio is below
  `2^63·2^64`, so `k ≤ 18` and the sum stays below `45·2^64`. The Rust code is tied to this model by the
  bit-for-bit test in `kelvin-kdf/src/lyapunov_ln_tests.rs`, not by a proof.
* The Lyapunov spectrum itself (C2 beyond the `ln` estimate).
-/
import KelvinProofs.LyapunovLn

namespace KelvinProofs.LnBound

open KelvinProofs.RoundingLoss KelvinProofs.LyapunovLn

/-- `T n w = w^n / n!`, by its recurrence. -/
def T : Nat → Rat → Rat
  | 0, _ => 1
  | n + 1, w => T n w * w / ((n : Rat) + 1)

/-- `E N w = Σ_{n ≤ N} w^n / n!`. -/
def E (w : Rat) : Nat → Rat
  | 0 => 1
  | N + 1 => E w N + T (N + 1) w

theorem natCast_succ (n : Nat) : ((n + 1 : Nat) : Rat) = (n : Rat) + 1 := by simp

theorem succ_pos (n : Nat) : (0 : Rat) < (n : Rat) + 1 := by
  have := @Rat.natCast_nonneg n; grind

theorem div_nonneg' {a b : Rat} (ha : 0 ≤ a) (hb : 0 < b) : 0 ≤ a / b := by
  apply Rat.le_of_mul_le_mul_right _ hb
  have : a / b * b = a := by grind
  grind

theorem T_nonneg (n : Nat) {w : Rat} (hw : 0 ≤ w) : 0 ≤ T n w := by
  induction n with
  | zero => show (0 : Rat) ≤ 1; decide
  | succ n ih => exact div_nonneg' (Rat.mul_nonneg ih hw) (succ_pos n)

theorem T_mono (n : Nat) {v w : Rat} (hv : 0 ≤ v) (hvw : v ≤ w) : T n v ≤ T n w := by
  induction n with
  | zero => exact Rat.le_refl
  | succ n ih =>
    show T n v * v / ((n : Rat) + 1) ≤ T n w * w / ((n : Rat) + 1)
    have h1 : T n v * v ≤ T n w * w :=
      Rat.le_trans (Rat.mul_le_mul_of_nonneg_right ih hv)
        (Rat.mul_le_mul_of_nonneg_left hvw (Rat.le_trans (T_nonneg n hv) ih))
    have hp := succ_pos n
    have h2 : 0 ≤ (T n w * w - T n v * v) / ((n : Rat) + 1) := div_nonneg' (by grind) hp
    grind

theorem E_mono (N : Nat) {v w : Rat} (hv : 0 ≤ v) (hvw : v ≤ w) : E v N ≤ E w N := by
  induction N with
  | zero => exact Rat.le_refl
  | succ N ih =>
    show E v N + T (N + 1) v ≤ E w N + T (N + 1) w
    have := T_mono (N + 1) hv hvw; grind

theorem E_le_succ (N : Nat) {w : Rat} (hw : 0 ≤ w) : E w N ≤ E w (N + 1) := by
  show E w N ≤ E w N + T (N + 1) w
  have := T_nonneg (N + 1) hw; grind

theorem E_le_of_le {M N : Nat} (h : M ≤ N) {w : Rat} (hw : 0 ≤ w) : E w M ≤ E w N := by
  induction N with
  | zero => rw [Nat.le_zero.mp h]; exact Rat.le_refl
  | succ N ih =>
    rcases Nat.lt_or_eq_of_le h with h | h
    · exact Rat.le_trans (ih (by omega)) (E_le_succ N hw)
    · rw [h]; exact Rat.le_refl

/-! ## Padé -/

/-- `T (n+1) (2z) = T n (2z) · 2z/(n+1)`, at most `z · T n (2z)` once `n ≥ 1`. -/
theorem T_two_step {n : Nat} (hn : 1 ≤ n) {z : Rat} (hz : 0 ≤ z) :
    T (n + 1) (2 * z) ≤ z * T n (2 * z) := by
  show T n (2 * z) * (2 * z) / ((n : Rat) + 1) ≤ z * T n (2 * z)
  have ht := T_nonneg n (show 0 ≤ 2 * z by grind)
  have hp := succ_pos n
  have hn' : (1 : Rat) ≤ n := by
    have : ((1 : Nat) : Rat) ≤ (n : Rat) := Rat.natCast_le_natCast.mpr hn
    simpa using this
  have hzt := Rat.mul_nonneg hz ht
  have key : T n (2 * z) * (2 * z) ≤ z * T n (2 * z) * ((n : Rat) + 1) := by
    have : 0 ≤ (z * T n (2 * z)) * ((n : Rat) - 1) :=
      Rat.mul_nonneg hzt (by grind)
    grind
  apply Rat.le_of_mul_le_mul_right _ hp
  have : T n (2 * z) * (2 * z) / ((n : Rat) + 1) * ((n : Rat) + 1)
      = T n (2 * z) * (2 * z) := by grind
  rw [this]; exact key

/-- Invariant: `E_N(2z)(1 - z) + z·T_N(2z) ≤ 1 + z` for `N ≥ 1`, `0 ≤ z`. -/
theorem pade_invariant {z : Rat} (hz : 0 ≤ z) :
    ∀ N, 1 ≤ N → E (2 * z) N * (1 - z) + z * T N (2 * z) ≤ 1 + z := by
  intro N hN
  induction N with
  | zero => omega
  | succ N ih =>
    rcases Nat.lt_or_eq_of_le hN with h | h
    · have ih := ih (by omega)
      show (E (2 * z) N + T (N + 1) (2 * z)) * (1 - z) + z * T (N + 1) (2 * z) ≤ 1 + z
      have := T_two_step (n := N) (by omega) hz
      grind
    · -- N + 1 = 1
      have h0 : N = 0 := by omega
      subst h0
      show (1 + 1 * (2 * z) / ((0 : Nat) + 1 : Rat)) * (1 - z)
          + z * (1 * (2 * z) / ((0 : Nat) + 1 : Rat)) ≤ 1 + z
      grind

/-- Every Taylor partial sum of `exp` at the Padé value `2z` satisfies
`E_N(2z)·(1 - z) ≤ 1 + z`, for `0 ≤ z`. -/
theorem pade_exp_le {z : Rat} (hz : 0 ≤ z) (N : Nat) :
    E (2 * z) N * (1 - z) ≤ 1 + z := by
  cases N with
  | zero => show 1 * (1 - z) ≤ 1 + z; grind
  | succ N =>
    have := pade_invariant hz (N + 1) (by omega)
    have := Rat.mul_nonneg hz (T_nonneg (N + 1) (show 0 ≤ 2 * z by grind))
    grind

/-! ## Tail bound -/

/-- If `2w ≤ M + 1`, then `E_N(w) ≤ E_M(w) + T_M(w)` for every `N`. -/
theorem E_tail {w : Rat} (hw : 0 ≤ w) {M : Nat} (hM : 2 * w ≤ (M : Rat) + 1) :
    ∀ N, E w N ≤ E w M + T M w := by
  have inv : ∀ j, E w (M + j) + T (M + j) w ≤ E w M + T M w := by
    intro j
    induction j with
    | zero => exact Rat.le_refl
    | succ j ih =>
      show E w (M + j) + T (M + j + 1) w + T (M + j + 1) w ≤ E w M + T M w
      have hstep : 2 * T (M + j + 1) w ≤ T (M + j) w := by
        show 2 * (T (M + j) w * w / (((M + j : Nat) : Rat) + 1)) ≤ T (M + j) w
        have hp := succ_pos (M + j)
        have ht := T_nonneg (M + j) hw
        have hc : ((M : Rat) + 1) ≤ ((M + j : Nat) : Rat) + 1 := by
          have : (M : Rat) ≤ ((M + j : Nat) : Rat) :=
            Rat.natCast_le_natCast.mpr (by omega)
          grind
        apply Rat.le_of_mul_le_mul_right _ hp
        have e : 2 * (T (M + j) w * w / (((M + j : Nat) : Rat) + 1))
            * (((M + j : Nat) : Rat) + 1) = T (M + j) w * (2 * w) := by grind
        rw [e]
        exact Rat.mul_le_mul_of_nonneg_left (Rat.le_trans hM hc) ht
      grind
  intro N
  rcases Nat.le_total N M with h | h
  · have := E_le_of_le h hw
    have := T_nonneg M hw
    grind
  · obtain ⟨j, rfl⟩ := Nat.exists_eq_add_of_le h
    have := inv j
    have := T_nonneg (M + j) hw
    grind

/-! ## Additivity: `E_N(u + v) ≤ E_N(u) · E_N(v)` -/

/-- `Σ_{i < n} f i`. -/
def sum (f : Nat → Rat) : Nat → Rat
  | 0 => 0
  | n + 1 => sum f n + f n

theorem sum_shift (f : Nat → Rat) (n : Nat) :
    sum f (n + 1) = f 0 + sum (fun i => f (i + 1)) n := by
  induction n with
  | zero => show 0 + f 0 = f 0 + 0; grind
  | succ n ih =>
    show sum f (n + 1) + f (n + 1) = f 0 + (sum (fun i => f (i + 1)) n + f (n + 1))
    rw [ih]; grind

theorem sum_add (f g : Nat → Rat) (n : Nat) :
    sum (fun i => f i + g i) n = sum f n + sum g n := by
  induction n with
  | zero => show (0 : Rat) = 0 + 0; grind
  | succ n ih =>
    show sum (fun i => f i + g i) n + (f n + g n) = (sum f n + f n) + (sum g n + g n)
    rw [ih]; grind

theorem sum_mul (c : Rat) (f : Nat → Rat) (n : Nat) :
    sum (fun i => c * f i) n = c * sum f n := by
  induction n with
  | zero => show (0 : Rat) = c * 0; grind
  | succ n ih =>
    show sum (fun i => c * f i) n + c * f n = c * (sum f n + f n)
    rw [ih]; grind

theorem sum_mul_right (c : Rat) (f : Nat → Rat) (n : Nat) :
    sum (fun i => f i * c) n = sum f n * c := by
  induction n with
  | zero => show (0 : Rat) = 0 * c; grind
  | succ n ih =>
    show sum (fun i => f i * c) n + f n * c = (sum f n + f n) * c
    rw [ih]; grind

theorem sum_congr {f g : Nat → Rat} {n : Nat} (h : ∀ i, i < n → f i = g i) :
    sum f n = sum g n := by
  induction n with
  | zero => rfl
  | succ n ih =>
    show sum f n + f n = sum g n + g n
    rw [ih (fun i hi => h i (by omega)), h n (by omega)]

theorem sum_le {f g : Nat → Rat} {n : Nat} (h : ∀ i, i < n → f i ≤ g i) :
    sum f n ≤ sum g n := by
  induction n with
  | zero => exact Rat.le_refl
  | succ n ih =>
    show sum f n + f n ≤ sum g n + g n
    have := ih (fun i hi => h i (by omega))
    have := h n (by omega)
    grind

theorem T_succ (n : Nat) (w : Rat) : w * T n w = ((n : Rat) + 1) * T (n + 1) w := by
  show w * T n w = ((n : Rat) + 1) * (T n w * w / ((n : Rat) + 1))
  have := succ_pos n
  grind

/-- `B n u v = Σ_{i ≤ n} T_i(u) · T_{n-i}(v)`. -/
def B (n : Nat) (u v : Rat) : Rat := sum (fun i => T i u * T (n - i) v) (n + 1)

theorem B_step (n : Nat) (u v : Rat) :
    (u + v) * B n u v = ((n : Rat) + 1) * B (n + 1) u v := by
  let g : Nat → Rat := fun i => (i : Rat) * (T i u * T (n + 1 - i) v)
  let h : Nat → Rat := fun i => ((n + 1 - i : Nat) : Rat) * (T i u * T (n + 1 - i) v)
  have hu : u * B n u v = sum g (n + 2) := by
    unfold B
    rw [← sum_mul, show n + 2 = (n + 1) + 1 from rfl, sum_shift g (n + 1)]
    have : g 0 = 0 := by simp [g]
    rw [this, Rat.zero_add]
    apply sum_congr
    intro i hi
    simp only [g]
    rw [show n + 1 - (i + 1) = n - i by omega, natCast_succ]
    have := T_succ i u
    grind
  have hv : v * B n u v = sum h (n + 2) := by
    unfold B
    rw [← sum_mul, show n + 2 = (n + 1) + 1 from rfl]
    show _ = sum h (n + 1) + h (n + 1)
    have : h (n + 1) = 0 := by simp [h]
    rw [this, Rat.add_zero]
    apply sum_congr
    intro i hi
    simp only [h]
    rw [show n + 1 - i = (n - i) + 1 by omega, natCast_succ]
    have := T_succ (n - i) v
    grind
  rw [Rat.add_mul, hu, hv, ← sum_add]
  unfold B
  rw [← sum_mul]
  apply sum_congr
  intro i hi
  simp only [g, h]
  have : (i : Rat) + ((n + 1 - i : Nat) : Rat) = (n : Rat) + 1 := by
    rw [← natCast_succ, ← Rat.natCast_add]
    congr 1; omega
  grind

/-- The binomial identity `T_n(u + v) = Σ_{i ≤ n} T_i(u) T_{n-i}(v)`. -/
theorem T_add (n : Nat) (u v : Rat) : T n (u + v) = B n u v := by
  induction n with
  | zero => show (1 : Rat) = 0 + 1 * 1; grind
  | succ n ih =>
    show T n (u + v) * (u + v) / ((n : Rat) + 1) = B (n + 1) u v
    rw [ih, Rat.mul_comm, B_step]
    have := succ_pos n
    grind

theorem E_eq_sum (w : Rat) (N : Nat) : E w N = sum (fun n => T n w) (N + 1) := by
  induction N with
  | zero => show (1 : Rat) = 0 + 1; grind
  | succ N ih =>
    show E w N + T (N + 1) w = sum (fun n => T n w) (N + 1) + T (N + 1) w
    rw [ih]

/-- `E_N(u + v) = Σ_{i ≤ N} T_i(u) · E_{N-i}(v)`. -/
theorem E_add_eq (u v : Rat) (N : Nat) :
    E (u + v) N = sum (fun i => T i u * E v (N - i)) (N + 1) := by
  induction N with
  | zero => show (1 : Rat) = 0 + 1 * 1; grind
  | succ N ih =>
    show E (u + v) N + T (N + 1) (u + v) = _
    rw [ih, T_add, B]
    have split : sum (fun i => T i u * E v (N + 1 - i)) (N + 1)
        = sum (fun i => T i u * E v (N - i)) (N + 1)
          + sum (fun i => T i u * T (N + 1 - i) v) (N + 1) := by
      rw [← sum_add]
      apply sum_congr
      intro i hi
      rw [show N + 1 - i = (N - i) + 1 by omega]
      show T i u * (E v (N - i) + T (N - i + 1) v) = _
      grind
    show _ = sum (fun i => T i u * E v (N + 1 - i)) (N + 1) + T (N + 1) u * E v (N + 1 - (N + 1))
    rw [split]
    show _ = _ + (sum (fun i => T i u * T (N + 1 - i) v) (N + 1)) + _
    have e1 : sum (fun i => T i u * T (N + 1 - i) v) (N + 1 + 1)
        = sum (fun i => T i u * T (N + 1 - i) v) (N + 1)
          + T (N + 1) u * T (N + 1 - (N + 1)) v := rfl
    rw [e1, Nat.sub_self]
    show _ = _ + _ + T (N + 1) u * 1
    have : T (N + 1) u * T 0 v = T (N + 1) u * 1 := rfl
    grind

/-- `exp(u + v) ≤ exp(u) · exp(v)` on every partial sum, for `u, v ≥ 0`. -/
theorem E_add_le {u v : Rat} (hu : 0 ≤ u) (hv : 0 ≤ v) (N : Nat) :
    E (u + v) N ≤ E u N * E v N := by
  rw [E_add_eq, E_eq_sum u N, ← sum_mul_right]
  apply sum_le
  intro i hi
  exact Rat.mul_le_mul_of_nonneg_left (E_le_of_le (by omega) hv) (T_nonneg i hu)


/-! ## `LnGe x y`: `y ≤ ln x`, stated on every Taylor partial sum of `exp` -/

/-- `LnGe x y`: every Taylor partial sum of `exp y` is at most `x`; for
`y ≥ 0` this is `exp y ≤ x`, i.e. `y ≤ ln x`. -/
def LnGe (x y : Rat) : Prop := ∀ N, E y N ≤ x

theorem E_zero (N : Nat) : E 0 N = 1 := by
  induction N with
  | zero => rfl
  | succ N ih =>
    show E 0 N + T N 0 * 0 / ((N : Rat) + 1) = 1
    rw [ih]; grind

theorem E_ge_one (N : Nat) {w : Rat} (hw : 0 ≤ w) : 1 ≤ E w N := by
  have := E_mono N (Rat.le_refl) hw
  rw [E_zero] at this; exact this

theorem lnGe_zero {x : Rat} (hx : 1 ≤ x) : LnGe x 0 := by
  intro N; rw [E_zero]; exact hx

theorem lnGe_mono {x x' y y' : Rat} (h : LnGe x y) (hx : x ≤ x') (hy' : 0 ≤ y')
    (hy : y' ≤ y) : LnGe x' y' := fun N =>
  Rat.le_trans (E_mono N hy' hy) (Rat.le_trans (h N) hx)

/-- `u ≤ ln a` and `v ≤ ln b` give `u + v ≤ ln (a·b)`. -/
theorem lnGe_add {a b u v : Rat} (hu : 0 ≤ u) (hv : 0 ≤ v) (ha : LnGe a u)
    (hb : LnGe b v) : LnGe (a * b) (u + v) := by
  intro N
  have h1 := E_add_le hu hv N
  have h2 : E u N * E v N ≤ a * E v N :=
    Rat.mul_le_mul_of_nonneg_right (ha N)
      (Rat.le_trans (by decide) (E_ge_one N hv))
  have h3 : a * E v N ≤ a * b :=
    Rat.mul_le_mul_of_nonneg_left (hb N)
      (Rat.le_trans (Rat.le_trans (by decide) (E_ge_one N hu)) (ha N))
  exact Rat.le_trans h1 (Rat.le_trans h2 h3)

/-! ## Padé -/

/-- `2(X - 1)/(X + 1) ≤ ln X` for every rational `X ≥ 1`. -/
theorem pade_lnGe {X : Rat} (hX : 1 ≤ X) : LnGe X (2 * (X - 1) / (X + 1)) := by
  intro N
  have hp : (0 : Rat) < X + 1 := by grind
  let z := (X - 1) / (X + 1)
  have hz : 0 ≤ z := div_nonneg' (by grind) hp
  have h1z : 0 < 1 - z := by
    have : 1 - z = 2 / (X + 1) := by simp only [z]; grind
    rw [this]
    apply Rat.lt_of_le_of_ne (div_nonneg' (by decide) hp)
    intro h
    have : (2 : Rat) / (X + 1) * (X + 1) = 2 := by grind
    rw [← h] at this; grind
  have key := pade_exp_le hz N
  have hx : X * (1 - z) = 1 + z := by simp only [z]; grind
  have e : 2 * (X - 1) / (X + 1) = 2 * z := by simp only [z]; grind
  rw [e]
  rw [← hx] at key
  exact Rat.le_of_mul_le_mul_right key h1z

theorem scale_pos' : (0 : Rat) < (scale : Rat) := by
  have := Rat.natCast_lt_natCast.mpr scale_pos; simpa using this

/-- The Padé term as the code computes it (Q32.64, rounded down) is at most
`ln` of its argument: `padeRaw x / 2^64 ≤ ln (x / 2^64)` for raw `x ≥ 2^64`. -/
theorem padeRaw_lnGe {x : Nat} (hx : scale ≤ x) :
    LnGe ((x : Rat) / scale) ((padeRaw x : Rat) / scale) := by
  have hS := scale_pos'
  have hxS : (scale : Rat) ≤ x := Rat.natCast_le_natCast.mpr hx
  have hX : 1 ≤ (x : Rat) / scale := by
    apply Rat.le_of_mul_le_mul_right _ hS
    have : (x : Rat) / scale * scale = x := by grind
    grind
  apply lnGe_mono (pade_lnGe hX) Rat.le_refl
  · exact div_nonneg' Rat.natCast_nonneg hS
  · -- padeRaw x · (x + S) ≤ 2 (x - S) S, cast to Rat
    obtain ⟨a, rfl⟩ := Nat.exists_eq_add_of_le hx
    have hn := padeRaw_le_exact (scale + a)
    rw [show scale + a - scale = a by omega] at hn
    have hq : (padeRaw (scale + a) : Rat) * ((scale : Rat) + a + scale)
        ≤ 2 * a * scale := by
      have := Rat.natCast_le_natCast.mpr hn
      simpa using this
    have hd : (0 : Rat) < (scale : Rat) * ((scale : Rat) + a + scale) := by
      have := @Rat.natCast_nonneg a
      exact Rat.mul_pos hS (by grind)
    apply Rat.le_of_mul_le_mul_right _ hd
    have e1 : (padeRaw (scale + a) : Rat) / scale * ((scale : Rat) * ((scale : Rat) + a + scale))
        = (padeRaw (scale + a) : Rat) * ((scale : Rat) + a + scale) := by grind
    have e2 : 2 * (((scale + a : Nat) : Rat) / scale - 1) / (((scale + a : Nat) : Rat) / scale + 1)
        * ((scale : Rat) * ((scale : Rat) + a + scale)) = 2 * a * scale := by
      rw [Rat.natCast_add]
      have : (scale : Rat) + a + scale ≠ 0 := by have := @Rat.natCast_nonneg a; grind
      grind
    rw [e1, e2]; exact hq

/-! ## The constant `c ≤ ln 10` -/

/-- The code's `ln_10 = Fixed::from_parts(2, 0x4D763776AAA2B05B)`, raw. -/
def lnTenRaw : Nat := 2 * 2 ^ 64 + 0x4D763776AAA2B05B

theorem lnTen_numeric :
    E ((lnTenRaw : Rat) / (scale : Rat)) 40 + T 40 ((lnTenRaw : Rat) / (scale : Rat)) ≤ 10 := by
  decide +kernel

theorem lnTen_lnGe : LnGe 10 ((lnTenRaw : Rat) / scale) := by
  have hS := scale_pos'
  have hw : 0 ≤ (lnTenRaw : Rat) / scale := div_nonneg' Rat.natCast_nonneg hS
  have hM : 2 * ((lnTenRaw : Rat) / scale) ≤ ((40 : Nat) : Rat) + 1 := by decide +kernel
  intro N
  exact Rat.le_trans (E_tail hw hM N) lnTen_numeric

/-! ## The whole estimate -/

/-- `k` additions of `c`: `k·c / 2^64 ≤ ln (10^k)`. -/
theorem lnTen_pow_lnGe (k : Nat) :
    LnGe ((10 : Rat) ^ k) ((k : Rat) * ((lnTenRaw : Rat) / scale)) := by
  have hw : 0 ≤ (lnTenRaw : Rat) / scale := div_nonneg' Rat.natCast_nonneg scale_pos'
  induction k with
  | zero =>
    have : ((0 : Nat) : Rat) * ((lnTenRaw : Rat) / scale) = 0 := by simp
    rw [this, Rat.pow_zero]; exact lnGe_zero (by decide)
  | succ k ih =>
    have hk : 0 ≤ (k : Rat) * ((lnTenRaw : Rat) / scale) :=
      Rat.mul_nonneg Rat.natCast_nonneg hw
    have h := lnGe_add hk hw ih lnTen_lnGe
    rw [Rat.pow_succ, natCast_succ]
    have e : ((k : Rat) + 1) * ((lnTenRaw : Rat) / scale)
        = (k : Rat) * ((lnTenRaw : Rat) / scale) + (lnTenRaw : Rat) / scale := by grind
    rw [e]; exact h

/-- The Rust loop `while x > 10 { x /= 10 }` stops with `x ≥ 1`: one division of
a raw `x > 10·2^64` leaves at least `2^64`. -/
theorem loop_keeps_ge_one {x : Nat} (h : 10 * scale < x) : scale ≤ x / 10 := by
  rw [Nat.le_div_iff_mul_le (by decide)]; omega

/-- **C2, the `ln` estimate.** For a raw ratio `r` and any `k` with
`⌊r / 10^k⌋ ≥ 2^64` (the Rust loop guarantees this, `loop_keeps_ge_one`), the
estimate `k·c + padeRaw ⌊r / 10^k⌋` computed by `ln_estimate` satisfies
`estimate / 2^64 ≤ ln (r / 2^64)`. -/
theorem estimate_lnGe (r k : Nat) (hx : scale ≤ r / 10 ^ k) :
    LnGe ((r : Rat) / scale) (((k * lnTenRaw + padeRaw (r / 10 ^ k) : Nat) : Rat) / scale) := by
  have hS := scale_pos'
  have hw : 0 ≤ (lnTenRaw : Rat) / scale := div_nonneg' Rat.natCast_nonneg hS
  have h1 := lnTen_pow_lnGe k
  have h2 := padeRaw_lnGe hx
  have h := lnGe_add (Rat.mul_nonneg Rat.natCast_nonneg hw)
    (div_nonneg' Rat.natCast_nonneg hS) h1 h2
  apply lnGe_mono h
  · -- 10^k · ⌊r/10^k⌋ ≤ r
    have hn : 10 ^ k * (r / 10 ^ k) ≤ r := Nat.mul_div_le r (10 ^ k)
    have hq : ((10 : Rat) ^ k) * ((r / 10 ^ k : Nat) : Rat) ≤ (r : Rat) := by
      have := Rat.natCast_le_natCast.mpr hn
      simpa using this
    apply Rat.le_of_mul_le_mul_right _ hS
    have e1 : (10 : Rat) ^ k * (((r / 10 ^ k : Nat) : Rat) / scale) * scale
        = ((10 : Rat) ^ k) * ((r / 10 ^ k : Nat) : Rat) := by grind
    have e2 : (r : Rat) / scale * scale = r := by grind
    rw [e1, e2]; exact hq
  · exact div_nonneg' Rat.natCast_nonneg hS
  · have : (((k * lnTenRaw + padeRaw (r / 10 ^ k) : Nat) : Rat) / scale)
        = (k : Rat) * ((lnTenRaw : Rat) / scale) + (padeRaw (r / 10 ^ k) : Rat) / scale := by
      rw [Rat.natCast_add, Rat.natCast_mul]; grind
    rw [this]; exact Rat.le_refl

end KelvinProofs.LnBound
