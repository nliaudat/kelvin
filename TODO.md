# TODO List

Status vocabulary:

- **Proved** — there is a machine-checked artifact (Lean theorem or integrated
  Kani harness) that establishes the stated claim.
- **Partial** — a strictly weaker, related fact is machine-checked; the security
  claim itself is not.
- **Empirical** — supported by measurement or literature, not formally proved.
- **Open** — no proof artifact.

> **Correction (2026-11-23).** An earlier revision of this file claimed all six
> items were "VERIFIED" by six new Kani harnesses. That was wrong: those files
> were never part of a Cargo target, the `--proof` flag was ignored by
> `docker/run-kani.sh` (so the reported runs actually executed the six
> pre-existing harnesses), and several of them asserted constants chosen inside
> the test. The files have been removed. See
> `documentation/verification/README.md` for the current, accurate status.

## Status

| # | Item | Status | Evidence |
|---|------|--------|----------|
| 1 | C2 — Lyapunov spectrum | **Open** (the `ln` estimate is proved never to exceed `ln`; the spectrum is not) | `LyapunovLn.lean` + `LnBound.lean` prove the modelled estimate `k·c + padeRaw ⌊r/10^k⌋ ≤ ln(r)` for every ratio, with `exp` as the limit of its Taylor partial sums (item 1); `ln_estimate` matches the model bit for bit (test). The Lyapunov spectrum itself is not proved. |
| 2 | C4 — Keystream bound | **Open** (conditional CryptoVerif result) | `Adv ≤ negl(n) + 2^-128` is not proved. CryptoVerif proves key secrecy for the key schedule (two epochs, PRF assumptions) and, with SHAKE256 as a random oracle, secrecy of the extracted seed, the first key and a keystream block up to `8·qH/\|config\|` (+`2·Pf`), assuming a uniform configuration and `Φ^t` a bijection (item 7). The configuration's min-entropy, which this bound depends on, is not established. |
| 3 | C5 — Side-channel hardening | **Open** | Encrypt/decrypt paths read for secret-dependent branches ([audit](documentation/security/side_channel_audit_2026-11-29.md)). dudect fixed-vs-random-key measurement, 2 runs × 10^5 measurements per path, pinned to logical CPUs 4–7, nothing else running ([results](documentation/verification/evidence/constant_time_2026-12-04.md)): ChaCha20-Poly1305, Quantum and Photon decrypt \|t\| ≤ 2.75 in both runs; Photon encrypt inconclusive (t = 5.74, then 2.90). Not proved constant-time (item 3). |
| 4 | C1 — Information-loss aggregation | **Partial** (state level settled: no loss) | `RoundingLoss.lean` says exactly which operands one `Div` or `Mul` can merge, and bounds how many divisors share a quotient, which caps the min-entropy one division can remove for any input distribution on a range. It disproves "at least 1 bit per division", which is withdrawn with the figures built on it. On the full state a Verlet step loses nothing: `Integrator.lean` proves the rounded step exactly invertible, and `verlet_reversal.rs` confirms it on the Rust step. Loss can only occur at the extraction, which is not accounted for. |
| 5 | C3 — Quantum reduction | **Open** (stated precisely; `Ω(2^960)` withdrawn for generated keys) | A quantum query bound in the random-oracle model over the `≤ 2^256` seeds `keygen` draws from: `Θ(2^128)` queries, not `Ω(2^960)`. `QuantumSearchSpace.lean` proves the counting and exponent arithmetic; the bound itself (BBBV/Zalka) and the random-oracle and few-preimage hypotheses are not checked (item 5). |
| 6 | C6 — Periodicity detection | **Partial** | `FloydCorrectness.lean` proves a transcription of `find_cycle` sound and complete for every step function; Kani checks the Rust code for every step map on 6 states. `detect_orbital_period` applies it to the Verlet simulation (no period found within 10^7 steps on four 3-body configurations, 2026-12-02; an observation, not proved). |

## Machine-checked artifacts (updated 2026-12-04)

### Lean (`proofs/lean`, `lake build`)

Self-contained, no Mathlib. 182 theorems (155 primary + 27 legacy adapters), no
`sorry`/`axiom`/`native_decide`.

| Module | Proved |
|--------|--------|
| `FixedPoint.lean` | `i128` overflow-freedom for bounded add/sub; `a / b * b + a % b = a`; remainder range |
| `Integrator.lean` | drift uses post-kick velocity; half-step kicks; exact reversibility; `simulate 0 = id`; with rounding and any acceleration function, the step has an exact inverse, so any number of steps is injective, and velocity reversal runs it backwards when the drift rounds symmetrically |
| `Gravity.lean` | pairwise momentum cancellation; zero-mass body exerts no force |
| `KeySchedule.lean` | distinct indices ⇒ distinct info strings; conditional key uniqueness |
| `Entropy.lean` | distinct tags ⇒ distinct framed inputs; conditional XOF separation |
| `PeriodDetection.lean` | tortoise advances `k`, hare advances `2k` after `k` iterations |
| `FloydCorrectness.lean` | `find_cycle` (transcribed): sound, complete, terminating; finds every cycle on `n` states within `n` steps |
| `RoundingLoss.lean` | `Div` and `Mul` (modelled): which operands collide; default-`G` division injective for `dist_cubed ≤ 6`; how many divisors up to `U` share a quotient (`divisor_fibre_span`) |
| `LyapunovLn.lean` | the `ln` estimate of `LyapunovEstimator::estimate`: the Padé term is computed rounding down and never decreases with its argument; `k` divisions by 10 leave exactly `⌊ratio / 10^k⌋` (C2) |
| `LnBound.lean` | the whole `ln` estimate never exceeds `ln`: Padé `2(X-1)/(X+1) ≤ ln X`, the rounded Padé term, `c ≤ ln 10`, `ln` super-additive, so `k·c + padeRaw ⌊r/10^k⌋ ≤ ln r` (`estimate_lnGe`); `y ≤ ln x` stated as "every Taylor partial sum of `exp y` is `≤ x`" (C2, item 1) |
| `QuantumSearchSpace.lean` | C3 counting and arithmetic: a generator driven by a 256-bit seed outputs at most `2^256` keys (`keygen_image_le`); exponent form of the query bound (`query_exponent`); over `2^256` seeds it gives `q+1 ≥ 2^128` and no more (item 5). Not the quantum bound |
| `QuotientRange.lean` | when `G / dist_cubed` fits in `i128`; the default softening does not guarantee it; the `dist_cubed` floor keeps `G / D` and its product with either mass in range when `G * mass` fits (`floor_mul_fits`, open work 9); with the Q11 divisor each pair stays below `2^(127-k)` and every partial sum of the acceleration fits in `i128` (`accel_component_fits`, 7 theorems, item 9) |

### Kani (`docker/run-kani.sh`)

84 harnesses (69 in `kelvin-core`, 12 in `kelvin-kdf`, 3 in `kelvin`):

- 8 in `kelvin-core/src/fixed_math.rs` under `#[cfg(kani)]`;
- 56 in `proofs/kani/*.rs`, included by `kelvin-core/src/kani_harnesses.rs`
  under `#[cfg(kani)]` (29, plus 27 integrated 2026-12-02, see "Cleanup");
- 5 in `kelvin-core/src/integrator.rs` (3 from Q8, 2 from Q11) and 3 in
  `kelvin-kdf/src/config.rs` (Q8), all 2026-12-04, item 9;
- 12 in `kelvin-kdf` in all: 4 in `schedule.rs`, 2 in `extractor.rs`, 3 in
  `lyapunov.rs` (Q3), 3 in `config.rs`.

The list below names the 57 harnesses outside the 27 former templates; those
27 are named under "Cleanup" and in
`documentation/verification/PROOF_INDEX.md` (K-INC).

```
# fixed_math.rs
verify_add_no_overflow
verify_sub_no_overflow
verify_mul_range
verify_c1_preimage_bound
verify_c1_large_divisors_collide
verify_c1_division_remainder
verify_c3_step_damping
verify_c3_two_step_dispersion

# included from proofs/kani/
verify_information_loss_total          verify_information_loss_monotone
verify_saturation_point                verify_information_loss_saturating
verify_information_loss_cap_boundary   verify_lyapunov_spectrum_comprehensive
verify_lyapunov_division               verify_lyapunov_error_bounds
verify_lyapunov_quantization           verify_shadow_orbit_bias
verify_perturbation_in_range           verify_c3_quantum_reduction
verify_c3_exponent_arithmetic          verify_c3_exponent_law
verify_c3_contraction_arithmetic       verify_domain_separation
verify_framing_deterministic           verify_shake256_grover_arithmetic
verify_bound_is_min_of_two             verify_ct_select_i128
verify_ct_select_sign_bits             verify_ct_is_zero_u64
verify_ct_select_u64                   verify_ct_select_u64_is_exact
verify_floyd_cycle_detection           verify_hare_leads
verify_find_cycle_is_complete_and_correct
verify_find_cycle_is_sound_for_any_budget
verify_find_cycle_zero_budget

# kelvin-kdf (schedule.rs, extractor.rs, lyapunov.rs)
verify_schedule_info_injective
verify_schedule_key_and_nonce_info_separated
verify_schedule_first_indices
verify_schedule_limit_invariant
verify_extraction_header_injective
verify_extraction_body_injective
verify_pade_ln_bound
verify_lambda_division_no_overflow
verify_perturbation_linear_regime

# kelvin-kdf (config.rs) and kelvin-core (integrator.rs), item 9
verify_q64_product_fits_matches_reference
verify_q64_product_fits_default_g
verify_q64_product_fits_b_below_2_64
verify_dist_cubed_floor_concrete_cases
verify_dist_cubed_floor_any_dc_heavy_pair
verify_dist_cubed_floor_any_dc_mixed_pair
verify_select_divisor
verify_mul_mag_matches_fixed_mul_narrow

# kelvin (authenticated.rs)
verify_chunk_prefix_injective
verify_chunk_open_all_or_nothing
verify_chunk_opens_only_in_place
```

```bash
docker compose -f docker/docker-compose.yml build kani
docker compose -f docker/docker-compose.yml run --rm kani --list
docker compose -f docker/docker-compose.yml run --rm kani --proof <name>
docker compose -f docker/docker-compose.yml run --rm kani          # all 84
```

Latest full run (Q13, 2026-12-04, `a25a1b3`, Kani 0.68.0, CBMC 6.11.0): all
84 listed harnesses passed in one `--all` run, 84 of 84 SUCCESSFUL, every
cover property satisfied, 70 min wall time. The slowest were
`verify_lyapunov_division` (905 s) and `verify_q64_product_fits_matches_reference`
(892 s) ([record](proofs/kani/RESULTS_2026-12-04.md)). Q13 asked for "all 76";
since then Q8 and Q11 had brought the list to 84, so the run covered all 84
(the 76 are a subset). The two unlisted long jobs (`verify_dist_cubed_floor_no_overflow`,
`verify_sum_floor_root`) were still running in their own containers and are
not part of this result. Previous full run: 2026-12-02, `8b19158`, 46 of 46,
about 28 min ([record](proofs/kani/RESULTS_2026-12-02.md)).

Documentation touch-up (Q14, 2026-12-04, S1): README, SECURITY.md,
THREAT_MODEL.md, `documentation/verification/*`, `proofs/lean/README.md`
and this file now give 84 Kani harnesses (all passing in the Q13 run), 182 Lean
theorems (`check.sh` count re-run by grep: 182, 155 primary), the Q11 fix
(item 9) and the conditional CryptoVerif extraction model (Q16, items 2 and 7).
Reading taken: Q7 and Q12 changed tests and build flags, not proof counts, so
they needed no doc change beyond their own TODO entries; the 2026-12-02
records (HARNESS_REVIEW scope, Q3 history) keep their historical counts.

Fixed (2026-12-02): the `kelvin-kdf` harness added from `lyapunov.rs` was also
named `verify_lyapunov_division`, like the `kelvin-core` one in
`proofs/kani/C2_verify_lyapunov_spectrum.rs`. `run-kani.sh` picks the crate by
name, so both list entries ran the kdf harness (and wrote the same log), and
the core harness had stopped running. The kdf harness is now
`verify_lambda_division_no_overflow`; the list has 76 distinct names. After
the fix both ran through `run-kani.sh --proof` in the right crate and passed:
`lyapunov::kani_proofs::verify_lambda_division_no_overflow` (42 s) and
`kani_harnesses::c2_lyapunov::verify_lyapunov_division` (1,313 s, machine
shared with other jobs).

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

These check arithmetic, scheduling, framing and loop invariants. They do
**not** establish the C1 entropy bounds, the C2 spectrum, the C3 quantum lower
bound, the C4 advantage bound, constant-time execution, or a long period in the
real simulator.

## Open work

### 1. C2 — Lyapunov spectrum
- Integrate `lyapunov_proofs.rs` into `kelvin-kdf` under `#[cfg(kani)]`.
- Formalise the Padé error bound against a reference `ln`.
- Alternatively, state the discrete-vs-continuous bound as an assumption and
  document it as such.
- Found (2026-12-01): the `ln(10)` constant in `LyapunovEstimator::estimate`
  (`kelvin-kdf/src/lyapunov.rs`, `Fixed::from_parts(2, 0x4D763776AAA2C000)`) is
  above the true `ln(10)` by about 4,004 raw units (2.2e-16); it looks like an
  `f64` value rounded up. The comment says the estimate always underestimates
  `ln(ratio)` (fail-closed). That holds for the other parts:
  - Padé `2(x-1)/(x+1) ≤ ln x` for `x ≥ 1`: with `z = (x-1)/(x+1)`,
    `ln x = 2(z + z³/3 + z⁵/5 + …)`, and every term is non-negative
    (argument, not machine-checked: the Lean suite has no real `ln`);
  - `x /= 10` and the final division both round down, and Padé increases
    with `x`, so rounding only lowers the estimate.

  It fails for the constant: for a ratio just above a power of ten (≥ 100),
  the Padé error `≈ δ³/12` at `x = 1 + δ` can be smaller than `k · 2.2e-16`, so the
  estimate exceeds `ln(ratio)` by at most `k · 2.2e-16`. The effect on the
  Lyapunov time is at most about one step.
- Proved (2026-12-01, `LyapunovLn.lean`): the integer parts of that argument.
  `2 * num` is exact, the Padé term is `⌊2(x-1)·2^64/(x+1)⌋` and so at most
  the exact value, it never decreases as `x` grows, and `k` divisions by 10
  leave exactly `⌊ratio / 10^k⌋`. So the estimate is at most
  `k·c + Padé(ratio / 10^k)`. Padé ≤ ln stays in prose (no real `ln` in
  the Lean library).
- Fixed (2026-12-02): the constant is now the floor of `ln(10) · 2^64`,
  `Fixed::from_parts(2, 0x4D763776AAA2B05B)` (computed to 60 digits), in
  `LyapunovEstimator::estimate` and in the two Kani harnesses that compare
  against it. With it, the estimate is at most `ln(ratio)` up to the Padé
  argument above. `min_chaos_steps` can change by one step for configurations
  whose ratio is just above a power of ten. Workspace tests (release): 463
  passed, 0 failed; Clippy clean.
- Tested (2026-12-02): the `ln` computation is now its own function,
  `ln_estimate` in `kelvin-kdf/src/lyapunov.rs` (same code, called by
  `estimate`). `kelvin-kdf/src/lyapunov_ln_tests.rs` checks it in two ways:
  - Against the Lean model, bit for bit. The test computes the model's closed
    form `k·c + ⌊2(x - S)·S / (x + S)⌋`, with `x = ⌊r / 10^k⌋` and `k` the
    least count with `x ≤ 10·S`, in plain integers. It matches on edge cases
    (every `10^k·S ± 1`, `i128::MAX`), on the 574 table ratios and on 100,000
    pseudo-random ratios across every `k`.
  - Against `⌊ln(r / 2^64)·2^64⌋`, computed to 80 digits by
    `scripts/lyapunov_ln_reference.py` into `lyapunov_ln_reference.rs`.
    The estimate never exceeds it on any of the 574 ratios (just above 1.0
    and around every power of ten that fits, plus 400 random ones). The
    tightest rows are just above 1.0, at a margin of 0 raw units after the
    floor.
  - As a control, the same model with the old constant (`0x…C000`) exceeds
    the reference on 85 of the 574 rows, by up to 72,078 raw units.

  This checks the combined claim "estimate ≤ ln" on these ratios only;
  Padé ≤ ln is still not proved. Workspace tests (`cargo test --workspace
  --exclude kelvin-fuzz`): 469 passed, 0 failed, 16 ignored.
- Found (2026-12-02): `cargo clippy -p kelvin-kdf --all-targets -D warnings`
  (clippy 0.1.99, host) fails on `origin/dev` at `dbee23b`, in test code
  this change does not touch: two `unusual_byte_groupings` in
  `kelvin-kdf/src/config.rs` (lines 932 and 949) and five lints in
  `kelvin-kdf/src/orbital_state.rs` (lines 808 to 871). Not fixed here:
  other sessions are working on those files.
- Proved (2026-12-03, Q15, `proofs/lean/src/KelvinProofs/LnBound.lean`,
  37 theorems, no Mathlib, `check.sh` passes with 167 theorems): the `ln`
  estimate never exceeds `ln`.
  - How `ln` is stated: the Lean library has no reals, so `y ≤ ln x` is the
    `Rat` proposition `LnGe x y := ∀ N, Σ_{n≤N} yⁿ/n! ≤ x` (every Taylor
    partial sum of `exp y` is at most `x`). For `y ≥ 0` the partial sums
    increase to `exp y`, so this is exactly `exp y ≤ x`; that equivalence
    (the definition of `exp` by its series) is the only step outside Lean.
    No limit or approximation is used inside the proofs.
  - `pade_lnGe`: `2(X-1)/(X+1) ≤ ln X` for every rational `X ≥ 1`, from
    `E_N(2z)(1-z) + z·T_N(2z) ≤ 1+z` (`z = (X-1)/(X+1)`, induction on `N`).
  - `padeRaw_lnGe`: the term as the code computes it (`padeRaw`, Q32.64,
    rounded down) satisfies `padeRaw x / 2^64 ≤ ln(x / 2^64)` for every raw
    `x ≥ 2^64`.
  - `lnTen_lnGe`: `0x2_4D763776AAA2B05B / 2^64 ≤ ln 10`, from the tail bound
    `E_N(w) ≤ E_40(w) + T_40(w)` (`2w ≤ 41`) and one exact rational
    computation checked by the kernel (`decide +kernel`, not `native_decide`).
    The margin is about `3.6e-19`; the tail term is about `4e-34`.
  - `lnGe_add`: `u ≤ ln a ∧ v ≤ ln b → u + v ≤ ln(ab)`, via the binomial
    identity `T_n(u+v) = Σ_i T_i(u)T_{n-i}(v)` and
    `E_N(u+v) ≤ E_N(u)·E_N(v)`.
  - `estimate_lnGe`: for every raw ratio `r` and `k` with `⌊r/10^k⌋ ≥ 2^64`,
    `(k·c + padeRaw ⌊r/10^k⌋) / 2^64 ≤ ln(r / 2^64)`. `loop_keeps_ge_one`
    shows the Rust loop always stops with `⌊r/10^k⌋ ≥ 2^64` when
    `r > 2^64` (for `r ≤ 2^64` the code returns 0).
  - Not covered: the Rust code is tied to the model by the bit-for-bit test
    above, not by a proof; the Q32.64 additions are modelled as exact (no
    `i128` overflow: `k ≤ 18`, sum below `45·2^64`); and the Lyapunov
    spectrum (the rest of C2) is not proved.
  - Reading taken (Q15 asked for "a real-valued ln bound without Mathlib"):
    the Taylor-partial-sum characterisation of `exp` was chosen over an
    `atanh`-series definition of `ln`, because with the latter Padé ≤ ln is
    true by definition (Padé is its first term) and says nothing.

### 2. C4 — Keystream indistinguishability
- Write the game sequence and the two hybrid bounds explicitly.
- Decide the operational bound (`2^-128` vs `2^-960`) and state the SHAKE256
  assumption it rests on.
- Do not describe it as proved until a checked artifact exists.
- 2026-12-04 (Q16): the extraction step is now in a CryptoVerif model
  (`formal/cryptoverif/kelvin_extraction*.ocv`, item 7). It gives
  `Adv ≤ 2·Pf + 8·qH/|config|` for the first key and for a keystream block,
  in the random-oracle model for SHAKE256, for a uniformly drawn configuration
  and a bijective `Φ^t`. That is a conditional statement, not C4: the
  `|config|` term (in practice `2^Hmin(config)`) is not bounded for real
  configurations, the model has two instances and two keystream steps, and
  it treats the ChaCha20/AEAD layer as out of scope.

### 3. C5 — Side-channel hardening
- Done (2026-11-29): [audit by reading](documentation/security/side_channel_audit_2026-11-29.md)
  of the encrypt/decrypt paths. It found no place there that needs an additional
  `subtle` primitive. Dependencies, parsing, CLI and bindings were not covered.
- Done (Q6, S1 2026-12-04): dudect fixed-vs-random-key measurement of
  encrypt/decrypt, [results](documentation/verification/evidence/constant_time_2026-12-04.md), bench
  `tests/constant_time_bench/src/encrypt_decrypt.rs`
  (`constant_time_bench --filter bench_ct_`).
  - Paths: `ChaChaStream` (the cipher `Kelvin::encrypt`/`decrypt` use after the
    orbital setup, 32-byte key), `KelvinPhotonAuthenticated` and
    `KelvinQuantumAuthenticated` (`encrypt_final`/`decrypt_final`, 2048-byte
    seed). Fixed 256-byte plaintext; only the encrypt/decrypt call is timed.
    Reading of "keys": the cipher key/seed, not the `OrbitalConfig` (building a
    `Kelvin` per measurement would run the simulation each time).
  - Pinning: `start /affinity F0 /high` = logical CPUs 4–7 (2 physical cores
    with SMT siblings) of a Xeon E5-2683 v4, priority High; Windows 11,
    100 ns timer. Turbo/frequency scaling not disabled.
  - Measurements: 100,000 per benchmark per run; two complete runs (2: 15:54–
    16:22, 3: 16:22–16:50) with the final harness, plus a first run with a
    harness whose untimed preparation differed between classes (Right drew
    2048 random bytes, Left did not; fixed after it, stopped by a tool time
    limit before the last benchmark).
  - Nothing else ran: no Docker container (`docker ps` empty, the user stopped
    the long jobs), no cargo/Kani/Lean job, the other sessions idle, processor
    load 0 % at the start; Docker Desktop and the idle sessions stayed resident.
  - max t (run 2 / run 3): chacha encrypt −1.55 / −2.07, chacha decrypt
    +2.34 / +1.47, photon decrypt −1.69 / −1.56, quantum encrypt +1.43 (from a
    crop of a few hundred samples) / −2.74, quantum decrypt +2.09 / −1.68,
    **photon encrypt +5.74 / +2.90** (first harness: −6.31, photon decrypt
    −7.76).
  - Reading: no key-dependent timing detected at 10^5 measurements for
    ChaCha20-Poly1305, Quantum and Photon decrypt. Photon encrypt is
    **inconclusive/unstable** (above 4.5 once, below once, sign flips across
    harness versions; decrypt runs the same keystream code and stays below).
    Not claimed constant-time. Open: 10^6+ measurements on one isolated physical
    core with turbo off for Photon; AES-GCM, Prism/Split/Flare/Chaos/streaming;
    failing tag checks; ctgrind on the machine code.
- Done (2026-12-02): NIST SP 800-90B `ea_iid` / `ea_non_iid` (official tool,
  Docker) on 1,000,000 bytes of keystream per mode, `documentation/verification/evidence/nist_ea_2026-12-02.md`.
  IID min-entropy 7.865 (photon), 7.874 (quantum), 7.878 (secure) bits per byte;
  non-IID 7.315 / 7.126 / 7.250. All IID tests pass. An OS-random control gives
  7.882 / 7.276, so the values are in the control's range. One key per mode.
  This is a statistical check of the conditioned output, not a side-channel
  result (filed here as requested; it belongs with item 4 as well) and says
  nothing about the entropy of the orbital state.

### 4. C1 — Entropy accounting
- Done: the placeholder `kelvin-core/src/information_loss.rs` (which returned
  `steps * 1.0`) and its public export were deleted.
- Done (2026-11-29): `RoundingLoss.lean` characterises the collisions of one
  `Div` and one `Mul` with the other operand fixed.
- Done (2026-11-29): the claim that every division loses at least 1 bit (C1
  gaps 1 and 4) is withdrawn, with the 40 bits/step and 96-step figures and the
  C3 and C4 terms built on it. With the default `G` the division is injective
  for `dist_cubed ≤ 6` (distance up to about 1.8 AU).
- Done (2026-11-29): the claim that `dist_cubed` is uniformly distributed (C1
  gap 2) is withdrawn. `tests/information_loss` rejects it (K–S p = 0.000000).
- Done (2026-11-29): C1 gap 5 (independence of rounding errors) is relabelled
  Open, since no measurement supports it.
- Done (2026-12-01): an upper bound on the loss of one division, for every
  distribution of `dist_cubed` on `1 .. U`. Each quotient has at most
  `(U - 1) / m + 1` preimages, `m = ⌊G·2^64 / U⌋` (`divisor_fibre_span`), so the
  min-entropy drops by at most `log2` of that. Default `G`: at most 1 bit up to
  `dist_cubed = 8.0`, under 35 bits up to `2^20`. The step from the count to
  min-entropy is by reading.
- Done (2026-12-01): along a chain of steps that each have one varying input,
  the first monotone, fibre widths multiply, so the min-entropy losses add
  (`fibreWidth_comp`).
- Remaining: a Verlet step is not such a chain. `dx * factor` and the sums over
  bodies take two inputs that both depend on the state, which this does not
  cover. A lower bound (that information *is* lost) is not claimed.
- Done (2026-12-01): **at the level of the whole state, a Verlet step loses
  nothing.** `Integrator.lean` (`unstepR_stepR`, `iterate_stepR_injective`)
  proves that the step as the Rust code rounds it, with the acceleration,
  half-kick and drift as arbitrary functions, has an exact inverse, so any
  number of steps is injective on the full state (positions and velocities of
  every body). The rounding losses inside one operation, bounded above, are
  recovered from the variables the step keeps. They do not aggregate across
  steps: the min-entropy of the full state is preserved exactly. Information can
  only be lost where the state is reduced: the extraction that hashes or
  truncates it. This is the proof of the bit-for-bit Verlet reversal measured
  in item 12.
- Done (2026-12-02): `kelvin-core/tests/verlet_reversal.rs` runs the inverse on
  the real Rust step: `unstep` mirrors `unstepR` (undo kick, drift, kick with the
  same `Fixed` operations) and `unstep(verlet_step(s)) == s` held bit for bit on
  6,000 steps of 300 random 2–5 body configurations, and on 300 more with
  bodies placed within a few raw units of each other or coincident (the
  `dist_cubed` floor). A test on finitely many inputs; the proof is the Lean one.
- Consequence: any claim that the integration itself is one-way, or that
  information loss accumulates with the number of steps, is false for the full
  state. One-wayness has to come from the extraction.
- Done (2026-12-01): an antitone first step on a range (`fibreWidth_comp_anti`).
  `(G / dist_cubed) * mass` with mass at least 1.0 merges no more values of
  `dist_cubed` than the division alone (`force_factor_times_mass_span`).

### 5. C3 — Quantum reduction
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

### 6. C6 — Periodicity detection
- Done: `find_cycle` / `detect_orbital_period` run Floyd on the real simulator.
- Done: the Kani harnesses call `find_cycle` (bounded to 6 states); the
  unit-`State` stub is removed.
- Done (2026-11-29): `FloydCorrectness.lean` proves the algorithm correct with
  no bound on the number of states. The link to the Rust code is by reading,
  plus a one-off comparison on 4,000 random graphs.
- Done (2026-11-27): `kelvin-core/tests/period_observed.rs` runs it on the 3-body
  config: no repeat within 20,000 steps (`None`). This is an observation, not a
  proof of a long period.
- Done (2026-12-02): `long_observation_1e7_steps` (ignored test in the same
  file; `cargo test --release -p kelvin-core --test period_observed -- --ignored
  --nocapture`, 255 s) ran Floyd with a budget of 10^7 steps on four 3-body
  configurations in parallel: the default 3-body config, the same with dt/2,
  `sample_key.json` with its own dt, softening and g, and its bodies with the
  default softening. All four: **no period found within 10,000,000 steps**
  (the hare ran 2x10^7). This is an observation, not a proof: a period longer
  than 10^7 steps, or none within what a 128-bit-per-field state allows, is not
  excluded. Details in `documentation/verification/evidence/period_observed_2026-12-02.md`.

### 7. Protocol-level proofs (tooling in place)
- Images: `docker/docker-compose.formal.yml` (ProVerif, Tamarin, CryptoVerif,
  EasyCrypt, Z3/CVC5, Rust analysis).
- Smoke tests: `formal/` and `scripts/formal-tools.ps1`.
- Tamarin nonce models: reuse is falsified (attack), fresh nonces verified.
- Done (2026-12-01): `formal/tamarin/kelvin_key_schedule.spthy` models
  `KeySchedule::next_key` (HKDF key and nonce labels, BLAKE3 reseed) over three
  epochs, with every nonce public and any seed stealable. Tamarin 1.12 verifies
  forward secrecy (stealing seed i exposes keys i, i+1, …, never an earlier key
  or seed) and that public nonces do not give keys. The control model with one
  label for key and nonce is falsified, as it should be. The model is symbolic
  (perfect hash and PRF) and bounded to three epochs; an unbounded version with
  an induction lemma did not terminate.
- Done (2026-12-01): `formal/tamarin/kelvin_hybrid_keys.spthy` models
  `HybridKeyPair::from_bodies`. There is no handshake protocol in
  `asymmetric.rs`, only the derivation of four key pairs from one orbital state
  with one `extract_seed` tag each. Tamarin verifies that breaking one scheme
  never gives another's private key, and records that revealing the orbital
  state gives all four (by design). The control with a shared tag falsifies
  exactly the two affected lemmas.
- Done (2026-12-02): ProVerif versions `formal/proverif/kelvin_key_schedule.pv`
  and `formal/proverif/kelvin_hybrid_keys.pv` (ProVerif image
  `kelvin-proverif`), with unbounded sessions. The queries tie each reveal to
  the same session, which is stronger than the Tamarin lemmas. Key schedule:
  4 of 4 secrecy queries true, Keys reachable. Hybrid keys: 4 of 4
  independence queries true; a trace reveals the state and gives all four
  private seeds with no scheme broken; Derived reachable. Each file takes a few
  seconds. As with Tamarin, a control check run on 2026-12-02 (not committed)
  failed where it should: one label for key and nonce made the three key
  queries false, and one tag for ML-KEM and Curve25519 made exactly those two
  queries false.
- Done (2026-12-02): CryptoVerif 2.13 models in `formal/cryptoverif/`
  (run: `docker compose -f docker/docker-compose.formal.yml run --rm cryptoverif
  -lib /root/.opam/default/doc/cryptoverif/default formal/cryptoverif/<file>.ocv`).
  `kelvin_key_schedule.ocv`: key 1 is indistinguishable from random given
  nonce 1 and seed 2, advantage <= 2*Pf. `kelvin_key_schedule_epoch2.ocv`: key 2
  is secret given nonces 1-2 and seed 3 (seeds 1, 2 hidden), advantage
  <= 2*Pf + 2*Pf. Control `..._same_label.ocv` (one label for key and nonce):
  not proved, as it should be. Assumptions, exactly: (A1) seeds, keys, nonces
  are one fixed-size uniform type (truncation and XOF length abstracted);
  (A2) HKDF-Extract+Expand(SHA3-512) and prefixed BLAKE3 are together one PRF
  keyed by the secret seed with three distinct labels (key, nonce, reseed) -
  for BLAKE3 this is a random-oracle-style assumption, and Extract needs a
  uniform 2048-byte seed; (A3) index and step are public and folded into the
  label; (A4) nonces are public. NOT covered: the orbital extraction (so C4 is
  NOT proved: this is the key schedule only), the AEAD, side channels, the
  unbounded chain (two epochs, not induction).
- Done (2026-12-04, Q16): CryptoVerif 2.13 models of the EXTRACTION step,
  `formal/cryptoverif/kelvin_extraction.ocv` (+ `_seed`, control
  `_same_header`). Code covered: `run_simulation_pipeline` (seed =
  SHAKE256 over `DOMSEP_ORBITAL_STATE_V1`, nonce, G, softening, step, body
  count and the bodies after `total_steps` steps,
  `extract_shake256_into_with_nonce`), `KeySchedule::next_key` on that
  seed, and the per-step keystream blocks of `process_chunk`. Each file runs
  in a few seconds. Results:
  - `kelvin_extraction.ocv`: key 1 secret, given nonce 1, seed 2, the
    keystream block of the same instance at another step, and the seed of a
    second instance (same configuration, other nonce): advantage
    `≤ 2·Pf(time_1, 3) + 8·qH/|config|`. The keystream block at step t2 is
    secret given the one at t1: `≤ 8·qH/|config|`. "All queries proved."
  - `kelvin_extraction_seed.ocv`: the extracted 2048-byte seed is secret
    given both keystream blocks and the other instance's seed (no schedule
    outputs): `≤ 8·qH/|config|`. The seed cannot be real-or-random secret
    in the main game, because seed 2 = f(seed, reseed) is public and checks any
    candidate; CryptoVerif refuses it there, and the `seedA` query also kept
    it from proving key 1, hence the separate file.
  - Control `kelvin_extraction_same_header.ocv` (the revealed keystream
    block uses the seed's domain separator and step, so it equals the seed):
    key 1 NOT proved; the block at t2 still proved. The result therefore
    rests on the framing/domain separation.
  Assumptions, exactly (also in the file header):
  (E1) SHAKE256 on the framed state is a random oracle with one fixed-size
  output type (output length/truncation abstracted, as A1); the adversary
  makes qH oracle queries.
  (E2) the framing is injective and splits into a public header (domain
  separator, nonce, step; G, softening and body count are public) and the
  state; the domain separators of orbital extraction and keystream are
  distinct (the Kani harnesses `verify_extraction_header_injective` /
  `_body_injective` check the Rust framing; the model takes it as given).
  (E3) the simulation `Φ^t` is public and deterministic; the adversary can
  run it forwards and backwards (item 12: not one-way). Nothing is assumed
  about chaos.
  (E4) THE CRUX: the secret configuration is uniform over a set of size
  `|config|`, and for each public step `Φ^t` is a bijection from
  configurations to states with a public inverse (true for the rounded
  Verlet step by `Integrator.lean`, where the simulation is defined; not
  shown for Euler; monitoring aborts are ignored). Guessing any state is
  then guessing the configuration. For real inputs read `|config|` as
  `2^Hmin(config)`; that min-entropy is NOT established (items 3, 4), so
  the bound is only as strong as that unknown figure.
  (E5) A1-A4 of the key-schedule model, with the uniform seed of A2 now
  derived from E1 instead of assumed.
  (E6) public: nonces, steps, domain separators, G, softening, body count,
  code.
  NOT covered: the min-entropy of `OrbitalConfig` (so C4 is still not
  proved), more than two instances or two keystream steps, the unbounded
  chain, ChaCha20/AEAD, side channels, Euler.
  Run note: the first version stated E4 as a CryptoVerif `collision`
  ("guessing `sim(config, t)` succeeds with probability Psim") with
  `independent-of`. CryptoVerif stayed in "global dependency analysis on c
  inside simplify": 14 CPU-hours on the full model and over 5 minutes on a
  one-query model, with no verdict. The bijection form above replaced it.
  Interpretation (no questions asked): "include the extraction" = model the
  SHAKE256 extraction of the simulated state, with the configuration as the
  secret and its entropy as a stated parameter. The task did not ask to
  bound that entropy, and the model does not bound it.
  The run of the old model (container
  `kelvin-formal-cryptoverif-run-76560d8d3a85`, started 2026-12-03) was
  still running at commit time; stopping it was not permitted from this
  session. Its result does not matter (superseded) and it can be stopped.
- Remaining: a protocol model if a handshake is added.

### 8. Dependency advisories — resolved
- `pyo3` bumped to 0.29.3 (`kelvin-pyo3`); `ml-dsa 0.0.4` removed as an unused
  direct dependency of `kelvin-cli` (`kelvin-kdf` already used 0.1.2).
- `kelvin-ffi` uses the maintained `pastey` instead of `paste`.
- `cargo audit`: 0 vulnerabilities. `cargo deny check`: advisories, bans,
  licences and sources all ok.
- The remaining unmaintained dependencies are bench/test-only and are listed
  with justification in `deny.toml`.

### 9. Force factor overflow in close encounters
- Found (2026-11-29): when `dist_sq < 48,441,734` raw units (bodies closer than
  about 1.31e-6 AU with the default softening), `G / dist_cubed` does not fit in
  `i128` and `Div` silently keeps the low 128 bits
  (`QuotientRange.lean`).
- Reproduced once in Rust (throwaway probe, not committed): two bodies `2^-20`
  AU apart pass `OrbitalConfig::new` and `detect_collapse`, and
  `compute_accelerations` pushes them apart instead of together.
  `MIN_SEPARATION` (about 6e-8 AU) is below the overflow range.
- The result is the same on every run, so this is wrong physics, not
  non-determinism. Whether a simulated trajectory gets that close has not been
  examined.
- Fixed (2026-11-30): `compute_accelerations` floors `dist_cubed` so that both
  `G / dist_cubed` and its product with the heavier mass of the pair fit in
  `i128`. A first version covered only the quotient, and bodies of mass 1.25
  still repelled (found by the Greptile review of pull request 93).
- Apart from rounding at the boundary itself, inputs whose products already fit
  give identical output. The previously wrapping cases change.
- Regression test `close_pair_attracts` covers masses 1, 1.25 and 100.
- Proved (2026-11-30): `floor_mul_fits` in `QuotientRange.lean`. For a divisor
  at least the floor, `G / D` and its product with any mass up to the heavier
  one fit in `i128`, provided `G * heavier` fits. The link to the Rust code
  (`min_dist_cubed`, `Fixed::div`, `Fixed::mul`) is by reading.
- Done (2026-11-30): `OrbitalConfig::validate` rejects a configuration where
  `G` times any mass does not fit in Q32.64 (`ConfigError::GravityMassOverflow`),
  which discharges that hypothesis for validated configurations.
- Checked (2026-11-30): in a release build (rustc 1.97, x86_64) the `max` calls
  compile to conditional moves (`cmovl`, `cmovle`, `cmovge`); the only jumps in
  the pair loop are the fixed-count loops of `sqrt` and `Div`. Other targets and
  compilers are not checked, and no timing was measured.
- Superseded options: raising the softening to `2^45` raw, rejecting such
  separations, or saturating `Div` each change the output for the affected
  inputs, and the first changes it for every input.

- Found (2026-12-02): even with the floor, the `i128` sum of accelerations in
  `compute_accelerations` can overflow for a close pair. In a debug build
  (overflow checks on) `verlet_reversal.rs` hit `attempt to add with overflow`
  (`fixed_math.rs` `AddAssign`) in 2 of 300 close-encounter trajectories within
  20 steps; those trajectories were abandoned in the test and counted. Release
  builds wrap instead, so the release run completes all 6,000 steps and the
  step stays exactly invertible (wrapping add/sub cancel), but the physics there
  is wrong. Not fixed; no pinned value changed.
- Fixed (2026-12-04, Q11, S1). **Cause:** not the close pair itself. In both
  trajectories an earlier close encounter had ejected a body to about 2^21 AU;
  after the drift the `dist_sq * dist` of its pairs wrapped (`dist_cubed` above
  2^63 AU^3), the wrapped value met the floor, and a pair millions of AU apart
  received the largest possible force, which overflowed the sum. The floor also
  never bounded `dx * (G/D * m)` nor the sum over pairs. **Change**
  (`kelvin-core/src/integrator.rs`, `compute_accelerations`, `mul_mag`,
  `select_divisor`):
  - *far pairs get no force*: if `r_j - r_i`, a squared component, the squared
    length plus `eps^2`, or `dist_cubed` does not fit in `i128` (default
    softening: separation of about 2^21 AU or more), the pair contributes 0.
    The true acceleration there is below about 2^-30 AU/yr^2 for the default G
    and masses up to 100. This is a stated cut-off, not a silent saturation;
  - *per-pair budget*: the divisor is the largest of `dist_cubed`, the old floor
    `G*H/2^63 + 1`, and `G*H*|dx|_max / 2^(62-k) + 1` with `2^k > n - 1`
    (saturated to `i128::MAX` if the product overflows). Each component of one
    pair's acceleration is then below `2^(127-k)` raw and the sum of `n - 1` of
    them below `2^127`. The new term only binds when one pair would exceed
    about `2^(62-k)` AU/yr^2; with the default softening and masses up to 100 a
    pair stays below 2^47 AU/yr^2 (`close_pair_acceleration_scale`). Proved for
    up to 2^28 bodies (`debug_assert` above that).
  - **Which outputs change:** only inputs where the former code overflowed
    somewhere (wrapped in release, panicked in debug) or where the new term
    binds. `kelvin-core/tests/accel_overflow.rs` compares against the former code with
    every operation checked: identical on every input where it fits (45,000
    random configurations, close/ordinary/far/near-`i128`-limit positions,
    masses to 2^10 and to 100, two softenings).
  - Deterministic, no floats, selection by masks and `max` (no new
    data-dependent branch in the source; assembly not re-inspected).
  - **Regression tests:** `accel_overflow.rs::former_overflow_trajectories_step_without_panic`
    (the two failing states, one step before the panic, then 50 steps);
    `verlet_reversal.rs::unstep_inverts_verlet_step_close_encounters` now
    requires all 6,000 steps with 0 aborted in debug as well as release;
    `extreme_inputs_do_not_overflow` (100 coincident bodies, positions at
    `i128::MIN/MAX`, heaviest mass `validate` accepts, softening up to
    `i128::MAX`); unit tests `mul_mag_matches_checked_mul` (200,000 random
    pairs + boundaries) and `select_divisor_cases`.
  - **Lean** (`QuotientRange.lean`, 7 new theorems, suite 182 after rebasing on Q8/Q15/Q17):
    `lt_of_sq_fits` (a component whose square fits is < 2^96), `budget_of_floor`,
    `budget_of_saturated`, `pair_accel_le` (one pair < 2^(s+65)),
    `sum_natAbs_le`, `sum_natAbs_lt` (fewer than 2^k terms < 2^(127-k) sum to
    < 2^127, so every partial sum fits), `accel_component_fits` (combines them
    with `floor_mul_fits` for the divisor the Rust code computes). Not modelled:
    the far-pair detection itself (tested), and that signed `Fixed::mul` has
    magnitude `mulMag` (by reading, as before).
  - **Kani** (2 new harnesses in `integrator.rs`, added to `run-kani.sh`, now
    84 with Q8): `verify_select_divisor` (all `dist_cubed, floor < 2^127`, any `gmx`,
    overflow flag, `far`, shifts 34..61: divisor in `1..=i128::MAX`, equal to
    `i128::MAX` when far or saturated, else exactly the max of the three terms)
    SUCCESSFUL, 79 checks, 0.7 s; `verify_mul_mag_matches_fixed_mul_narrow`
    (`a < 2^127`, `b < 2^16`: `mul_mag` equals `Fixed::mul`) SUCCESSFUL, 24
    checks, 124 s. Full-width `mul_mag` is not Kani-checked (128x128 multiplier
    equivalence; see Q8's 35 h run): covered by the random unit test only.
    Q8's `check_pair` harnesses state the pre-Q11 divisor `max(dist_cubed,
    floor)`; they still apply because the Q11 divisor is at least that (a
    larger divisor only shrinks `G / D`).
  - Reading taken for "extend the floor or another rule you justify": the far
    cut-off is the rule for pairs whose separation does not fit; the budget
    term is the extended floor. No pinned test value changed.

- Kani (Q8, 2026-12-04, Kani 0.68.0, one harness per container, 30 min
  limit). This ties the Rust code to the Lean model for the narrow cases
  only:
  - `verify_q64_product_fits_matches_reference` (`kelvin-kdf/src/config.rs`):
    `q64_product_fits(a, b)` equals the four-limb reference `reference_fits`
    for **all** `i128` pairs a, b, with no bound. SUCCESSFUL, 1,030 s.
    `reference_fits` moved out of the test module (now `cfg(any(test, kani))`)
    so the harness can call it. Two cheaper variants also pass:
    `verify_q64_product_fits_default_g` (a = default G, b any; 22 s) and
    `verify_q64_product_fits_b_below_2_64` (b any `i64` raw; 11 s). The
    full-width harness finished, so no bound was needed.
  - `dist_cubed` floor (`kelvin-core/src/integrator.rs`, `kani_proofs`). A
    helper `check_pair` repeats the expressions of `compute_accelerations`
    (heavier mass, `G * heavier`, `min_dist_cubed`, `G / max(dc, floor)`,
    `factor * m` for both masses). It asserts that `G * heavier` and both
    `factor * m` fit (128-bit limb check of the rounded product, since `Mul`
    wraps), and that the quotient and products are non-negative. Results:
    `verify_dist_cubed_floor_any_dc_heavy_pair` (masses 100, 100, **any**
    positive `dist_cubed`; 27 s), `verify_dist_cubed_floor_any_dc_mixed_pair`
    (masses 100, 1, any positive `dist_cubed`; 27 s) and
    `verify_dist_cubed_floor_concrete_cases` (mass pairs from {1, 100},
    `dist_cubed` in {1 raw, floor, 1.0}; 74 s): all SUCCESSFUL. Two windowed
    variants (`dist_cubed` in a 2^16-raw window around the floor, masses fixed)
    also passed; they were dropped because the any-`dist_cubed` harnesses cover
    them.
  - Did not finish: with symbolic masses in [1, 100], CBMC hit the 30 min
    limit both for the floor alone (no division: `floor == (gm >> 63) + 1`,
    `G * heavier` fits) and for a 2^16 window of `dist_cubed`. Those two
    harnesses were removed. The full-width harness
    `verify_dist_cubed_floor_no_overflow` (any masses in [1, 100], any positive
    `dist_cubed`, unwind 200) has run in its own container since 2026-12-02
    22:03 UTC: **Kani did not finish after 35 hours** (still running at the
    time of this commit, no verdict). It stays in `integrator.rs` but is not in
    `run-kani.sh`, and it is **not** claimed as proved.
  - Split: the full-width statement (any `G * heavier` that fits, any divisor
    at least the floor) is the Lean theorem `floor_mul_fits`
    (`QuotientRange.lean`); `OrbitalConfig::validate` discharges its
    hypothesis for validated configurations. Kani checks the Rust expressions
    themselves, but only for the mass pairs (100, 100), (100, 1) and the
    concrete cases, with default G. For other masses the link from the Rust code
    to the Lean model is still by reading.
  - Not covered by either: the acceleration sum found above. Covered since by
    Q11 (Lean `accel_component_fits`, Kani `verify_select_divisor` and
    `verify_mul_mag_matches_fixed_mul_narrow`; see the Q11 entry above). All
    Q8 and Q11 harnesses passed again in the full 84-harness run of
    2026-12-04 (Q13).
- Stopped by the user without a verdict (2026-12-04, recorded in Q6):
  - gracious_beaver: Kani `verify_dist_cubed_floor_no_overflow`, full width,
    about 36 h, no verdict; the Lean theorem `floor_mul_fits` covers the
    statement.
  - `verify_sum_floor_root` (docker-kani-run-de373dbee3f1): about 21 h, no
    verdict; the Lean theorem `sum_natAbs_lt` covers it.
  - The collision-based CryptoVerif run
    (kelvin-formal-cryptoverif-run-76560d8d3a85): 14 h+, no verdict, obsolete,
    replaced by the extraction model of Q16.

### 10. Flare scheme keys — fixed
- Fixed (2026-11-29): `generate_fhe_key` separated schemes with a mask that
  contained no secret, so one scheme's key gave the others
  ([audit, finding 1](documentation/security/side_channel_audit_2026-11-29.md)). It now
  hashes the scheme together with secret material, and the length as `u64`.
- All keys from this function changed; keys made earlier remain related.
- Done (2026-12-02): `flare::tests::test_fhe_key_known_answer` passes on
  i686-unknown-linux-gnu, natively and under `qemu-i386`, and on
  aarch64-unknown-linux-gnu under QEMU (rustc 1.100.1, release, generic target
  CPU). It now runs in `docker/build-multiarch.sh --kat`.

### 11. Quantum (H) mode uses floating point
- Found (2026-11-29): its orbital reseed runs in `f64`, outside the integer-only
  statement of `SECURITY.md` assumption 4.
- Found (2026-11-30): not only the reseed. The whole orbital simulation behind
  Quantum mode (`kelvin-kdf/src/orbital_state.rs`) is `f64`. On the keystream
  path it uses only `+`, `-`, `*`, `/` and `sqrt`, which IEEE 754 rounds
  exactly, and Rust does not fuse them into FMA. So the output should match on
  every target with binary64 hardware arithmetic; x87-only targets (i586) round
  differently. `ln` appears only in `estimate_lyapunov`, which the keystream does
  not call. This is an argument, not a test.
- Done (2026-11-30): `test_known_answer_across_reseeds` pins the keystream across
  eight orbital reseeds (x86_64 value).
- Done (2026-12-02): `test_known_answer_across_reseeds` passes on
  i686-unknown-linux-gnu (natively and under `qemu-i386`) and on
  aarch64-unknown-linux-gnu (QEMU), so the f64 keystream matches x86_64 on
  both. It now runs in `docker/build-multiarch.sh --kat`. Rust's i686 target
  uses SSE2 for `f64`. x87-only targets (i586) remain untested, and there the
  argument above predicts a difference.
- Remaining: decide whether to move the simulation to Q32.64 (portability then
  no longer depends on the target having binary64 hardware arithmetic).

### 12. Neither integrator is hard to reverse
- Tested (2026-12-02): `verlet_reversal.rs` (a) exact inverse on random and
  close-encounter configurations, (b) velocity flip: N steps, flip, N steps,
  flip back equals the start bit for bit on three 5-body configurations (one
  with a close pair) for N = 10,000 (default test) and N = 1,000,000
  (`--release -- --ignored`, 168 s). Both pass.
- Found (2026-11-30): Q32.64 Verlet reverses bit for bit. Run N steps, flip
  every velocity, run N steps, flip back: the initial state returns exactly
  (checked up to N = 1,000,000), although a 1-raw-unit nudge grows by about
  13 orders of magnitude. Reasons: `+` on `i128` is exact, accelerations
  depend only on positions, and `Mul` rounds symmetrically
  (`round(-y) = -round(y)`). The same scheme in `f64` ends 7 AU off.
- Proved (2026-12-01): `Integrator.lean` shows, for any acceleration function
  and any rounding, that the Verlet step has an exact inverse
  (`unstepR_stepR`, so `iterate_stepR_injective`) and that a velocity flip
  runs it backwards whenever the drift rounds symmetrically
  (`stepR_time_reversal`). The measurement above is now a theorem. Euler is
  not covered: its stages are not of that form.
- Explicit Euler is not undone by a velocity flip, but each step inverts by
  fixed-point iteration (guess x, set v = v' - a(x)·dt, then x = x' - v·dt;
  3–7 iterations per step). At the fixed point the forward step reproduces
  the target bit for bit. Bit-exact recovery over 1,000,000 steps on
  `sample_key.json`.
- Rounding makes Euler occasionally many-to-one. On a 5-body system the
  inverse from the true state picked another valid preimage 1 raw unit away,
  229,000 steps back from step 1,000,000, and chaos then carried it 8.4 AU
  off. Most later backward steps stopped converging, so a wrong branch is
  detectable; a backtracking search was not tried.
- Positions only, no velocities: two consecutive positions fix
  `round(v·dt)`, so each velocity component is one of about `1/dt` (1024)
  raw values. Velocity changes between snapshots are known (accelerations
  depend only on positions), so k snapshots leave about `2048/k` candidates
  per component. Measured after 1,000,000 steps:

  | Known position snapshots | sample key | 5 bodies |
  |---|---|---|
  | 2 | 2^90 states | 2^150 states |
  | 10 | 2^66 | 2^115 |
  | 100 | 2^36 | 2^63 |
  | 1,000 | 2^12 | 2^19 |
  | 10,000 | 2^9 (Verlet), unique (Euler, from k = 5,000) | unique (Verlet) |

  Once unique, the run back to step 0 is exact (Verlet). The plateau on the
  planar test system (2^30) is z-velocities too small ever to move a
  position, so every candidate gives the same trajectory.
- Consequence: one-wayness cannot come from the integrator. It has to come
  from what the output reveals per step (hashing, truncation), which is
  the next thing to test.
- Remaining:
  - Done (2026-11-30): the comments that claimed otherwise were corrected. Originally: `kelvin-core/src/integrator.rs`
    (`euler_step`, "Harder to reverse"), `kelvin-kdf/src/orbital_state.rs`
    ("Harder to reverse = One-way function property"),
    `proofs/specs/verlet_spec.md` ("Not time-reversible"), `THREAT_MODEL.md`
    ("Numerical dissipation in Euler integration (one-way information loss)").
  - `step_reversible` (`proofs/lean/src/KelvinProofs/Integrator.lean`) uses
    exact `Int` multiplication. Proving it with the real rounding (symmetric
    `Mul` plus the velocity flip) would cover the code.
  - Run the positions-only attack against the actual keystream extraction
    output.
  - Try a backtracking Euler inverse at collision points.
- Reproduce: `cargo run --release --example euler_reversal -p kelvin-core`
  and `cargo run --release --example partial_knowledge_reversal -p kelvin-core -- 1000000`
  (add `diag` as a second argument for the 5-body Euler check).

### 13. Fuzzing and mutation testing (2026-12-02)

**Fuzzing.** The four targets in `fuzz/fuzz_targets/` are proptest tests, not
cargo-fuzz targets. `fuzz/libfuzzer/*.rs` now wraps each in a libFuzzer target
(feature `libfuzzer`, so plain `cargo test` is unaffected). Run in
`kelvin-rust-tools` (nightly 2026-11-23), one container per target, 2 h each:
`cargo fuzz run -s none --features libfuzzer <target> -- -max_total_time=7200`.
`-s none` is needed: with ASan this nightly fails to link (`__sancov_gen_`
undefined, rust-lld and bfd alike); safe Rust loses little.

| Target | Runs in 2 h | Crashes |
|--------|-------------|---------|
| `deserialize_config` | 79,191,524 | 0 |
| `simulate_state` | 6,874,464 | 0 |
| `api_encrypt` | 738,158 | 0 |
| `differential_accel` | 431,390,925 (last run, 2 h, after the 4 fixes) | 4 before the fixes (all in the f64 reference model, none in `kelvin-core`) |

`differential_accel` crashed within seconds, four times; each time the
minimised input was a defect of the test's reference, not of `Fixed`:
(1) zero softening with coincident bodies gives NaN in the f64 reference
(`Fixed` floors `dist^3`, TODO 9); (2) a relative-error check with no absolute
noise floor (5e-17 on 4e-9); (3) rounding error scales with the sum of the
absolute pair contributions, not with their cancelled sum; (4) a sign
"mismatch" between 0 and -9e-16. Each is a regression test in
`fuzz/fuzz_targets/differential_accel.rs`; the check now uses
`1e-8 * max(|a|, |b|, sum|terms|) + 1e-14` and ignores signs below 1e-14.
The target was restarted after each fix; the last run (2 h from 23:10) ended
with 431,390,925 executions and no crash artifact.

**Mutation testing** (`cargo mutants -p kelvin-core -p kelvin-kdf --features
kelvin-kdf/serde --jobs 8` in `kelvin-rust-tools`; `scripts/mutation-check.ps1`
is the Kani-harness mutation script and does not use cargo-mutants).

| | Mutants | Caught | Missed | Unviable |
|--|---------|--------|--------|----------|
| First run (all, incl. `#[cfg(kani)]` code that tests never compile) | 1,493 | 501 | 938 (575 outside `cfg(kani)`) | 51 |
| Last run (kani excluded) | 1,153 | 526 | 118 | 508 |

New tests kill the security-relevant survivors: key schedule (independent
HKDF-SHA512/BLAKE3 reference; constant `key_info`/`nonce_info` had survived),
extractor (`extract_seed_extended` returning `vec![]` had survived),
signature verifiers (`Ed25519Verifier::verify -> Ok(())` and the ML-DSA one had
survived), `OrbitalConfig` binary/JSON round trips and every validation bound,
the f64 integrators, `Vec3`/`Fixed` operations and the pinned protocol
constants. `kelvin-core` has no survivors left. The 118 survivors: 63 in
`lyapunov.rs` and 43 in `orbital_state.rs` (the Lyapunov estimate and energy
diagnostics, which do not enter the keystream), 9 in `config.rs`
(`Drop` zeroisation, `q64_product_fits` limb arithmetic, `len < 4` where `<=`
is equivalent), 2 in `asymmetric.rs` (`total_steps < min_chaos_steps` boundary
needs a configuration with `total_steps == min_chaos_steps`), 1 `Drop`.
Many `|`/`^` and `>`/`>=` mutants in the constant-time `sqrt`/`div` loops are
equivalent (the low bits are zero after the shift; `trial >= 1`).

**Bugs found.**
- `Fixed::checked_mul` returned `None` for almost every input (even `1 * 1`:
  the raw `i128` product overflows) and `Fixed::checked_div` returned wrong
  values (`12 / 4 = 0`: `checked_shl(64)` rejects only the shift count). No
  caller uses either. Both now agree with `*` and `/` and report real overflow
  (`kelvin-core/tests/mutation_gaps.rs`).
- `OrbitalState::chaotic_default()` is unbound at step 0 (the moon-like body):
  `check_stability()` fails on it, so `euler_steps(n)` on the default state
  returns `BodyEjected` at its first check. The f64 path is therefore not
  usable from the default state; not changed here.
- `verify_pade_ln_bound` asserted strict positivity for x > 1, false at
  x = 1 + 2^-64 (see Q3 below).

**Kani, older `kelvin-kdf` harnesses (Q3).** `verify_lyapunov_division` (since
renamed `verify_lambda_division_no_overflow`, see the Kani section),
`verify_perturbation_linear_regime` verified unchanged;
`verify_pade_ln_bound` verified after replacing the false claim by
`pade <= x - 1`; all three joined `docker/run-kani.sh` (49 harnesses at the time, 76 with the later additions; docs
updated; the 46-harness full run of `8b19158` predates them, so the three were
run individually). `verify_c5_non_positive_mass`, `_identical_positions`,
`_too_few_bodies` failed under Kani (unsupported constructs) and carried no
symbolic input; replaced by unit tests in `config.rs`.
`verify_extraction_deterministic` and `verify_domain_separation_functional`
pushed bodies through SHA3 (12.5 M and 4.3 M variables). Both runs ended
after the solver calls with Kani's panic "No exit code?" and no verdict, even
with hours of CPU; the second had no symbolic input. They were removed and are
unit tests in `extractor.rs`. Determinism and domain separation of the
extractor are tested, not proved.

**Clippy on the fuzz crate (Q18, 2026-12-04).** `cargo clippy --workspace
--all-targets -- -D warnings` failed only in `kelvin-fuzz` (test
`differential_accel`: 8 uses of `f64::abs`/`f64::sqrt`, banned by
`clippy.toml`). The f64 model there is the independent reference the Fixed
Q32.64 code is compared against, so it stays: `fuzz/fuzz_targets/differential_accel.rs`
and its libFuzzer twin `fuzz/libfuzzer/differential_accel.rs` now carry a
file-level `#![allow(clippy::disallowed_methods)]` with that reason (as in
`kelvin-core/examples/partial_knowledge_reversal.rs`). Nothing the target
tests changed. Workspace tests: 543 passed, 0 failed. The command now passes on the whole workspace, fuzz crate
included (host clippy, exit 0). Reading taken: "whole workspace" means the
default features; the `libfuzzer` feature bins were not linted, because
`libfuzzer-sys` does not build on the Windows host (custom build fails); the
twin got the same allow so a Linux `--features libfuzzer` run should not hit
this lint.

### 14. Mutation testing, second pass (Q7)
- Run (2026-12-03, cargo-mutants 27.1.0, `-p kelvin-core -p kelvin-kdf`, files
  `fixed_math.rs`, `integrator.rs`, `config.rs`, `schedule.rs`, `extractor.rs`,
  `lyapunov.rs`): 1055 mutants, 475 survived on the tree after the first
  mutation-testing pass. About 400 of them were inside `#[cfg(kani)]`-style
  harness modules (`kani_proofs`, `kani_framing`), which `cargo test` never runs;
  Kani checks that code, so they are not counted. The real survivors were in
  `Lyapunov::estimate` (61), `Fixed::sqrt`, `Div`, `Mul`, `checked_mul`,
  `checked_div`, `total_energy`, `total_momentum`, `from_binary` and
  `q64_product_fits`.
- Added: `kelvin-kdf/tests/lyapunov_golden.rs` (recorded values of `estimate`
  on a five-body system, both integrators, 20 shadow-step counts across the
  confidence thresholds and the early-return path, plus a configuration whose
  Lyapunov time is below one step); `kelvin-core/tests/mutation_q7.rs` (`sqrt`
  of a negative, `checked_mul` and `checked_div` at the `i128` boundary);
  `energy_momentum_tests` in `integrator.rs`; a binary round trip with non-zero
  neighbour bytes and a randomised/boundary `q64_product_fits` test in
  `config.rs`. The Lyapunov values are recorded from the current code, so they
  catch changes, not an error that was already there.
- Re-run on the touched functions (462 mutants): 34 survived, down from about
  140; a second run on `estimate` alone: 7. Judged irrelevant, one line each:
  - `sqrt` 132 `<` to `<=` (sqrt of 0 is 0 either way); 141, 143, 149, 152,
    160, 165, 168 `|` to `^` (the OR-ed bits are disjoint); 147, 163 `>` to
    `>=` (the trial value is at least 1, so the equal case cannot occur);
  - `Div` 354 and `Mul` 300 `<` to `<=` (sign of a zero operand: the result
    is 0 either way); 374, 380, 381, 392, 393 `|` to `^` (disjoint bits); 377,
    389 `>` to `>=` (divisor is non-zero); `checked_mul` 204 (same sign case);
  - `compute_accelerations` 59 and `total_energy` 187, `(i + 1)` to `(i * 1)`:
    a pair of a body with itself has zero separation and adds nothing;
  - `from_binary` 467 `<` to `<=`: a 4-byte input is rejected by a later check
    instead; only the message changes;
  - `estimate` 233 (`ratio > 1` at exactly 1 the Padé term is 0), 254
    (`time > 0` was excluded by the early return), 290 (average divergence is
    positive after the early return), 294 (`10 + x` equals 10 only when it
    makes no difference); 242 `x > 10` to `>=` and 257 `exponent > 0` to `>=`
    differ only for a ratio of exactly 10.0 or an exponent that rounds to
    exactly 0, which no input to the public API produces that I found;
  - `Drop` and `fmt` mutants were excluded: a `Drop` that zeroizes cannot be
    observed without unsafe code, and `fmt` text is not security relevant.
- Found: `Fixed`'s `subtle::ConstantTimeEq` (feature `subtle-ct`) did not
  compile, because `subtle` has no `ConstantTimeEq for i128`. It now compares
  the two 64-bit halves; `ct_eq_is_equality` tests it (run with
  `--features subtle-ct`). Nothing depended on the feature.
- Not done: `schedule.rs` and `extractor.rs` had no survivors outside the
  Kani modules and the `Drop` of `KeySchedule`; they were not re-run.

## Cleanup

- `kelvin-core/src/quantum.rs` and `kelvin-core/src/reference.rs` are
  placeholders exported from `lib.rs`; review before publishing an API.
- Done (2026-12-02, Q4): the 14 uncompiled `proofs/kani/*.rs` templates were
  each compiled into `kani_harnesses.rs` and every harness run alone
  (`cargo kani --harness`, Kani 0.68.0, 900 s limit, 53 harnesses). 27 passed
  and state a property of the code; they are now in `run-kani.sh` (76
  harnesses in all). All 27 passed again in the full 84-harness `--all` run of
  2026-12-04 (Q13); not mutation tested. The rest was deleted:
  - failed because the specification was wrong, not the code: the single-body
    "no change" harnesses (a lone body still drifts at its velocity), total
    energy of the two-body system, kinetic energy and momentum with a mass that
    can be zero or negative, `verify_pade_ln_bound` (pade rounds to 0 just above
    1) and `check_fixed_zero` (no `kani::proof` path);
  - 900 s timeout: `verify_acceleration_action_reaction`, `verify_mul_commutative`,
    `verify_div_inverse`, `verify_sqrt_inverse`, `verify_vec3_dot_equivalence`,
    `verify_vec3_dot_commutative` and three `verify_vec3_cross_*`;
  - vacuous: all of `orbital_state_proofs.rs` (asserts on constants), and the
    perturbation harness in `lyapunov_proofs.rs` (no symbolic input);
    `verify_lyapunov_division` there duplicated the integrated one;
  - stale API: `stability_proofs.rs`, `extraction_proofs.rs`; needs `sha3`,
    which `kelvin-core` does not have: `pipeline_proofs.rs`;
  - no harness at all or only a comment: `configuration_proofs.rs`,
    `keystream_proofs.rs`, `quantum_hardness.rs`; withdrawn C1 claim:
    `information_loss.rs` (the C1 harnesses are in `C1_verify_...rs`).
  The deleted files are in git history. Documentation counts updated to 73.
