/-
# Floyd cycle detection: correctness for every step function

A transcription of `find_cycle` (`kelvin-core/src/period_detection.rs`) over an
arbitrary type of states with decidable equality, with no bound on the number of
states. The Kani harnesses check the Rust code itself, but only on 6 states.

## What is proved

* soundness: a returned `(mu, lambda)` is the exact pre-period and the exact
  minimal period (`findCycle_sound`);
* completeness: if `mu + lambda ≤ max` the pair is returned
  (`findCycle_complete`);
* `none` means exactly that no `k` in `1..max` has `x_k = x_{2k}`
  (`findCycle_eq_none_iff`);
* once phase 1 meets, the two unbounded `while` loops of the Rust code stop
  within `max` iterations (`findCycle_of_meet`);
* on `n` states a budget of `n` steps always finds the cycle
  (`findCycle_finite`).

## What is not proved

* that the Rust code matches this transcription (it was compared by reading);
* anything about the period of the n-body simulation: its state space is far
  too large for the finite-state bound to say anything useful.
-/
import Init

namespace KelvinProofs.Floyd

variable {α : Type} (f : α → α) (x0 : α)

/-- Apply `f` to a state `n` times. -/
def iter : Nat → α → α
  | 0, x => x
  | n + 1, x => iter n (f x)

/-- The `n`-th state of the trajectory starting at `x0`. -/
def seq (n : Nat) : α := iter f n x0

theorem iter_add (m n : Nat) (x : α) : iter f (m + n) x = iter f n (iter f m x) := by
  induction m generalizing x with
  | zero => simp [iter]
  | succ m ih =>
      rw [Nat.succ_add]
      simp [iter, ih]

theorem seq_add (n d : Nat) : seq f x0 (n + d) = iter f d (seq f x0 n) :=
  iter_add f n d x0

theorem seq_succ (n : Nat) : seq f x0 (n + 1) = f (seq f x0 n) :=
  seq_add f x0 n 1

/-- A repeat at index `m` persists at every later index. -/
theorem repeat_later {m p n : Nat} (h : seq f x0 (m + p) = seq f x0 m) (hn : m ≤ n) :
    seq f x0 (n + p) = seq f x0 n := by
  obtain ⟨d, rfl⟩ := Nat.exists_eq_add_of_le hn
  have e : m + d + p = m + p + d := by omega
  rw [e, seq_add f x0 (m + p) d, h, ← seq_add]

theorem repeat_mul {m p n : Nat} (h : seq f x0 (m + p) = seq f x0 m) (hn : m ≤ n)
    (k : Nat) : seq f x0 (n + k * p) = seq f x0 n := by
  induction k with
  | zero => simp
  | succ k ih =>
      have e : n + (k + 1) * p = n + k * p + p := by
        rw [Nat.succ_mul]; omega
      rw [e, repeat_later f x0 h (Nat.le_trans hn (Nat.le_add_right _ _)), ih]

/-- `mu` is the exact pre-period and `lam` the exact minimal period. -/
structure IsCycle (mu lam : Nat) : Prop where
  pos : 0 < lam
  closes : seq f x0 (mu + lam) = seq f x0 mu
  mu_min : ∀ m p, 0 < p → seq f x0 (m + p) = seq f x0 m → mu ≤ m
  lam_min : ∀ p, 0 < p → seq f x0 (mu + p) = seq f x0 mu → lam ≤ p

theorem IsCycle.unique {a b c d : Nat} (h : IsCycle f x0 a b) (k : IsCycle f x0 c d) :
    a = c ∧ b = d := by
  have hac : a = c :=
    Nat.le_antisymm (h.mu_min c d k.pos k.closes) (k.mu_min a b h.pos h.closes)
  subst hac
  exact ⟨rfl, Nat.le_antisymm (h.lam_min d k.pos k.closes) (k.lam_min b h.pos h.closes)⟩

/-- On the cycle, states repeat only at multiples of the period. -/
theorem IsCycle.mod_eq_zero {mu lam n d : Nat} (c : IsCycle f x0 mu lam)
    (hn : mu ≤ n) (h : seq f x0 (n + d) = seq f x0 n) : d % lam = 0 := by
  have hr : d % lam < lam := Nat.mod_lt _ c.pos
  have hsplit : n + d % lam + d / lam * lam = n + d := by
    have := Nat.mod_add_div d lam
    rw [Nat.mul_comm] at this
    omega
  have h1 : seq f x0 (n + d % lam) = seq f x0 n := by
    have h2 := repeat_mul f x0 c.closes
      (Nat.le_trans hn (Nat.le_add_right n (d % lam))) (d / lam)
    rw [hsplit, h] at h2
    exact h2.symm
  have hN : n ≤ mu + n * lam :=
    Nat.le_trans (Nat.le_mul_of_pos_right n c.pos) (Nat.le_add_left _ _)
  have h3 := repeat_later f x0 h1 hN
  have e : mu + n * lam + d % lam = mu + d % lam + n * lam := by omega
  rw [e, repeat_mul f x0 c.closes (Nat.le_add_right mu (d % lam)) n,
    repeat_mul f x0 c.closes (Nat.le_refl mu) n] at h3
  rcases Nat.eq_zero_or_pos (d % lam) with h0 | hpos
  · exact h0
  · have := c.lam_min _ hpos h3
    omega

/-- Least number satisfying a predicate that holds somewhere. -/
theorem exists_least (P : Nat → Prop) (n : Nat) (hn : P n) :
    ∃ m, m ≤ n ∧ P m ∧ ∀ k, k < m → ¬ P k := by
  induction n using Nat.strongRecOn with
  | ind n ih =>
      by_cases h : ∃ k, k < n ∧ P k
      · obtain ⟨k, hk, hPk⟩ := h
        obtain ⟨m, hm, hPm, hmin⟩ := ih k hk hPk
        exact ⟨m, by omega, hPm, hmin⟩
      · exact ⟨n, Nat.le_refl _, hn, fun k hk hPk => h ⟨k, hk, hPk⟩⟩

/-- Any repeat yields an exact cycle no longer than the repeat. -/
theorem exists_isCycle {m p : Nat} (hp : 0 < p) (h : seq f x0 (m + p) = seq f x0 m) :
    ∃ mu lam, IsCycle f x0 mu lam ∧ mu ≤ m ∧ lam ≤ p := by
  obtain ⟨mu, hmu, ⟨q, hq, hqr⟩, hmin⟩ :=
    exists_least (fun a => ∃ q, 0 < q ∧ seq f x0 (a + q) = seq f x0 a) m ⟨p, hp, h⟩
  obtain ⟨lam, _, ⟨hl, hlr⟩, hlmin⟩ :=
    exists_least (fun b => 0 < b ∧ seq f x0 (mu + b) = seq f x0 mu) q ⟨hq, hqr⟩
  have c : IsCycle f x0 mu lam := by
    refine ⟨hl, hlr, ?_, ?_⟩
    · intro a b hb hab
      rcases Nat.lt_or_ge a mu with hlt | hge
      · exact absurd ⟨b, hb, hab⟩ (hmin a hlt)
      · exact hge
    · intro b hb hbr
      rcases Nat.lt_or_ge b lam with hlt | hge
      · exact absurd ⟨hb, hbr⟩ (hlmin b hlt)
      · exact hge
  refine ⟨mu, lam, c, hmu, ?_⟩
  have hdiv := c.mod_eq_zero f x0 hmu h
  exact Nat.le_of_dvd hp (Nat.dvd_of_mod_eq_zero hdiv)

/-- The tortoise and hare are equal at some index no later than `mu + lam`. -/
theorem IsCycle.meets {mu lam : Nat} (c : IsCycle f x0 mu lam) :
    ∃ k, 0 < k ∧ k ≤ mu + lam ∧ seq f x0 k = seq f x0 (2 * k) := by
  have hdm := Nat.div_add_mod mu lam
  have hr := Nat.mod_lt mu c.pos
  have hk : (mu / lam + 1) * lam = lam * (mu / lam) + lam := by
    rw [Nat.succ_mul, Nat.mul_comm]
  have hpos := c.pos
  refine ⟨(mu / lam + 1) * lam, by omega, by omega, ?_⟩
  have h := repeat_mul f x0 c.closes
    (n := (mu / lam + 1) * lam) (by omega) (mu / lam + 1)
  rw [Nat.two_mul]
  exact h.symm

variable [DecidableEq α]

/-- Phase 1: advance the tortoise once and the hare twice until they are equal.
Returns the iteration count and the meeting state. -/
def phase1 : Nat → α → α → Nat → Option (Nat × α)
  | 0, _, _, _ => none
  | fuel + 1, t, h, k =>
      if f t = f (f h) then some (k + 1, f (f h))
      else phase1 fuel (f t) (f (f h)) (k + 1)

/-- Phase 2: advance both once until equal, counting `mu`. -/
def phase2 : Nat → α → α → Nat → Option (Nat × α)
  | 0, t, h, mu => if t = h then some (mu, t) else none
  | fuel + 1, t, h, mu =>
      if t = h then some (mu, t) else phase2 fuel (f t) (f h) (mu + 1)

/-- Phase 3: advance the hare until it is back at the tortoise, counting
`lambda`. -/
def phase3 : Nat → α → α → Nat → Option Nat
  | 0, t, h, lam => if t = h then some lam else none
  | fuel + 1, t, h, lam =>
      if t = h then some lam else phase3 fuel t (f h) (lam + 1)

/-- `find_cycle`. The Rust loops of phases 2 and 3 have no bound; here they get
`max` iterations, which `findCycle_of_meet` shows is always enough. -/
def findCycle (max : Nat) : Option (Nat × Nat) :=
  match phase1 f max x0 x0 0 with
  | none => none
  | some (_, h) =>
    match phase2 f max x0 h 0 with
    | none => none
    | some (mu, t) =>
      match phase3 f max t (f t) 1 with
      | none => none
      | some lam => some (mu, lam)

theorem phase1_some (fuel k j : Nat) (s : α)
    (h : phase1 f fuel (seq f x0 k) (seq f x0 (2 * k)) k = some (j, s)) :
    k < j ∧ j ≤ k + fuel ∧ s = seq f x0 (2 * j) ∧ seq f x0 j = seq f x0 (2 * j) := by
  induction fuel generalizing k with
  | zero => simp [phase1] at h
  | succ fuel ih =>
      simp only [phase1, ← seq_succ] at h
      split at h
      · rename_i heq
        simp only [Option.some.injEq, Prod.mk.injEq] at h
        obtain ⟨rfl, rfl⟩ := h
        exact ⟨by omega, by omega, rfl, heq⟩
      · obtain ⟨h1, h2, h3, h4⟩ := ih (k + 1) h
        exact ⟨by omega, by omega, h3, h4⟩

theorem phase1_none (fuel k : Nat)
    (h : phase1 f fuel (seq f x0 k) (seq f x0 (2 * k)) k = none) :
    ∀ i, k < i → i ≤ k + fuel → seq f x0 i ≠ seq f x0 (2 * i) := by
  induction fuel generalizing k with
  | zero => intro i h1 h2; omega
  | succ fuel ih =>
      simp only [phase1, ← seq_succ] at h
      split at h
      · simp at h
      · rename_i hne
        intro i h1 h2
        rcases Nat.eq_or_lt_of_le (Nat.succ_le_of_lt h1) with he | hlt
        · have e : i = k + 1 := by omega
          subst e
          exact hne
        · exact ih (k + 1) h i hlt (by omega)

theorem phase2_spec (c J fuel mu : Nat) (hle : mu ≤ J) (hfuel : J - mu ≤ fuel)
    (hit : seq f x0 J = seq f x0 (c + J))
    (miss : ∀ i, mu ≤ i → i < J → seq f x0 i ≠ seq f x0 (c + i)) :
    phase2 f fuel (seq f x0 mu) (seq f x0 (c + mu)) mu = some (J, seq f x0 J) := by
  induction fuel generalizing mu with
  | zero =>
      have e : mu = J := by omega
      subst e
      simp [phase2, ← hit]
  | succ fuel ih =>
      rcases Nat.eq_or_lt_of_le hle with e | hlt
      · subst e
        simp [phase2, ← hit]
      · have hne := miss mu (Nat.le_refl _) hlt
        have e : c + mu + 1 = c + (mu + 1) := by omega
        simp only [phase2, hne, ↓reduceIte, ← seq_succ, e]
        exact ih (mu + 1) hlt (by omega) (fun i hi => miss i (by omega))

theorem phase3_spec (M L fuel lam : Nat) (hle : lam ≤ L) (hfuel : L - lam ≤ fuel)
    (hit : seq f x0 M = seq f x0 (M + L))
    (miss : ∀ i, lam ≤ i → i < L → seq f x0 M ≠ seq f x0 (M + i)) :
    phase3 f fuel (seq f x0 M) (seq f x0 (M + lam)) lam = some L := by
  induction fuel generalizing lam with
  | zero =>
      have e : lam = L := by omega
      subst e
      simp [phase3, ← hit]
  | succ fuel ih =>
      rcases Nat.eq_or_lt_of_le hle with e | hlt
      · subst e
        simp [phase3, ← hit]
      · have hne := miss lam (Nat.le_refl _) hlt
        have e : M + lam + 1 = M + (lam + 1) := by omega
        simp only [phase3, hne, ↓reduceIte, ← seq_succ, e]
        exact ih (lam + 1) hlt (by omega) (fun i hi => miss i (by omega))

/-- Once the tortoise and hare meet at `k ≤ max`, phases 2 and 3 stop within
their budget and return the exact cycle. -/
theorem findCycle_of_meet {max k : Nat} (hk : 0 < k) (hmax : k ≤ max)
    (hmeet : seq f x0 k = seq f x0 (2 * k)) :
    ∃ mu lam, IsCycle f x0 mu lam ∧ findCycle f x0 max = some (mu, lam) := by
  have h0 : seq f x0 0 = x0 := rfl
  cases h1 : phase1 f max x0 x0 0 with
  | none =>
      exact absurd hmeet (phase1_none f x0 max 0 h1 k hk (by omega))
  | some r =>
      obtain ⟨j, s⟩ := r
      obtain ⟨hj, hjmax, hs, hjmeet⟩ := phase1_some f x0 max 0 j s h1
      have hrep : seq f x0 (j + j) = seq f x0 j := by
        rw [← Nat.two_mul]; exact hjmeet.symm
      obtain ⟨mu, lam, c, hmu, hlam⟩ := exists_isCycle f x0 hj hrep
      have hmod : j % lam = 0 := c.mod_eq_zero f x0 hmu hrep
      have hmod2 : (2 * j) % lam = 0 := by
        rw [Nat.mul_mod, hmod]; simp
      -- Phase 2 stops exactly at `mu`.
      have hit : seq f x0 mu = seq f x0 (2 * j + mu) := by
        have hm := Nat.div_add_mod (2 * j) lam
        rw [hmod2, Nat.add_zero, Nat.mul_comm] at hm
        have := repeat_mul f x0 c.closes (Nat.le_refl mu) (2 * j / lam)
        rw [hm, Nat.add_comm] at this
        exact this.symm
      have miss : ∀ i, 0 ≤ i → i < mu → seq f x0 i ≠ seq f x0 (2 * j + i) := by
        intro i _ hi heq
        have := c.mu_min i (2 * j) (by omega) (by rw [Nat.add_comm]; exact heq.symm)
        omega
      have p2 := phase2_spec f x0 (2 * j) mu max 0 (Nat.zero_le _) (by omega) hit miss
      rw [h0, Nat.add_zero, ← hs] at p2
      -- Phase 3 stops exactly at `lam`.
      have p3 := phase3_spec f x0 mu lam max 1 c.pos (by omega) c.closes.symm
        (fun i hi hlt heq => by
          have := c.lam_min i hi heq.symm
          omega)
      rw [seq_succ] at p3
      refine ⟨mu, lam, c, ?_⟩
      simp only [findCycle, h1, p2, p3]

/-- A returned pair is the exact pre-period and minimal period. -/
theorem findCycle_sound {max mu lam : Nat} (h : findCycle f x0 max = some (mu, lam)) :
    IsCycle f x0 mu lam := by
  cases h1 : phase1 f max x0 x0 0 with
  | none => simp [findCycle, h1] at h
  | some r =>
      obtain ⟨j, s⟩ := r
      obtain ⟨hj, hjmax, _, hjmeet⟩ := phase1_some f x0 max 0 j s h1
      obtain ⟨a, b, c, e⟩ :=
        findCycle_of_meet f x0 hj (by omega : j ≤ max) hjmeet
      rw [e] at h
      simp only [Option.some.injEq, Prod.mk.injEq] at h
      obtain ⟨rfl, rfl⟩ := h
      exact c

/-- A cycle that fits in the budget is always found. -/
theorem findCycle_complete {max mu lam : Nat} (c : IsCycle f x0 mu lam)
    (hmax : mu + lam ≤ max) : findCycle f x0 max = some (mu, lam) := by
  obtain ⟨k, hk, hle, hmeet⟩ := c.meets f x0
  obtain ⟨a, b, c', e⟩ := findCycle_of_meet f x0 hk (by omega : k ≤ max) hmeet
  obtain ⟨rfl, rfl⟩ := c.unique f x0 c'
  exact e

/-- `none` means exactly that tortoise and hare never met within the budget. -/
theorem findCycle_eq_none_iff (max : Nat) :
    findCycle f x0 max = none ↔
      ∀ k, 0 < k → k ≤ max → seq f x0 k ≠ seq f x0 (2 * k) := by
  constructor
  · intro h k hk hle hmeet
    obtain ⟨_, _, _, e⟩ := findCycle_of_meet f x0 hk hle hmeet
    rw [e] at h
    simp at h
  · intro h
    cases h1 : phase1 f max x0 x0 0 with
    | none => simp [findCycle, h1]
    | some r =>
        obtain ⟨j, s⟩ := r
        obtain ⟨hj, hjmax, _, hjmeet⟩ := phase1_some f x0 max 0 j s h1
        exact absurd hjmeet (h j hj (by omega))

/-- Pigeonhole: `n + 1` values below `n` contain a repeat. -/
theorem pigeonhole (n : Nat) (g : Nat → Nat) (hg : ∀ i, i ≤ n → g i < n) :
    ∃ i j, i < j ∧ j ≤ n ∧ g i = g j := by
  induction n generalizing g with
  | zero => exact absurd (hg 0 (Nat.le_refl 0)) (Nat.not_lt_zero _)
  | succ n ih =>
      by_cases h : ∃ i, i ≤ n ∧ g i = g (n + 1)
      · obtain ⟨i, hi, he⟩ := h
        exact ⟨i, n + 1, by omega, Nat.le_refl _, he⟩
      · have hno : ∀ i, i ≤ n → g i ≠ g (n + 1) := fun i hi he => h ⟨i, hi, he⟩
        -- Rename the value `n`, if used, to the unused value `g (n + 1)`.
        have hg' : ∀ i, i ≤ n → (if g i = n then g (n + 1) else g i) < n := by
          intro i hi
          have h1 := hg i (by omega)
          have h2 := hg (n + 1) (Nat.le_refl _)
          have h3 := hno i hi
          split <;> omega
        obtain ⟨i, j, hij, hj, he⟩ := ih _ hg'
        refine ⟨i, j, hij, by omega, ?_⟩
        have hi' := hno i (by omega)
        have hj' := hno j hj
        split at he <;> split at he <;> omega

/-- With `n` states, a budget of at least `n` steps always finds the cycle. -/
theorem findCycle_finite {n max : Nat} (g : Fin n → Fin n) (start : Fin n)
    (hmax : n ≤ max) :
    ∃ mu lam, mu + lam ≤ n ∧ IsCycle g start mu lam ∧
      findCycle g start max = some (mu, lam) := by
  obtain ⟨i, j, hij, hj, he⟩ :=
    pigeonhole n (fun k => (seq g start k).val) (fun k _ => (seq g start k).isLt)
  have hrep : seq g start (i + (j - i)) = seq g start i := by
    have e : i + (j - i) = j := by omega
    rw [e]
    exact (Fin.ext he).symm
  obtain ⟨mu, lam, c, hmu, hlam⟩ := exists_isCycle g start (by omega : 0 < j - i) hrep
  exact ⟨mu, lam, by omega, c, findCycle_complete g start c (by omega)⟩

end KelvinProofs.Floyd
