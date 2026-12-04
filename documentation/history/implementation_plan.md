# Implementation Plan — Resolving Remaining v4 Critique Gaps

> **Status (2026-10-10):** historical proposal — partially executed.
> Done: Poincaré 1899 standardization, C5 CSPRNG-cap note, formal-verification
> caveats. Open: C3/C4 operational restatement to 2⁻¹²⁸ (tracked in
> C4/readme scope note), OTP-terminology removal from `lib.rs`/`photon.rs`/
> `quantum.rs` (still pervasive — tracked, not started). Do not treat
> unchecked items below as complete.

This plan outlines the changes needed to fully address the mathematical, logical, and terminological gaps identified in [adversarial_critique_v4.md](adversarial_critique/adversarial_critique_v4.md).

## User Review Required

> [!IMPORTANT]
> The most significant change is updating the formal query complexity and distinguishing advantage bounds in the C-conjecture proof sketches:
> - Theoretical configuration space ($2^{1920}$) is updated to reflect the actual reachable keyspace ($2^{256}$), which is capped by the OS CSPRNG seed entropy.
> - Grover search query lower bound is corrected from $\Omega(2^{960})$ to $\Omega(2^{128})$.
> - Distinguishing advantage bound is corrected from $\text{Adv}(A) \le \text{negl}(n) + 2^{-960}$ to $\text{Adv}(A) \le \text{negl}(n) + 2^{-128}$.
>
> This alignment makes the formal verification documents consistent with the realistic 128-bit post-quantum security ceiling of the system.

## Proposed Changes

### Documentation (Formal Verification Proof Sketches)

#### [MODIFY] [C3/readme.md](../verification/C3/readme.md)
- Update the Grover search space size from $2^{1920}$ to $2^{256}$ (to represent the actual reachable keyspace).
- Correct the lower bound from $\Omega(2^{960})$ to $\Omega(2^{128})$ quantum oracle queries.
- Add a note acknowledging that the mathematical configuration space size ($\ge 2^{1920}$) is larger than the generated keyspace ($2^{256}$), and that security analysis must be based on the reachable keyspace.

#### [MODIFY] [C4/readme.md](../verification/C4/readme.md)
- Update distinguishing advantage bound to $\text{Adv}(A) \le \text{negl}(n) + 2^{-128}$.
- Correct the query bound in step 6 from $\Omega(2^{960})$ to $\Omega(2^{128})$.
- Address the gap in step 5 of the proof sketch: clarify that since the simulation function $\Phi^S$ is many-to-one (argued, not proved, in C1), multiple configuration preimages exist for a given state. Explain that while this technically makes finding *some* preimage easier, the security reduction is still bounded by the $2^{256}$ classical / $2^{128}$ quantum keyspace entropy limit.

#### [MODIFY] [C5/readme.md](../verification/C5/readme.md)
- Explicitly note in the motivation and derivation that while the unconstrained mathematical space $\Theta_5$ has size $\ge 2^{1920}$, the generated keyspace is capped by the OS CSPRNG seed entropy at $2^{256}$ distinct configurations.
- Detail the implications for downstream conjectures (C3 and C4).

#### [MODIFY] [formal_verification.md](../verification/architecture.md)
- Update the C-conjecture chain diagram and descriptions to reflect $\Omega(2^{128})$ quantum search and $2^{-128}$ distinguishing advantage.
- Add an explicit note in Section 3 and Section 4 clarifying that Kani proofs (L0–L4) verify implementation safety, functional equivalence, and physics invariants, but do *not* constitute cryptographic security proofs (which remain empirical conjectures C1–C5).
- Clarify the link between C2 and C3: explain that the C2 Kaplan-Yorke attractor bound (960 bits) is an independent measure of the system's chaotic complexity and does not dictate the Grover search space size.

#### [MODIFY] [security_assumptions.md](../security/security_assumptions.md)
- Standardize the Poincaré citation to the 1899 reference (*Les Méthodes Nouvelles de la Mécanique Céleste*, Vol. 3) to resolve year inconsistency.

#### [MODIFY] [stream_cipher_security.md](../security/stream_cipher_security.md)
- Update references to $2^{1920}$ and $\Omega(2^{960})$ in Section 2, Section 4, and Section 8 to be mathematically consistent with the 128-bit quantum security ceiling ($2^{256}$ keyspace and $\Omega(2^{128})$ Grover queries).

#### [MODIFY] [project_history.md](project_history.md)
- In line 29, change "true one-time pad streaming mode" to "per-step stream cipher mode".

---

### Rust Code (Clean up remaining "one-time pad" / "OTP" comments)

#### [MODIFY] [lib.rs](../../kelvin/src/lib.rs)
- Remove/replace "one-time pad" and "OTP" comments in crate description, streaming mode headers, and code comments with "stream cipher" to ensure absolute terminological consistency.

#### [MODIFY] [photon.rs](../../kelvin/src/photon.rs)
- Replace "one-time pad (OTP) stream cipher" and related comments with "stream cipher".

#### [MODIFY] [quantum.rs](../../kelvin/src/quantum.rs)
- Replace "one-time pad (OTP) stream cipher" and related comments with "stream cipher".

#### [MODIFY] pipeline_proofs.rs (file since deleted, see TODO.md "Cleanup")
- Standardize the Poincaré reference to 1899.

---

## Verification Plan

### Automated Tests
- Run `cargo test` to ensure that all unit and integration tests compile and pass.
- Run `cargo check --all` to verify the codebase builds without errors.

### Manual Verification
- Verify that no instances of "OTP" or "one-time pad" remain in the active source files (`lib.rs`, `photon.rs`, `quantum.rs`).
- Review the edited markdown files to ensure the math and explanations are mathematically sound, consistent, and honest.
