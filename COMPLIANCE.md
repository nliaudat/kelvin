# Kelvin — Compliance Register

> Last verified against code and docs: **2026-12-04** (`dev` at `3b19933`).
> Re-checked in this pass: file and path references, the CLI nonce behaviour,
> the fuzz property tests, the dependency audit (§6, new finding) and the
> proof mapping. **Not re-run** since 2026-11-23: Miri and `cargo deny`.
>
> This document replaces `bad.md` (removed 2026-10-10). Every limb of the old
> production-cipher critique is tracked below as **FIXED**, **BOUNDED**, or
> **ACCEPTED LIMITATION** with evidence. Nothing here raises the effective
> security above the stated bound: **128-bit post-quantum via SHAKE256**.

## 1. Security ceiling — BOUNDED

The keystream is SHAKE256 output; no simulation depth raises effective
security past 128-bit PQ (Grover). This is now the *stated* claim everywhere
(`README` modes table, `THREAT_MODEL.md` §3.3,
`documentation/verification/architecture.md` §2,
`documentation/security/stream_cipher_security.md` §8). The old "astronomical keyspace / 2⁹⁶⁰"
framing is removed from all normative statements; remaining 2^1920 figures
are explicitly scoped to the representable (not generated) space.

## 2. KDF cost — ACCEPTED LIMITATION

Setup costs seconds (1M steps) to minutes and is compute-bound with no
memory hardness — weaker per-dollar than Argon2id against ASIC/GPU brute
force. Mitigations in place: `keygen --fast` for non-production use,
Lyapunov-gated minimum steps (no wasted oversimulation), measured costs
published (`README` Modes section, `documentation/verification/evidence/bench_comparative.md`). Positional statement: the cost is a
sequential work factor, not a memory-hard KDF; do not present it as one.

## 3. Nonce handling — FIXED

Session nonces are bound into every seed extraction
(`extract_*_with_nonce`, `Kelvin::new_with_nonce`,
`KelvinStreaming::new_with_nonce`, CLI `--nonce`):
- CLI encrypt generates a fresh 16-byte nonce by default and prints it.
- CLI decrypt requires `--nonce` (no silent default); `--nonce=`
  explicitly selects pre-nonce legacy output.
- Rule: one (config, nonce) pair per instance. Same-nonce reuse still
  reuses keystream (two-time pad) — documented in `documentation/concept/usage.md`.

## 4. Known-plaintext / malleability — FIXED (default-auth)

XOR stream ciphers are malleable and known plaintext reveals keystream —
inherent, shared with all stream ciphers. Guardrail: KMAC128 authentication
is **on by default** for chaos/photon/quantum (`--no-auth` opts out);
V1 Secure is AEAD. Decrypt verifies in constant time and rejects tampering
instead of returning malleated plaintext.

Each tag binds the chunk index and a final-chunk flag, and the CLI marks the end
of `secure` files with a short final chunk, so reordered or truncated
ciphertexts are rejected. Library users of `Kelvin` (V1) and of the streaming
API must detect truncation in their own framing.

## 5. Production hallmarks — status per item

| Hallmark | Status |
|----------|--------|
| Formal security reduction | ACCEPTED LIMITATION - none; C1-C5 are plausibility arguments (0 proved, 2 partial, 3 empirical, 15 open, 3 withdrawn), not reductions |
| Independent cryptanalysis | ACCEPTED LIMITATION — none to date; the adversarial critiques (`documentation/history/adversarial_critique/`, v1–v5) are self-review, not independent audit |
| Standardized primitives | MET where used — SHAKE256, ChaCha20Poly1305, HKDF-SHA512, BLAKE3, ML-KEM-768, ML-DSA-65 |
| Side-channel hardening | PARTIAL — dudect \|t\| < 5 on 12 primitive-level benches (arithmetic, extract, simulate, schedule; gated in `scripts/test_all.bat`). Encrypt/decrypt measured once on 2026-12-04, fixed vs random key, 10^5 measurements per run, 2 runs: no difference detected for ChaCha20-Poly1305, Quantum and Photon decrypt; **Photon encrypt inconclusive** (\|t\| 5.74, then 2.90). Not claimed constant-time; other modes, failing tag checks and the machine code are not covered ([record](documentation/verification/evidence/constant_time_2026-12-04.md)) |
| Fuzzing and mutation testing | DONE, no guarantee — four fuzz targets ran 2 h each, the last `differential_accel` run 431 M executions without a crash (the four earlier crashes were defects in the f64 reference model, fixed, with regression tests). `cargo-mutants`: security-relevant survivors killed; 118 survivors remain, mostly diagnostics (TODO item 13) |
| Nonce management | FIXED — §3 above |
| Authentication | FIXED — default-on (§4 above) |
| Key setup cost | DOCUMENTED — measured table in `README`; `SECURITY.md` states experimental status |

## Residual risks (must-read before any deployment)

1. Same-(config, nonce) reuse → identical keystream (two-time pad).
2. No memory hardness — budget-constrained defenders lose to ASIC/GPU attackers.
3. No reduction, no independent audit — research-grade, not FIPS-grade.
4. Finite-precision periodicity has no runtime check: `detect_orbital_period`
   and `find_cycle` exist in `kelvin-core` but key derivation does not call
   them. Observation only: no period within 10^7 steps on four 3-body
   configurations (`documentation/verification/evidence/period_observed_2026-12-02.md`);
   see critiques v1 §6 and v5 §7 in `documentation/history/adversarial_critique/`.
5. `verlet_step` timing variation (|t| ≈ 75 in one dudect configuration) is
   under investigation, not exonerated. The 2026-12-04 run covers encrypt and
   decrypt, not the integrator.
6. Close-encounter overflow, fixed 2026-12-04 (TODO item 9): an ejected body
   about 2^21 AU away made `dist_cubed` wrap, which gave the largest possible
   force and overflowed the acceleration sum (a panic in debug builds, wrapped
   values in release). Far pairs now contribute no force. Output is identical
   to the former code wherever it did not overflow (45,000 configurations
   tested); a configuration that overflowed before now yields a different,
   deterministic keystream.
7. `curve25519-dalek` 4.1.3 carries RUSTSEC-2026-0620, open (§6).

## 6. Dependency advisories

### Re-run 2026-12-04 — one vulnerability, open

`cargo audit` 0.23.0, advisory database of 2026-12-04, 277 crates in
`Cargo.lock`: **1 vulnerability** and 5 allowed warnings. The earlier "0
vulnerabilities" below was true on 2026-11-23; the advisory is newer.

| Crate | Advisory | Reached through | Status |
|-------|----------|-----------------|--------|
| `curve25519-dalek` 4.1.3 | RUSTSEC-2026-0620 (issued 2026-11-29): scalar multiplication on an attacker-chosen point can give a wrong result in the **AVX-512 backend** | `kelvin-kdf` (direct, and via `ed25519-dalek` 2.2 and `x25519-dalek`), so it is in the library | **Open, not fixed.** Patched in 5.1.0, which `ed25519-dalek` 2 / `x25519-dalek` 2 do not use |
| `atty` 0.2.14 | RUSTSEC-2021-0145 (unsound, unaligned read) and RUSTSEC-2024-0375 | `dudect-bencher` → `clap 2` (`tests/constant_time_bench`) | benchmark only; 0145 is **not yet** in the `deny.toml` ignore list |
| `ansi_term`, `paste` | RUSTSEC-2021-0139, RUSTSEC-2024-0436 (unmaintained) | as in the table below | unchanged |
| `pin-project-lite` 0.2.18 | yanked | `criterion` → `plotters` → `web-sys` → `futures-util` (`tests/comparative_bench`) | benchmark only |

Reading of RUSTSEC-2026-0620: in 4.0.0 to 4.1.3 the AVX-512 backend is used only
on a **nightly** toolchain on a CPU with AVX-512 IFMA and VL. The project builds
with the stable toolchain and sets no backend cfg (`.cargo/config.toml` no
longer sets `target-cpu=native` since 2026-12-04), so the vulnerable path is not
believed to be reachable in a normal build. That is a reading of the advisory,
not a test. Where it would matter: `ed25519-dalek` signature verification could
reject a valid signature under an attacker-chosen public key; `x25519-dalek`
uses x-only multiplication and is unaffected. Decision needed: upgrade when
`ed25519-dalek` ships on dalek 5.x, or force the serial backend and add the
advisory to `deny.toml` with this justification. Until then `cargo deny check
advisories` is expected to fail, and has **not been re-run**.

### Run 2026-11-23

Run with `cargo-audit 0.23.0` and `cargo-deny 0.22.0` from the
`kelvin-rust-tools` image:

```bash
docker compose -f docker/docker-compose.formal.yml run --rm --entrypoint cargo rust-tools audit
docker compose -f docker/docker-compose.formal.yml run --rm --entrypoint cargo rust-tools deny check
```

### Vulnerabilities — resolved (was 3)

| Crate | Was | Action | Now |
|-------|-----|--------|-----|
| `pyo3` | 0.24.2 (RUSTSEC-2026-0176, -0177) | bumped to `0.29`; the binding compiled unchanged | 0.29.3 |
| `ml-dsa` | 0.0.4 (RUSTSEC-2025-0144) | removed an unused direct dependency of `kelvin-cli`; `kelvin-kdf` already used `ml-dsa 0.1.2` | 0.1.2 only |

`cargo audit` now reports **0 vulnerabilities** (272 dependencies scanned).

### Warnings — 3 reachable, no fixed upgrade

| Crate | Advisory | Reached through | Status |
|-------|----------|-----------------|--------|
| `ansi_term` | RUSTSEC-2021-0139 | `dudect-bencher` → `clap 2` (`tests/constant_time_bench`) | unmaintained |
| `atty` | RUSTSEC-2024-0375 | same | unmaintained |
| `paste` | RUSTSEC-2024-0436 | `nistrs` → `nalgebra` (`tests/nist_tests`) | unmaintained |

`paste` was removed from first-party code: `kelvin-ffi` now uses the maintained
successor `pastey 0.2`. The remaining `paste` edge is test-only.

All three are benchmark/test dependencies; none is linked by `kelvin-core` or
`kelvin` at runtime. There is no fixed upgrade, so they are listed in
`deny.toml` under `[advisories] ignore` with this justification.

### Licences

`cargo deny check licenses` failed because 11 internal crates under `tests/` had
no `license` field. They now declare `MIT OR Apache-2.0`, matching the project.
`deny.toml` was updated to the cargo-deny >= 0.16 schema (`unmaintained = "all"`;
the obsolete `vulnerability`, `notice` and licenses `deny` keys were removed).

Result: **`advisories ok`, `bans ok`, `licenses ok`, `sources ok`**.

### Property tests (`fuzz/`)

`cargo test --manifest-path fuzz/Cargo.toml` now passes all four proptest
targets: `api_encrypt`, `deserialize_config`, `differential_accel` and
`simulate_state`.

Two defects in the suite itself were fixed on 2026-11-23:

- `api_encrypt` called `KelvinQuantumAuthenticated::with_config`, which no longer
  exists; it now uses `new(seed, max_reseeds)` guarded by `max_reseeds > 0`.
- The authenticated round-trip assertions compared the whole buffer, including
  the 33-byte version + tag area that `encrypt` deliberately overwrites. They now
  compare the plaintext prefix, which is what `decrypt` restores.

The suite had evidently not been run since those APIs changed.

Re-run 2026-12-04: `cargo test --manifest-path fuzz/Cargo.toml` passes on `dev`.

### Miri

`cargo miri test -p kelvin-core --lib` reports **61 passed, 0 failed** (254 s)
with no undefined behaviour. That run predates the 2026-12-04 change to `compute_accelerations`;
Miri has **not been re-run** since.

## Proof-to-Requirement Mapping

None of the entries below is a security proof. "Runnable" artifacts are built by
`lake build` or executed by `docker/run-kani.sh`. Current counts:
[`documentation/verification/STATUS.md`](documentation/verification/STATUS.md).

| Requirement | Runnable artifact | Status |
|-------------|-------------------|--------|
| Security ceiling - BOUNDED | Lean `FixedPoint`, `RoundingLoss`; Kani `verify_c1_preimage_bound`, `verify_c1_large_divisors_collide` | single-operation collision facts only; no security ceiling is established |
| KDF cost - ACCEPTED LIMITATION | none | no artifact; setup cost measured in `README` |
| Nonce handling - FIXED | `tests/kelvin_tests/determinism.rs` | tested, not proved |
| Known-plaintext - FIXED (default-auth) | `kelvin` crate tests | tested, not proved |
| Side-channel hardening - PARTIAL | dudect benches (12 primitive cases; encrypt/decrypt run of 2026-12-04) | measurement only; Photon encrypt inconclusive |
| Verlet schedule | Lean `Integrator` (`step_fst`, `step_snd`, `step_reversible`) | proved |
| Verlet step is exactly invertible | Lean `Integrator` (`unstepR_stepR`, `stepR_injective`); Rust test `kelvin-core/tests/verlet_reversal.rs` | proved on a model, tested bit for bit on the Rust step; the integrator is **not** one-way |
| Acceleration sum fits in `i128` | Lean `QuotientRange` (`accel_component_fits`, `sum_natAbs_lt`); Kani `verify_select_divisor`; test `kelvin-core/tests/accel_overflow.rs` | proved on a model of the code (link by reading), narrow Kani cases, tested against the former code |
| Pairwise momentum | Lean `Gravity` (`pair_momentum_cancel`) | proved |
| Domain framing | Lean `Entropy` (`domain_separation`) + Kani `verify_domain_separation` | proved (framing only) |

`proofs/kani/` holds no uncompiled templates: 27 of the former templates were
integrated into `kelvin-core/src/kani_harnesses.rs` and the rest were deleted on
2026-12-02 (TODO.md "Cleanup").
