/-
# C3: the search space and the exponent arithmetic (Q17)

C3 (`documentation/formal_verification/C3/readme.md`) says that recovering an
orbital configuration from its keystream needs `Ω(√|Θ|) = Ω(2^960)` quantum
queries. Stated precisely (TODO item 5), it is a quantum query lower bound in
the quantum random-oracle model. It is neither a statement about Kelvin's
integer arithmetic nor a statistical one, and this library has no model of
quantum algorithms, so the bound itself is **not** proved here. Its core is a
literature theorem (Zalka 1999; Bennett–Bernstein–Brassard–Vazirani 1997).

This file proves the two parts of the precise statement that are counting and
arithmetic:

* `generated_image_le`: a key generator that is a function of a `b`-bit seed
  produces at most `2^b` distinct configurations. `kelvin keygen` is a
  function of the state of a fresh `rand::thread_rng()` (a 256-bit ChaCha12
  key), so the search space an attacker faces is at most `2^256`, not
  `|Θ| ≥ 2^1920`.
* `query_exponent`: if a `q`-query search succeeds with probability at least
  `2^-a` and the literature bound `success ≤ c·(q+1)²·t / 2^n` holds with
  `c ≤ 2^γ` and `t ≤ 2^τ` preimages per keystream, then
  `2^n ≤ 2^(a+γ+τ) · (q+1)²`.
* `seed_space_sqrt`, `generated_bound_le_2_128`: over a space of at most
  `2^256` seeds that bound can never ask for more than `2^128` (squared:
  `2^256`) queries, which `2^128` Grover iterations already reach. So no
  argument of this form gives `Ω(2^960)` for generated keys.

## What is not proved

* the quantum query lower bound itself (needs a quantum query model);
* that SHAKE256/the extraction behaves as a random oracle (an assumption);
* `t`, the number of seeds sharing a keystream (injectivity of
  seed → configuration → extraction input is not checked);
* that `kelvin keygen` is the first use of `thread_rng` in its process
  (read from `kelvin-cli/src/keygen.rs`, not proved).
-/

namespace KelvinProofs.QuantumSearchSpace

/-- The configurations a generator `gen` can output from seeds `< 2^b`. -/
def generated {α : Type} (gen : Nat → α) (b : Nat) : List α :=
  (List.range (2 ^ b)).map gen

/-- Every output of `gen` on a seed `< 2^b` is in `generated gen b`. -/
theorem mem_generated {α : Type} (gen : Nat → α) {b s : Nat} (hs : s < 2 ^ b) :
    gen s ∈ generated gen b := by
  unfold generated
  exact List.mem_map.mpr ⟨s, List.mem_range.mpr hs, rfl⟩

/-- A generator driven by a `b`-bit seed outputs at most `2^b` distinct values:
any duplicate-free list of its outputs has length at most `2^b`. -/
theorem generated_image_le {α : Type} (gen : Nat → α) (b : Nat) (l : List α)
    (hnd : l.Nodup) (hl : ∀ x ∈ l, ∃ s, s < 2 ^ b ∧ gen s = x) :
    l.length ≤ 2 ^ b := by
  have hsub : l ⊆ generated gen b := by
    intro x hx
    obtain ⟨s, hs, rfl⟩ := hl x hx
    exact mem_generated gen hs
  have h := List.Nodup.length_le_of_subset hnd hsub
  simpa [generated] using h

/-- The case of `kelvin keygen`: a 256-bit seed gives at most `2^256`
distinct configurations, far below the `2^1920` of the representable space. -/
theorem keygen_image_le {α : Type} (gen : Nat → α) (l : List α)
    (hnd : l.Nodup) (hl : ∀ x ∈ l, ∃ s, s < 2 ^ 256 ∧ gen s = x) :
    l.length ≤ 2 ^ 256 :=
  generated_image_le gen 256 l hnd hl

set_option exponentiation.threshold 2000 in
/-- The representable-space figure used by C3 is not the generated one. -/
theorem seed_space_lt_representable : (2 : Nat) ^ 256 < 2 ^ 1920 :=
  Nat.pow_lt_pow_right (by decide) (by decide : 256 < 1920)

/-- Exponent form of a query bound `success ≤ c·(q+1)²·t / 2^n`, written
without division: success at least `2^-a` means `2^n ≤ 2^a·c·(q+1)²·t`. -/
theorem query_exponent {n a γ τ c t q : Nat}
    (hsucc : 2 ^ n ≤ 2 ^ a * c * (q + 1) ^ 2 * t)
    (hc : c ≤ 2 ^ γ) (ht : t ≤ 2 ^ τ) :
    2 ^ n ≤ 2 ^ (a + γ + τ) * (q + 1) ^ 2 := by
  have h1 : 2 ^ a * c * (q + 1) ^ 2 * t ≤ 2 ^ a * 2 ^ γ * (q + 1) ^ 2 * 2 ^ τ :=
    Nat.mul_le_mul (Nat.mul_le_mul_right _ (Nat.mul_le_mul_left _ hc)) ht
  have h2 : 2 ^ a * 2 ^ γ * (q + 1) ^ 2 * 2 ^ τ = 2 ^ (a + γ + τ) * (q + 1) ^ 2 := by
    rw [Nat.pow_add, Nat.pow_add]
    simp only [Nat.mul_assoc, Nat.mul_comm]
  omega

/-- Grover over the seeds: `2^128` iterations reach a space of `2^256`. -/
theorem seed_space_sqrt : ((2 : Nat) ^ 128) ^ 2 = 2 ^ 256 := by
  rw [← Nat.pow_mul]

/-- No `√N`-type bound over a space of at most `2^256` elements asks for more
than `2^128` queries: `q + 1 = 2^128` satisfies `N ≤ (q+1)²` for every such
`N`, so the bound cannot force `q + 1` above `2^128`. -/
theorem generated_bound_le_2_128 {N : Nat} (hN : N ≤ 2 ^ 256) :
    N ≤ ((2 : Nat) ^ 128) ^ 2 := by
  rw [seed_space_sqrt]; exact hN

/-- Even with constant success (`a = 0`), constant `c = 1` and unique
preimages (`t = 1`), the bound over `2^256` seeds gives `(q+1)² ≥ 2^256`,
i.e. `q + 1 ≥ 2^128`, and nothing more. -/
theorem keygen_query_bound {q : Nat}
    (hsucc : 2 ^ 256 ≤ 2 ^ 0 * 1 * (q + 1) ^ 2 * 1) :
    2 ^ 128 ≤ q + 1 := by
  have h : 2 ^ 256 ≤ (q + 1) ^ 2 := by simpa using hsucc
  rw [← seed_space_sqrt] at h
  exact (Nat.pow_le_pow_iff_left (by decide)).mp h

end KelvinProofs.QuantumSearchSpace
