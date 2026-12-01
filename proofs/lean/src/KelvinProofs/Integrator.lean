/-
# Velocity Verlet integrator (integer model)

Models the kick-drift-kick scheme of `kelvin-core/src/integrator.rs::verlet_step`:

1. kick:  `v ← v + a * dt/2`
2. drift: `x ← x + v * dt`   (using the velocity *after* the first kick)
3. kick:  `v ← v + a' * dt/2`

Accelerations are kept as opaque integer values, so the theorems below concern
the *scheduling* of the update (half-steps, ordering, reversibility) rather than
the gravitational force law, which is modelled in `KelvinProofs.Gravity`.

The second half (`stepR`) models the step as the Rust code rounds it, with the
acceleration, half-kick and drift as arbitrary functions, and proves that it
can be undone exactly (`unstepR_stepR`), hence is injective for any number of
steps (`iterate_stepR_injective`), and that it runs backwards under velocity
reversal when the drift rounds symmetrically (`stepR_time_reversal`).
-/
import Init

namespace KelvinProofs.Integrator

/-- One Cartesian coordinate of a body, in raw Q32.64 units. -/
structure Body where
  pos : Int
  vel : Int
deriving Repr, DecidableEq

/-- Velocity kick over an interval `halfDt`. -/
def kick (v a halfDt : Int) : Int := v + a * halfDt

/-- Position drift over a full step. -/
def drift (pos v dt : Int) : Int := pos + v * dt

/-- One kick-drift-kick step, matching `verlet_step`. -/
def step (pos vel a a' halfDt dt : Int) : Int × Int :=
  let v1 := kick vel a halfDt
  let x1 := drift pos v1 dt
  let v2 := kick v1 a' halfDt
  (x1, v2)

/-- The drift uses the velocity *after* the first (half) kick. -/
theorem step_fst (pos vel a a' halfDt dt : Int) :
    (step pos vel a a' halfDt dt).1 = pos + (vel + a * halfDt) * dt := by
  simp [step, kick, drift]

/-- Both kicks use the half timestep. -/
theorem step_snd (pos vel a a' halfDt dt : Int) :
    (step pos vel a a' halfDt dt).2 = (vel + a * halfDt) + a' * halfDt := by
  simp [step, kick, drift]

/-- Time-reversibility of the scheme: undoing the second kick, the drift, and
the first kick (with negated half-steps) recovers the original state exactly. -/
theorem step_reversible (pos vel a a' halfDt dt : Int) :
    (let p := step pos vel a a' halfDt dt
     let v1 := p.2 - a' * halfDt
     let x0 := p.1 - v1 * dt
     let v0 := v1 - a * halfDt
     x0 = pos ∧ v0 = vel) := by
  simp [step, kick, drift]

/-- Iterate a state map `n` times. -/
def iterate {α : Type} (f : α → α) : Nat → α → α
  | 0, x => x
  | n + 1, x => iterate f n (f x)

theorem iterate_zero {α : Type} (f : α → α) (x : α) : iterate f 0 x = x := rfl

theorem iterate_succ {α : Type} (f : α → α) (n : Nat) (x : α) :
    iterate f (n + 1) x = iterate f n (f x) := rfl

/-- Running zero simulation steps is the identity, matching `simulate(.., 0, ..)`. -/
theorem simulate_zero {α : Type} (f : α → α) (x : α) : iterate f 0 x = x :=
  iterate_zero f x

/-! ## The real step, with rounding, is a bijection (open item C1)

`step_reversible` above multiplies exactly. The Rust step rounds: every product
is a `Fixed::mul`, and the accelerations come from `compute_accelerations`,
which rounds too. What makes the step undoable does not depend on how it
rounds: each stage adds to one variable a value computed only from the other.

Here the whole state is modelled: `x` and `v` give every coordinate of every
body (index → raw value), `A` is the acceleration of every coordinate as any
function of all the positions, `K` turns an acceleration into a half-step
velocity change (`a * dt/2`, rounded), and `D` turns a velocity into a
position change (`v * dt`, rounded). None of them is assumed to be linear,
exact or continuous. Integers are unbounded here; `i128` addition wraps, and a
wrapping addition is undone by a wrapping subtraction in the same way. -/

/-- A state: every coordinate of every body, positions and velocities. -/
abbrev Coords := Nat → Int

/-- One kick-drift-kick step with arbitrary rounding, as `verlet_step` runs it. -/
def stepR (A : Coords → Coords) (K D : Int → Int) (s : Coords × Coords) :
    Coords × Coords :=
  let v1 : Coords := fun i => s.2 i + K (A s.1 i)
  let x1 : Coords := fun i => s.1 i + D (v1 i)
  let v2 : Coords := fun i => v1 i + K (A x1 i)
  (x1, v2)

/-- Its inverse: the stages undone in reverse order. -/
def unstepR (A : Coords → Coords) (K D : Int → Int) (t : Coords × Coords) :
    Coords × Coords :=
  let v1 : Coords := fun i => t.2 i - K (A t.1 i)
  let x0 : Coords := fun i => t.1 i - D (v1 i)
  let v0 : Coords := fun i => v1 i - K (A x0 i)
  (x0, v0)

/-- **Undoing a step gives the state back**, whatever `A`, `K` and `D` are. -/
theorem unstepR_stepR (A : Coords → Coords) (K D : Int → Int) (s : Coords × Coords) :
    unstepR A K D (stepR A K D s) = s := by
  obtain ⟨x, v⟩ := s
  simp only [stepR, unstepR, Int.add_sub_cancel]

/-- **So the step is injective**: two states that end alike were alike. -/
theorem stepR_injective (A : Coords → Coords) (K D : Int → Int) {s t : Coords × Coords}
    (h : stepR A K D s = stepR A K D t) : s = t := by
  have := congrArg (unstepR A K D) h
  rwa [unstepR_stepR, unstepR_stepR] at this

/-- And so is every number of steps. -/
theorem iterate_stepR_injective (A : Coords → Coords) (K D : Int → Int) :
    ∀ (n : Nat) {s t : Coords × Coords},
      iterate (stepR A K D) n s = iterate (stepR A K D) n t → s = t := by
  intro n
  induction n with
  | zero => intro s t h; exact h
  | succ n ih =>
    intro s t h
    exact stepR_injective A K D (ih h)

/-- **Time reversal with rounding.** If the drift rounds symmetrically
(`D (-y) = -D y`, as `Fixed::mul` does), then stepping from the end state with
the velocities negated arrives at the start state with its velocities negated.
The kicks need no such condition. -/
theorem stepR_time_reversal (A : Coords → Coords) (K D : Int → Int)
    (hD : ∀ y, D (-y) = -D y) (x v : Coords) :
    let t := stepR A K D (x, v)
    stepR A K D (t.1, fun i => -t.2 i) = (x, fun i => -v i) := by
  have e1 : ∀ a b c : Int, -(a + b + c) + c = -(a + b) := by intros; omega
  have e2 : ∀ a b : Int, a + D b + D (-b) = a := by intro a b; rw [hD]; omega
  have e3 : ∀ a b : Int, -(a + b) + b = -a := by intros; omega
  simp only [stepR, e1, e2, e3]

end KelvinProofs.Integrator
