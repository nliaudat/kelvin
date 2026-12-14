# C4: Keystream Indistinguishability

> **Status:** Conditional, not proved in general. The reduction below is a
> sketch. CryptoVerif models (section "CryptoVerif models") give advantage
> bounds under stated assumptions; for keys made by `kelvin keygen` the bound
> no longer has an unknown entropy term, but it still rests on SHAKE256 as a
> random oracle and ChaCha12 as a PRG.
> **Gap documents:** `gap1`–`gap3` in this directory
> **Last updated:** 2026-12-04

---

## Motivation

C1–C3 aim to show that $\Phi$ is irreversible, chaotic and quantum-hard to
invert. The actual output of Kelvin is not the orbital state but the **keystream**
obtained by extracting that state through SHAKE256.

C4 is the claim that the keystream is computationally indistinguishable from
uniform. It rests on two assumptions:

1. **SHAKE256 assumption:** indifferentiable from a random oracle (FIPS 202).
2. **Chaos-inversion assumption:** no polynomial-time adversary recovers $C$ from
   the keystream (C1–C3, C5).

Both are assumptions. Neither is proved in this repository.

## The reduction (sketch)

$$|\Pr[\mathcal A(K(C))=1] - \Pr[\mathcal A(U_L)=1]|
  \le \text{negl}(n) + 2^{-960}$$

Sketch:

1. Suppose $\mathcal A$ distinguishes $K(C)$ from $U_L$ with advantage $\epsilon$.
2. Replace SHAKE256 by a random oracle $R$; the advantage changes by at most
   $\text{negl}(n)$.
3. In the ROM, $K(C) = R(\Phi^S(C))$.
4. If $\mathcal A$ distinguishes $R(\text{state})$ from uniform, it must have
   queried $R$ at $\text{state}$ (ROM bookkeeping).
5. That yields $C$ with $\Phi^S(C) = \text{state}$.
6. Searching $\Theta$ for $C$ needs $\Omega(2^{960})$ queries (C3).

Steps 2, 4, 5 and 6 each need work that is not done here. Step 6 inherits the
qualifications listed in [C3](../C3/readme.md), and the C5 cardinality bound it
depends on is itself open.

## Gap status

| # | Gap | File | Status |
|---|-----|------|--------|
| 1 | Game-based reduction | [`gap1_game_based_reduction.md`](gap1_game_based_reduction.md) | **Open** |
| 2 | Domain separation across 6 modes | [`gap2_domain_separation_all_modes.md`](gap2_domain_separation_all_modes.md) | **Partial** — framing injectivity proved; XOF separation conditional |
| 3 | Advantage bound | [`gap3_advantage_bound.md`](gap3_advantage_bound.md) | **Open** |

**Claimed bound:** $\text{Adv}(A) \le \text{negl}(n) + 2^{-960}$ — *not proved*.

> **Scope note.** The exponents that have circulated answer different questions
> and must not be quoted interchangeably:
>
> | Exponent | Reading |
> |----------|---------|
> | $2^{-960}$ | Grover search over the representable configuration space ($\lvert\Theta\rvert = 2^{1920}$) |
> | $2^{-128}$ | operational post-quantum security of SHAKE256 (Grover on a 256-bit preimage space) |
> | $2^{-20{,}000{,}000}$ | **withdrawn** (2026-11-29): used $k=40$ from [C1 gap 1](../C1/gap1_kop_shannon_bound.md), which is false |
>
> The operational claim in `COMPLIANCE.md` and
> [`../formal_verification.md`](../architecture.md) is "128-bit
> post-quantum via SHAKE256". If that is the intended headline, the bound should
> be restated as $\text{negl}(n) + 2^{-128}$ and the $2^{-960}$ derivation kept
> as a separate, conditional remark. This choice is still open (see `TODO.md`).

## What is proved

[`Entropy.lean`](../../../proofs/lean/src/KelvinProofs/Entropy.lean) proves:

- `domain_separation`: distinct domain tags produce distinct framed inputs;
- `xof_separates_domains`: **if** the XOF is injective, distinct tags produce
  distinct outputs.

The second is conditional on an injectivity assumption that SHAKE256 does not
literally satisfy (it is a fixed-length-to-variable-length function, not
injective). It is a structural lemma, not a security proof.

## CryptoVerif models

Files in [`formal/cryptoverif/`](../../../formal/cryptoverif/); exact
assumptions in each file header and in `TODO.md` item 7. CryptoVerif 2.13.

| Model | Secret configuration | Result |
|-------|----------------------|--------|
| `kelvin_extraction.ocv` (Q16) | uniform over a set of size `\|config\|` | key 1: `2·Pf + 8·qH/\|config\|`; keystream block: `8·qH/\|config\|` |
| `kelvin_extraction_keygen.ocv` (Q21) | made by `kelvin keygen`: ChaCha12 keyed by a 256-bit OS seed | key 1: `2·Pf + 6·qH/\|core\| + 2·Pprg`; keystream block: `6·qH/\|core\| + 2·Pprg` |

Assumptions common to both: SHAKE256 on the framed state is a random oracle
(qH queries); the framing is injective with a public header; the
simulation `Φ^t` is public, deterministic and invertible (it is not one-way);
HKDF and the BLAKE3 reseed are one PRF (`Pf`).

**Generated keys (Q21).** `generate_config` (`kelvin-cli/src/keygen.rs`)
draws everything from `rand::thread_rng()`, which is ChaCha12 keyed by one
32-byte seed from the OS RNG. The integer fields it draws (sun mass, sun
position and velocity, planet masses) are copied verbatim into the
configuration: in an ideal-RNG world they are uniform over
`|core| ≥ 2^457.6` values (8 bodies; `2^527.5` for 10). The float fields
(planet positions and velocities) are given to the adversary in the model.
The real configuration has at most 256 bits of min-entropy; that gap is the
term `Pprg`, the advantage against ChaCha12 as a PRG. Key search gives
`Pprg ≥ N·2^-256` for N tried keys; the bound is about `2·Pf + 2·N·2^-256`
(about 2^128 for Grover) only if no attack on ChaCha12 beats key search.
Keys refused by validation, the chaos check or monitoring condition the
distribution (factor `1/alpha`, alpha not measured). A control model that
also gives the ChaCha12 key to the adversary is not proved, as it should be.

**Scope.** This covers configurations made by `kelvin keygen` only. A
configuration written by hand, by another program or supplied by a user has
no entropy bound; for it only the Q16 statement in terms of `|config|`
holds. Two instances and two keystream steps are modelled; the unbounded
chain, the AEAD and side channels are not. C4 is therefore conditional and
not proved in general.

## Kani harnesses

`proofs/kani/keystream_proofs.rs` (deleted 2026-12-02, see TODO.md "Cleanup") (`verify_extraction_deterministic`,
`verify_domain_separation_functional`) is a **template**: not included by
`kani_harnesses.rs` and never compiled.

What does run, from `C4_verify_security_bound.rs` and
`C3_verify_quantum_reduction.rs`:

| Harness | What it checks |
|---------|----------------|
| `verify_domain_separation` | distinct tags give distinct framed inputs, for every payload |
| `verify_framing_deterministic` | framing is deterministic |
| `verify_shake256_grover_arithmetic` | Grover on 256 bits leaves 128 |
| `verify_bound_is_min_of_two` | the operational bound is the smaller exponent |

These are structural and arithmetic facts. They do not establish an advantage
bound.

## References

- [`../../../proofs/lean/src/KelvinProofs/Entropy.lean`](../../../proofs/lean/src/KelvinProofs/Entropy.lean)
- [`../../../proofs/lean/src/KelvinProofs/KeySchedule.lean`](../../../proofs/lean/src/KelvinProofs/KeySchedule.lean)
- `kelvin-kdf/src/extractor.rs`
- [`../PROOF_INDEX.md`](../PROOF_INDEX.md)

## See also

- [PROOF_INDEX.md](../PROOF_INDEX.md)
- [C4 gap documents](.)
- [Entropy of generated configurations (Q24)](keygen_entropy.md)
- [Final statement for generated keys (Q25)](final_statement.md)
- [Lean proofs](../../../proofs/lean/README.md)
