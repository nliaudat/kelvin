# C3 Gap 2: Quantum Query Lower Bound

> **Machine-checked status:** see [PROOF_INDEX.md](../PROOF_INDEX.md). The label
> below states what is actually established. The surrounding text is the written
> argument; it is not a proof unless the label says so.

> **Status:** Open. Conditional on C5 and on Grover optimality; not proved.

> **Corrected (2026-12-04, Q17):** the text below calls the bound
> "unconditional" and C5 "proven". Neither is true: C5 is open, the bound
> needs SHAKE256 as a random oracle and few preimages per keystream, and
> generated keys come from a 256-bit seed, so the search space is at most
> `2^256` (Lean `keygen_image_le`) and Grover over the seeds needs only
> `O(2^128)` queries. The precise, conditional statement is in
> [the C3 overview](readme.md#precise-statement-q17-2026-12-04).

> **Date:** 2026-05-31
> **Conjecture:** C3 — Sequential Simulation Hardness Against Quantum Adversaries
> **Proven prerequisites:** C3 Gap 1 (corrected attack model), C5 (|Θ| ≥ 2^{1920})

## 1. Theorem

Any quantum algorithm recovering the orbital configuration `C` from a target keystream `K = SHAKE256(Φ^S(C))` requires:

$$\boxed{Q \ge \Omega(2^{960}) \text{ quantum oracle queries}}$$

This is **unconditional** — no assumptions about "dissipative function" lower bounds are needed.

## 2. Why the Previous `Ω(2^{S·k/2})` Approach Was Wrong

| Previous Claim | Correction |
|---------------|------------|
| "Invert Φ^S given target state y" | Attacker never sees the orbital state — only the keystream |
| "Search the preimage space of Φ^S" | Attacker must search the configuration space Θ |
| "Needs dissipative function extension" | Standard Grover search over Θ suffices |

## 3. Unconditional Security Chain

```
C5: |Θ| ≥ 2^{1920}  [configuration space cardinality, proven]
  → Ω(√|Θ|) = Ω(2^{960}) quantum queries  [Zalka 1999, proven]
  → Unstructured search — no algebraic structure to exploit
  → No "dissipative function" extension needed
```

## 4. References

- C5 Gap 1 (cardinality bound `|Θ_5| ≥ 2^{1920}`)
- C3 Gap 1 (corrected attack model)
- Zalka (1999). "Grover's quantum searching algorithm is optimal." *Phys. Rev. A*
---

## See Also

- [C3 Proof Sketch](readme.md)
