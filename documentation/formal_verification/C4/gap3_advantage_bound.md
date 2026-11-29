# C4 Gap 3: Advantage Bound Derivation

> **Machine-checked status:** see [PROOF_INDEX.md](../PROOF_INDEX.md). The label
> below states what is actually established. The surrounding text is the written
> argument; it is not a proof unless the label says so.

> **Status:** Open. No checked advantage bound.

> **Date:** 2026-05-30
> **Conjecture:** C4 — Computational Indistinguishability of the Keystream

## 1. Theorem Statement

For the Kelvin keystream `K(C) = SHAKE256(Φ^S(C))` and any polynomial-time quantum adversary `A`:

$$Adv(A) = |Pr[A(K(C))=1] - Pr[A(U_L)=1]| \le negl(n) + 2^{-\frac{S \cdot k}{2}}$$

## 2. Derivation

| Term | Source | Bound | Status |
|------|--------|-------|--------|
| `negl(n)` | SHAKE256 indifferentiability (NIST FIPS 202) | Assumed standard | ✅ Assumption |
| `2^{−S·k/2}` | Probability of inverting Φ^S by Grover search | Was C1: k ≥ 40 bits/step | ❌ Withdrawn: see [C1 gap 1](../C1/gap1_kop_shannon_bound.md); C3 is open |

The earlier reading for N=5 Verlet and S=1,000,000, `negl(n) + 2^{−20,000,000}`, is
withdrawn (2026-11-29): no value of `k` is established. The statement in §1 is
therefore not a bound.

## 3. References

- C1 (information loss per step)
- `formal_verification.md` §L4' (reduction proof sketch)
- `kelvin-kdf/src/extractor.rs` (extraction pipeline: determinism + domain separation)
---

## See Also

- [C4 Proof Sketch](readme.md)
