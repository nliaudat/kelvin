# C3: Sequential Quantum Hardness

> **Status:** Open. Stated precisely below (2026-12-04); the quantum query
> lower bound is a conditional, literature-based statement and is **not**
> machine-checked. Its counting and exponent arithmetic are checked in Lean
> (`QuantumSearchSpace.lean`). The `Ω(2^960)` figure does not hold for
> generated keys: they come from a 256-bit seed, so the bound is `Θ(2^128)`.
> **Gap documents:** `gap1`–`gap3` in this directory
> **Last updated:** 2026-12-04

---

## Motivation

C1 and C2 aim to show that the fixed-point simulation $\Phi$ is irreversible and
chaotic (C1's bound in bits per step is [withdrawn](../C1/readme.md)). The quantum question is: given the keystream
$K = \text{SHAKE256}(\Phi^S(C))$, can an adversary recover $C$ or anything
useful about it?

## Precise statement (Q17, 2026-12-04)

**Setting.**

- `Gen`: `generate_config` in `kelvin-cli/src/keygen.rs`. It is a
  deterministic function of the state of `rand::thread_rng()`. In a fresh
  process that state is a 256-bit ChaCha12 key drawn from the OS, so
  `C = Gen(s)` for a seed `s` uniform in `{0,1}^256`. (That `keygen` is the
  first use of `thread_rng` in its process was checked by reading the code, not
  proved.)
- `KS(C)`: the first `L` keystream bytes Kelvin derives from `C` (simulation
  `Φ^S`, extraction, key schedule). Its code is public.
- `H`: the extraction hash (SHAKE256), modelled as a **random oracle**. This is
  an assumption.
- `t = max_K |{s : KS(Gen(s)) = K}|`: the most seeds that share one keystream.
- Adversary `A`: a quantum algorithm that gets `K = KS(Gen(s))` and makes `q`
  superposition queries to `H`. It may evaluate `Gen` and `Φ^S` itself.

**Lemma C3 (conditional).** In the quantum random-oracle model, for every such
`A`,

$$\Pr[A(K) \text{ outputs } s' \text{ with } KS(Gen(s')) = K] \le c\,(q+1)^2\,\frac{t}{2^{256}}$$

for an absolute constant `c` (the bound for search and preimage-finding with
`q` queries, BBBV 1997 / Zalka 1999). Conversely, Grover's algorithm over the
seeds succeeds with constant probability after `O(√(2^256/t))` queries. So
recovering a generated key takes `Θ(2^128)` queries when `t` is small, **not**
`Ω(2^960)`: the representable space `Θ` (`2^1920`) is not the space keys are
drawn from.

**What kind of statement this is.** It is a quantum query-complexity bound
relative to an oracle. It is not a fact about Kelvin's integer arithmetic (so
it cannot be proved in the Lean library, which has no quantum query model) and
it is not statistical (so no test can confirm it). The Q17 rule was "prove in
Lean if integer arithmetic, test if statistical"; C3 is neither, so it stays
open, with its parts sorted as follows.

| Part | Status |
|------|--------|
| Generated keys number at most `2^256` (a function of a 256-bit seed has at most `2^256` outputs) | **Lean** `generated_image_le`, `keygen_image_le` |
| `2^256 < 2^1920`: the C3 search space was the wrong set | **Lean** `seed_space_lt_representable` |
| From `success ≥ 2^-a`, `c ≤ 2^γ`, `t ≤ 2^τ`: `2^256 ≤ 2^(a+γ+τ)(q+1)²` | **Lean** `query_exponent` |
| Over `≤ 2^256` seeds the bound never asks for more than `2^128` queries; with `a=γ=τ=0` it gives `q+1 ≥ 2^128` | **Lean** `generated_bound_le_2_128`, `keygen_query_bound` |
| The `c(q+1)²t/N` bound itself (BBBV / Zalka) | Literature, **not** checked here |
| `H` behaves as a random oracle | **Assumption** |
| `t` small (seed → configuration → extraction input injective) | **Not checked**. Planet angles go through `f64` (53-bit mantissa), so distinct seeds can give the same configuration; this lowers the effective space below `2^256`. |
| Success probability for a fixed budget ⇒ keystream-distinguishing advantage | **Not argued** (this is C4) |

## Attack model

**Rejected model:** "invert $\Phi^S$ given a target state $y$". The attacker
never sees the orbital state, so this is not the right game.

**Adopted model:** the attacker sees only
$K = \text{SHAKE256}(\Phi^S(C))$, and finding $C$ means searching $\Theta$.

## The original argument (informal, superseded by the statement above)

$$Q(\Phi^S) \ge \Omega\!\left(\sqrt{|\Theta|}\right) = \Omega(2^{960})
  \quad\text{quantum oracle queries}$$

The chain is:

1. **C5:** $|\Theta| \ge 2^{1920}$ — itself **open** (see C5).
2. $F(C') = [\text{SHAKE256}(\Phi^S(C')) = K]$ marks the preimages of $K$ in
   $\Theta$.
3. Grover optimality (Zalka 1999): $\Omega(\sqrt N)$ queries for unstructured
   search over $N$ items with a unique marked element.
4. $\Omega(\sqrt{2^{1920}}) = \Omega(2^{960})$.

## Qualifications that must not be dropped

- **Grover's bound is for an unstructured oracle with a *unique* marked
  element.** A keystream distinguisher is not literally that game: the code is
  known, and several configurations may map to the same keystream. With $t$
  matching inputs the bound becomes $\Omega(\sqrt{N/t})$, and the reduction from
  "distinguishes the keystream" to "finds a preimage" has to be argued
  separately.
- **$|\Theta| \ge 2^{1920}$ is not established** (C5 is open).
- **SHAKE256 is treated as a random oracle.** That is an assumption, not a
  theorem.
- **A lower bound on queries for constant success is not a bound on an
  adversary's advantage** for a fixed query budget. The two statements have to be
  connected explicitly.

None of the four items above is currently discharged by a checked artifact.

## Gap status

| # | Gap | File | Status |
|---|-----|------|--------|
| 1 | Extend Ambainis' adversary method | [`gap1_ambainis_adversary.md`](gap1_ambainis_adversary.md) | **Open** |
| 2 | $\Omega(2^{Sk/2})$ lower bound | [`gap2_quantum_query_lower_bound.md`](gap2_quantum_query_lower_bound.md) | **Open** |
| 3 | Relate $k$ to C1's $\varepsilon$-bound | [`gap3_c1_c3_link.md`](gap3_c1_c3_link.md) | **Open** |

## Kani harnesses (integrated)

| Harness | What it checks |
|---------|----------------|
| `verify_c3_step_damping` | for 6 concrete large denominators, a 1-ULP divisor change moves the quotient by at most 1 ULP |
| `verify_c3_two_step_dispersion` | a 1-ULP stage-1 quotient difference does not grow through a second division |
| `verify_c3_quantum_reduction` | halving an exponent gives a value at most the original |
| `verify_c3_exponent_arithmetic` | $\sqrt{2^{1920}}$ has exponent 960, above 128 |
| `verify_c3_exponent_law` | $2^a \cdot 2^b = 2^{a+b}$ for $a,b \le 16$ |
| `verify_c3_contraction_arithmetic` | non-expanding steps cannot widen a window |

The two damping/dispersion harnesses check `Fixed::div` on **concrete**
denominators. They replace the earlier `verlet_step` harnesses, which were
intractable for CBMC (a fully symbolic position produced a 3.5M-variable
instance with no termination). They are arithmetic statements about rounding
being many-to-one, not universal claims about the simulator, and none of the six
is a quantum lower bound. Run them with:

```bash
docker compose -f docker/docker-compose.yml run --rm kani --proof verify_c3_step_damping
```

## References

- [`../../../proofs/lean/src/KelvinProofs/`](../../../proofs/lean/src/KelvinProofs/)
- `kelvin-core/src/fixed_math.rs` (`#[cfg(kani)]` module)
- [`../PROOF_INDEX.md`](../PROOF_INDEX.md)
- Zalka, C. (1999). "Grover's quantum searching algorithm is optimal."
  *Phys. Rev. A* 60, 2746.

## See also

- [PROOF_INDEX.md](../PROOF_INDEX.md)
- [C3 gap documents](.)
- [Lean proofs](../../../proofs/lean/README.md)

## Work log (from TODO.md)

Moved verbatim from [TODO.md](../../../TODO.md) on 2026-12-04 (Q22); TODO.md keeps the
open items and a one-paragraph status.

### TODO item 5 — C3, quantum reduction

- Done (2026-12-04, Q17): stated precisely in
  `documentation/verification/C3/readme.md` ("Precise statement").
  Seed `s` uniform in `{0,1}^256` (the ChaCha12 key of a fresh
  `thread_rng`, read from `kelvin-cli/src/keygen.rs`), `C = Gen(s)`,
  `K = KS(C)`, SHAKE256 a random oracle `H`, `t` = most seeds sharing one
  keystream. Lemma (conditional): every quantum `A` with `q` queries to `H`
  recovers a matching seed with probability at most `c(q+1)²t/2^256`;
  Grover over the seeds reaches constant probability with `O(√(2^256/t))`
  queries. So generated keys give `Θ(2^128)`, not `Ω(2^960)`: `|Θ| ≥ 2^1920`
  counts representable configurations, not the ones `keygen` can output.
- Which kind of check (Q17 rule): C3 is a quantum query-complexity bound
  relative to an oracle. It is neither a statement about the integer
  arithmetic (Lean) nor a statistical one (Rust test), so the bound itself is
  **not** proved or tested. What is checked:
  - Lean `proofs/lean/src/KelvinProofs/QuantumSearchSpace.lean` (8 theorems,
    `check.sh` passes with 175): a generator driven by a `b`-bit seed outputs
    at most `2^b` distinct keys (`generated_image_le`, `keygen_image_le`);
    `2^256 < 2^1920` (`seed_space_lt_representable`); exponent form
    `2^256 ≤ 2^(a+γ+τ)(q+1)²` from success `≥ 2^-a`, `c ≤ 2^γ`, `t ≤ 2^τ`
    (`query_exponent`); over `≤ 2^256` seeds the bound never asks for more
    than `2^128` queries and with `a=γ=τ=0` gives `q+1 ≥ 2^128`
    (`generated_bound_le_2_128`, `keygen_query_bound`).
  - Not checked: the `c(q+1)²t/N` bound (literature: BBBV 1997, Zalka 1999);
    SHAKE256 as a random oracle (assumption); `t` small (planet angles pass
    through `f64`, 53-bit mantissa, so distinct seeds can collide, which only
    lowers the effective space); that `keygen` is the first `thread_rng` use
    in its process (read, not proved); the step from search success to a
    keystream-distinguishing advantage (C4).
  - Reading taken: Q17 asked to "restate C3 as a precise lemma". The claim
    as written (`Ω(2^960)` over `Θ`) is false for generated keys, so the
    lemma is restated over the seed space the code actually samples, which
    is the strongest true form. `gap2_quantum_query_lower_bound.md` carried
    "unconditional" and "C5 proven"; a correction note now heads it.
  - Side finding, not fixed: `documentation/concept/keyspace_analysis.md` counts 128
    bits for each `f64` angle pair; an `f64` in `[0, 2π)` or `acos` of one
    carries at most 53 bits.
