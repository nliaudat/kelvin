# Code-Level Verification — L1 & L2

> **Purpose:** describe the L1 (functional equivalence) and L2 (composite
> correctness) verification strategy for the Kelvin cryptosystem.
>
> **Scope (2026-12-04).** Every file left in `proofs/kani/` is compiled: the
> former templates were integrated (27 harnesses) or deleted on 2026-12-02
> (reasons in `TODO.md`, "Cleanup"). The 84 harnesses are the 8 in
> `kelvin-core/src/fixed_math.rs`, the 56 included from `proofs/kani/`, 5 in
> `kelvin-core/src/integrator.rs`, 12 in `kelvin-kdf` and 3 in `kelvin`; all 84
> passed in one full run on 2026-12-04. See
> [`../../docker/run-kani.sh`](../../docker/run-kani.sh) for the list.

---

## L1: Functional equivalence — dynamically scaled error bounds

Each fixed-point operation is intended to be shown equivalent to its
mathematical specification, with rounding error bounded as a function of
operand magnitude.

### Addition and subtraction

Exact for bounded inputs (no rounding), so the check is a range check:

```rust
kani::assert(result == Fixed::from_raw(a_raw + b_raw),
    "add: exact match for bounded inputs");
```

Integrated harnesses: `verify_add_no_overflow`, `verify_sub_no_overflow`.

### Multiplication

Uses high/low splitting. The integrated harness `verify_mul_range` checks the
result stays inside its documented range. Commutativity and identity are
*intended* checks (see `proofs/kani/fixed_equivalence.rs`), but that file is not
compiled.

### Division — dynamically scaled error bound

`q = num / den` rounds to within 1 ULP of `q`. Multiplying back by `den` scales
that error by `den`:

- `q * den = num - remainder`, with `remainder < den`
- the error in raw units can be as large as `|den_raw| >> 64` ULPs
- since `den_raw ≤ 8,000,000 · 2^64`, that is up to `8,000,000` ULPs

```rust
let max_error = (den.abs().to_raw() >> 64) + 2;
kani::assert(error.to_raw() <= max_error,
    "div: inverse property (result*den ≈ num, error within theoretical bound)");
```

Integrated harnesses: `verify_c1_division_remainder` (remainder range),
`verify_c1_preimage_bound` (distinct quotients near the softening limit),
`verify_c1_large_divisors_collide` (shared quotients).

**This is not an entropy statement.** Bounding a remainder does not bound
information loss; C1 remains open. See
[`C1/readme.md`](C1/readme.md).

### Square root — dynamically scaled error bound

With `r = sqrt(val)` and `|e| ≤ 1` ULP, `r² = val + 2·sqrt(val)·e + e²`. Since
`val ≤ 40,000 · 2^64`, `sqrt(val) ≤ 200 · 2^64`, so the error is at most ~400
ULPs:

```rust
let max_error = ((2 * result.to_raw()) >> 64) + 3;
kani::assert(error.to_raw() <= max_error,
    "sqrt: inverse property (sqrt(a)² ≈ a, error within theoretical bound)");
```

No integrated harness currently checks `sqrt`; the snippet above is from the
uncompiled template `proofs/kani/fixed_equivalence.rs`.

---

## L2: Composite correctness — force-based Newtonian invariants

Acceleration is verified against Newton's laws using **force-based** assertions,
because the third law relates forces (`F_01 = -F_10`), not accelerations. Since
`F = m·a`, accelerations satisfy `m0·a_01 = -m1·a_10`, and are equal in magnitude
only when `m0 = m1`.

### Properties (intended)

1. **Action–reaction (force-based):** `F_01 = -F_10`, i.e. `m1·a_01 = -m2·a_10`
2. **Direction:** acceleration of body `i` points from `i` toward `j`
3. **Single-body zero:** a lone body experiences zero acceleration
4. **Three-body symmetry:** the net force over all three bodies is zero
5. **Mass proportionality:** acceleration magnitude scales with target mass

### Where these are (and are not) checked

- **Lean:** `Gravity.pair_momentum_cancel` proves the two contributions to a
  pair's momentum cancel exactly for arbitrary masses;
  `Gravity.accel_zero_mass` proves a massless body exerts no acceleration.
- **Kani:** `proofs/kani/acceleration_proofs.rs` contains five harness sketches
  (`verify_acceleration_action_reaction`, `verify_acceleration_direction`,
  `verify_single_body_zero_acceleration`, `verify_three_body_symmetry`,
  `verify_acceleration_proportional_to_mass`). They are **templates**: not in a
  Cargo target, never compiled, never run.

To make them real, move them into `kelvin-core` under `#[cfg(kani)]`, add them
to `docker/run-kani.sh`, and run them.

---

## Proof strategy (Apple-inspired, aspirational)

Apple's corecrypto team proved assembly ≅ C ≅ FIPS specification by writing
reusable lemma libraries, proving each layer, and composing the results. Kelvin
aims for the same shape:

1. Prove each `Fixed` arithmetic op against its mathematical definition.
2. Prove `Vec3` operations compose correctly from `Fixed` ops.
3. Prove `compute_accelerations` satisfies Newton's laws via force assertions.
4. Prove the Verlet integrator preserves algebraic invariants.
5. Prove the end-to-end pipeline produces the correct keystream.
6. Derive per-step information loss from fixed-point rounding.

Steps 1–2 are partly done (Lean + three Kani harnesses). Steps 3–6 are not.

**Last updated:** 2026-11-23

## Work log (from TODO.md)

Moved verbatim from [TODO.md](../../TODO.md) on 2026-12-04 (Q22); TODO.md keeps the
open items and a one-paragraph status.

### TODO "Kani" section — cross-target runs and `target-cpu=native` (Q1, Q12)

Cross-target (2026-12-02, `docker/build-multiarch.sh`): `kelvin-core` builds
for x86_64, aarch64, riscv64, wasm32 and s390x. The pinned-hash `determinism`
tests pass on x86_64 and, under QEMU, on aarch64, riscv64 and s390x. The
golden hash matches on big-endian s390x. Before this run the script had never
executed a foreign-target test: it looked for test binaries in the wrong
place, did not give QEMU a sysroot, and counted `test result: FAILED` as a
pass (fixed). Since 2026-12-02 the script also runs the Flare and Quantum
known-answer tests on i686 and aarch64 (`--kat`; items 10 and 11).

Finding (2026-12-02): `.cargo/config.toml` sets `-C target-cpu=native` for
every target. For a foreign target rustc 1.100.1 crashes (SIGSEGV in LLVM)
when building the `kelvin` crate's tests for aarch64. For the host it makes
binaries specific to the build machine. The cross script overrides it with
`RUSTFLAGS` for the known-answer tests.
Decision (2026-12-03, Q12): `target-cpu=native` is removed from the default
config. The default build is portable and does not depend on the build machine's
instruction set (this also keeps the compiler from fusing f64 multiply-adds
differently per machine). Native code is an opt-in for local benchmarks:
`RUSTFLAGS="-C opt-level=3 -C codegen-units=1 -C target-cpu=native" cargo bench`
(`RUSTFLAGS` replaces the config's rustflags). Release binaries from
the default config run on any CPU of the target architecture.
