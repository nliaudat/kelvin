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
| 3 | C5 — Side-channel hardening | **Open** | Encrypt/decrypt paths read for secret-dependent branches ([audit](documentation/security/side_channel_audit_2026-11-29.md)). dudect fixed-vs-random-key measurement, 2 runs × 10^5 measurements per path, pinned to logical CPUs 4–7, nothing else running ([results](documentation/verification/evidence/constant_time_2026-12-04.md)): ChaCha20-Poly1305, Quantum and Photon decrypt \|t\| ≤ 2.75 in both runs; Photon encrypt inconclusive (t = 5.74, then 2.90); at 10^6 (Q20) the plain harness gives \|t\| 12–27 but a null control and a warmed-up encrypt do not (harness effect, one run of `_warm` at 5.1). Not proved constant-time (item 3). |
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

84 harnesses (69 in `kelvin-core`, 12 in `kelvin-kdf`, 3 in `kelvin`), listed
in `docker/run-kani.sh` (`--list`). Latest full run (Q13, 2026-12-04,
`a25a1b3`, Kani 0.68.0): 84 of 84 SUCCESSFUL in one `--all` run, 70 min
([record](proofs/kani/RESULTS_2026-12-04.md)). Harness list by file, the run
history and the 2026-12-02 name-collision fix:
[Kani work log](documentation/verification/kani_results.md#work-log-from-todomd).
Cross-target builds and known-answer tests (x86_64, aarch64, riscv64, wasm32,
s390x, i686) and the `target-cpu=native` decision (Q12): [code verification
work log](documentation/verification/code_verification.md#work-log-from-todomd).

These check arithmetic, scheduling, framing and loop invariants. They do
**not** establish the C1 entropy bounds, the C2 spectrum, the C3 quantum lower
bound, the C4 advantage bound, constant-time execution, or a long period in the
real simulator.

## Open work

### 1. C2 — Lyapunov spectrum
**Status: Open.** The `ln` estimate is proved never to exceed `ln`
(`LyapunovLn.lean` + `LnBound.lean`, Q15, `exp` as the limit of its Taylor
partial sums); `ln_estimate` matches the Lean model bit for bit on 100,574+
ratios (test); the `ln(10)` constant was fixed to its floor (2026-12-02). Open:
the Lyapunov spectrum itself (the rest of C2); the Rust code is tied to the
model by test, not proof; no upper bound on `ln - Padé`; or state the
discrete-vs-continuous bound as an assumption. Full log:
[C2 work log](documentation/verification/C2/readme.md#work-log-from-todomd).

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
- 2026-12-04 (Q21): generated keys. `kelvin keygen` draws the whole
  configuration from `rand::thread_rng()` = ChaCha12 keyed by one 256-bit
  OS-RNG seed, so its min-entropy is at most 256 bits. New CryptoVerif model
  `formal/cryptoverif/kelvin_extraction_keygen.ocv` (item 7): for a
  configuration made by `kelvin keygen`, key 1 and a keystream block are
  secret up to `2·Pf + 6·qH/|core| + 2·Pprg(t)`, with `|core| ≥ 2^457.6`
  (8 bodies) and `Pprg` the ChaCha12 PRG advantage; key search alone gives
  `Pprg(t) ≥ N/2^256` for N tried keys, and the bound is about
  `2·Pf + 2·N·2^-256` only if no attack on ChaCha12 beats key search (about
  2^128 for Grover). Conditional on SHAKE256 as a random oracle, the
  key-schedule PRF and ChaCha12 as a PRG. Covers generated keys only:
  a hand-written or user-supplied configuration has no entropy bound and
  only the Q16 statement in terms of `|config|` applies. C4 stays
  "conditional, not proved in general".
- 2026-12-06 (Q24): entropy of what keygen really produces, details in
  `documentation/verification/C4/keygen_entropy.md`. (a) at most 2^256
  configurations (one 256-bit seed; 56 words for 8 bodies). (b) 10^6 seeds:
  0 collisions, 0 rejected by validation (chaos check not run); the steps
  that drop bits are the discarded low bits of the integer and float draws,
  none that merges seeds. (c) `H_min` = 256 bits for generated keys (assuming
  ChaCha12 maps distinct seeds to distinct configurations, none found),
  minus `log2(1/alpha)` for refusals (alpha for chaos/monitoring not measured).
  Never more than 256 bits. Reading: the per-word bit-flip table was printed
  but not analysed word by word. `generate_config` now delegates to
  `generate_config_with(rng, ..)` (no behaviour change) so tests can seed it.
- 2026-12-06 (Q25): `documentation/verification/C4/final_statement.md`: one statement for generated
  keys with assumptions, each term of the bound (`2*Pf + 6*qH/|core| + 2*Pprg` for key1; without Pf for the
  keystream block), bits (key search 2^256 classical, about 2^128 Grover, generic estimate, model is classical),
  and non-coverage. CryptoVerif rerun in `kelvin-cryptoverif` (models unchanged): both queries proved, leak-key
  control not proved; text matches the output term by term. Reading taken: no model change was needed, so no
  new proof. The factor 6 is as reported by CryptoVerif, not re-derived. SECURITY.md model note extended (it
  omitted the generated-keys result); README already consistent. C4 stays conditional, not proved in general.

### 3. C5 — Side-channel hardening
**Status: Open.** Audit by reading of the encrypt/decrypt paths (2026-11-29):
no place found that needs an extra `subtle` primitive. dudect fixed-vs-random
key (Q6, 2 runs x 10^5, pinned, quiet machine): ChaCha20-Poly1305, Quantum and
Photon decrypt |t| <= 2.75 in both runs; Photon encrypt inconclusive (t 5.74,
then 2.90). Q20 (2026-12-06, 10^6 measurements, one core, 3 runs): plain Photon
encrypt harness |t| 11.9 / 27.1 / 12.3, but a null control (random vs random)
gives 2.31, decrypt 2.46, and encrypt with the same untimed warm-up as decrypt
gives +5.14 / −2.08 / +2.10: the large t is a harness warm-up effect (inference
from one control), no key-dependent branch found in the code, no code change.
Not claimed constant time. Open: AES-GCM, Prism/Split/Flare/Chaos/
streaming; failing tag checks; ctgrind on the machine code; dependencies,
parsing, CLI and bindings. Full log:
[constant-time report](documentation/verification/evidence/constant_time_2026-12-04.md#work-log-from-todomd)
(the NIST SP 800-90B entry filed here is in the same log).

### 4. C1 — Entropy accounting
**Status: Partial (state level settled: no loss).** A Verlet step loses
nothing on the full state: `Integrator.lean` proves the rounded step exactly
invertible and `verlet_reversal.rs` confirms it on the Rust step. One `Div` or
`Mul` has its collisions characterised and its min-entropy loss bounded above
(`RoundingLoss.lean`); the claims "at least 1 bit per division" and "uniform
`dist_cubed`" are withdrawn with the figures built on them. Open: the loss at
the extraction (the only place information can be lost) is not accounted for;
a lower bound on loss is not claimed. Full log:
[C1 work log](documentation/verification/C1/readme.md#work-log-from-todomd).

### 5. C3 — Quantum reduction
**Status: Open (stated precisely; `Ω(2^960)` withdrawn for generated keys).**
Q17 restated C3 as a conditional quantum query bound in the random-oracle
model over the `<= 2^256` seeds `keygen` samples: `Θ(2^128)`. Lean
`QuantumSearchSpace.lean` proves the counting and exponent arithmetic. Open:
the bound itself (BBBV/Zalka, literature), SHAKE256 as a random oracle, `t`
small, the step to a distinguishing advantage (C4). Side finding not fixed:
`documentation/concept/keyspace_analysis.md` counts 128 bits per `f64` angle
pair (at most 53). Full log:
[C3 work log](documentation/verification/C3/readme.md#work-log-from-todomd).

### 6. C6 — Periodicity detection
**Status: Partial.** `FloydCorrectness.lean` proves `find_cycle` (transcribed)
sound and complete; Kani checks the Rust code for every step map on 6 states.
Observation, not proof: no period within 10^7 steps on four 3-body
configurations (2026-12-02). Open: a period bound for the real simulation.
Full log:
[period observation](documentation/verification/evidence/period_observed_2026-12-02.md#work-log-from-todomd).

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
- Done (2026-12-04, Q21): extraction for GENERATED keys,
  `formal/cryptoverif/kelvin_extraction_keygen.ocv` (control
  `kelvin_extraction_keygen_leak_key.ocv`). CryptoVerif 2.13, about 3 s each.
  (1) What keygen does (`kelvin-cli/src/keygen.rs`, `generate_config`;
  rand 0.8.8, rand_chacha 0.3.1): `rand::thread_rng()` is
  `ReseedingRng<ChaCha12Core, OsRng>`, ChaCha12 keyed by a 32-byte seed read
  from the OS RNG at the thread's first use (stream 0, counter 0, reseed after
  64 KiB). The `kelvin keygen` process uses it only for the configuration and
  draws about 56 u64 words (448 bytes) for 8 bodies, so the configuration is a
  public deterministic function of one 256-bit key K. (The encrypt command's
  nonce comes from a fresh thread_rng in another process.) From K, in order:
  the integer fields U, copied verbatim into `OrbitalConfig.bodies`: sun mass
  uniform in [3·2^62, 5·2^62] (2^63+1 values; its rejection loop never
  rejects, the range equals the bounds), sun position 3 × [2^20, 2^30), sun
  velocity 3 × [2^10, 2^20), each planet mass [2^30, 2^35) (31·2^30 values);
  and the float fields R: per planet theta, phi, v_theta, v_phi as f64 (52
  random bits each), turned into positions and velocities with
  sin/cos/acos/sqrt and cast to Fixed. `OrbitalConfig::new` stores the bodies
  unchanged and only validates; `Kelvin::new` may refuse (chaos check,
  monitoring). In an ideal-RNG world U has
  `|core| = (2^63+1)(2^30-2^20)^3(2^20-2^10)^3(31·2^30)^(n-1)`, i.e. 457.67
  bits for n = 8 (standard, paranoid) and 527.58 for n = 10 (maximum); with
  the real RNG the configuration has at most 256 bits of min-entropy.
  (2) Model: K uniform 256-bit (K1); ChaCha12 as used by keygen is a PRG,
  (U, R) indistinguishable from uniform with advantage `Pprg(time)` (K2,
  stated as an `equiv`, the library has no PRG macro); for each public step
  t and float part w, u ↦ Φ^t(config(u, w)) is a bijection with public
  inverse (K3, replaces E4: U is copied verbatim and the Verlet step is
  exactly invertible); R is GIVEN to the adversary (stronger than real);
  E1, E2, E3, E5, E6 as in Q16. Same game as `kelvin_extraction.ocv`.
  Results: "All queries proved".
  `secret key1`: `≤ 2·Pf(time_2, 3) + 6·qH/|core| + 2·Pprg(time_1)`;
  `secret ksA2` (given the block at t1): `≤ 6·qH/|core| + 2·Pprg(time_1)`.
  Control (K also given to the adversary): neither query proved, as it
  should be. Reading: `6·qH/|core| ≤ qH·2^-455`; the term that matters is
  `Pprg`. Key search gives `Pprg(t) ≥ N/2^256` for N tried keys (each checked
  with one SHAKE256 query), so the bound is about `2·Pf + 2·N·2^-256` (Grover:
  about 2^128 quantum work) only under the assumption that no attack on
  ChaCha12 beats key search. Refusals by validation, the chaos check or
  monitoring condition the distribution: if a key is accepted with
  probability alpha, every term is multiplied by at most 1/alpha; alpha is
  not measured.
  (3) Scope: generated keys only. A configuration written by hand, by another
  program or by a user has no entropy bound; for it only the Q16 statement in
  terms of `|config|` holds. Everything is conditional on SHAKE256 as a
  random oracle, the key-schedule PRF (A1-A4) and ChaCha12 as a PRG. Not
  covered, as in Q16: more than two instances or two keystream steps, the
  unbounded chain, ChaCha20/AEAD, side channels, Euler. C4 stays
  "conditional, not proved in general".
  Reading taken (no questions asked): "the 2^-256 term" = the PRG/key-search
  term of the 256-bit keygen seed; it appears as `Pprg`, not as a literal
  `2^-256`, because CryptoVerif cannot state that ChaCha12 has no shortcut.
  Q20 was the first open task but must run alone while S1 was on Q19, so S2
  took Q21.
- Remaining: a protocol model if a handshake is added.

### 8. Dependency advisories — resolved
- `pyo3` bumped to 0.29.3 (`kelvin-pyo3`); `ml-dsa 0.0.4` removed as an unused
  direct dependency of `kelvin-cli` (`kelvin-kdf` already used 0.1.2).
- `kelvin-ffi` uses the maintained `pastey` instead of `paste`.
- `cargo audit`: 0 vulnerabilities. `cargo deny check`: advisories, bans,
  licences and sources all ok.
- The remaining unmaintained dependencies are bench/test-only and are listed
  with justification in `deny.toml`.
- 2026-12-04 (Q19): RUSTSEC-2026-0620 (`curve25519-dalek` 4.1.3, AVX-512
  backend) fixed by upgrade: `ed25519-dalek` 3.0.0 and `x25519-dalek` 3.0.0 are
  released on `curve25519-dalek ^5`, so `kelvin-kdf` and `comparative_bench`
  now resolve `curve25519-dalek` 5.1.0 (no 4.x left in `Cargo.lock`). Ed25519
  calls in `asymmetric.rs` use the `signature` v3 traits re-exported by
  `ed25519-dalek`; Kelvin's adapters keep `signature` 2.2 (public API
  unchanged). New known-answer tests (RFC 8032 TEST 1, RFC 7748 6.1, wide
  scalar reduction) pin the primitives key derivation uses. RUSTSEC-2021-0145
  (`atty`, bench only) added to the `deny.toml` ignore list. Reading taken: since the
  upgrade exists, no ignore entry and no backend-cfg check for 0620 were added.
  Results with dates in COMPLIANCE.md section 6: `cargo audit` 0
  vulnerabilities (5 allowed warnings), `cargo deny check` all four ok,
  Miri on `kelvin-core --lib` (2026-12-06): 72 passed, 0 failed, no UB.

### 9. Force factor overflow in close encounters
**Status: Fixed (Q11, 2026-12-04).** `G / dist_cubed` and then the `i128`
acceleration sum could overflow (close pairs; a far pair whose `dist_cubed`
wrapped). `compute_accelerations` now gives far pairs no force (stated
cut-off) and uses a divisor that keeps each pair below `2^(127-k)`, so every
partial sum fits; outputs are identical wherever the former code fitted
(45,000 configurations). Lean `floor_mul_fits`, `accel_component_fits`; Kani
narrow harnesses (Q8, Q11), all passing in the Q13 run. Three long jobs were
stopped by the user without a verdict (full-width Kani floor harness,
`verify_sum_floor_root`, old CryptoVerif run); the Lean theorems cover the
first two. Q27 (2026-12-06): a full-width Kani harness for `mul_mag`
(`verify_mul_mag_matches_reference_full_width`, all `u128` pairs against an
independent 32-bit-limb reference, unwind 9) was run alone for 2 h and gave no
verdict (timeout, exit 124), so it is kept in the source, unlisted and not
claimed; no Lean proof was attempted. Open: full-width `mul_mag` not
Kani-checked (200,000-pair random test plus the narrow harness only);
signed `Fixed::mul` = `mulMag` and the far-pair detection are by reading/test;
assembly of other targets not inspected. Full log:
[accel_overflow.md](documentation/verification/accel_overflow.md#work-log-from-todomd).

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
**Status: settled — the integrator is invertible, not one-way.** Lean
(`unstepR_stepR`, `stepR_time_reversal`) and `verlet_reversal.rs` (exact
inverse; velocity flip at N = 10^4 and 10^6) for Verlet; Euler inverts by
fixed-point iteration (occasionally many-to-one); positions-only snapshots
pin the state down after a few thousand. One-wayness has to come from the
extraction. Open: run the positions-only attack against the actual keystream
extraction output; try a backtracking Euler inverse at collision points.
Full log:
[integrator_reversibility.md](documentation/verification/integrator_reversibility.md#work-log-from-todomd).

**Positioning pass (Q23, S4, 2026-12-06).** All docs now say the same thing:
Kelvin is a KDF with a sequential work factor on top of SHAKE256, 128-bit
post-quantum; the n-body simulation is a cost parameter; the integrator is
invertible, not one-way; C1–C6 are conjectures or observations. Text and doc
comments only, no behaviour change. Changed:
- README: title/tagline/intro; "quantum-resistant keystream" -> SHAKE256
  keystream under the RO assumption; chaos listed as an observation that adds
  no security; C1–C6 "conjectures or observations".
- SECURITY.md assumption 2: entropy comes from the configuration (the
  simulation is a bijection), Lyapunov check does not raise min-entropy.
- THREAT_MODEL §4 "hardness type" = sequential work factor, not memory-hard;
  §5.1 generated keys searchable in <= 2^256 (2^128 Grover), the simulation
  is a constant multiplier; §5.2 integrator not one-way; §5.4 removed "no
  known quantum algorithm for simulating chaotic n-body" (quantum cost of the
  simulation not studied, nothing claimed).
- documentation/concept/*: Euler_vs_Verlet ("instability = entropy" -> faster
  divergence, no entropy), Kelvin_Stream_Cipher_Study, homomorphic_cryptosystem
  ("orbital entropy" -> SHAKE256 of config), mode_flowcharts, proof_of_concept,
  seed_extraction, usage: OTP / entropy / one-way wording qualified.
- documentation/security/*: quantum_analysis (no quantum-shortcut claim for the
  simulation), security_assumptions (assumption 1 renamed "N-body work factor",
  one-way statement withdrawn), stream_cipher_security ("computationally
  indistinguishable" now always under the SHAKE256 PRF/RO + secret config
  assumption; pillar 1 = work factor, not irreversibility; pillar 4 no claim
  from the simulation).
- documentation/patent/patent_review_1..3: dated records kept as written, with
  a banner withdrawing the "n-body as one-way function", "chaotic entropy" and
  OTP framing; note under invention #5. contribution_analysis.md and
  COMPLIANCE.md already matched (no change).
- Crate docs: kelvin/src/lib.rs (was "Quantum-Resistant One-Time Pad
  Cryptosystem"; now KDF + work factor, computational stream cipher, not OTP),
  kelvin-core/src/lib.rs (simulation = cost parameter, invertible); CLI about
  text and mode help (V3 not an OTP; H "per-step reseed from the orbital
  state"); kelvin and kelvin-core Cargo.toml descriptions.
Reading taken: historical patent reviews were annotated, not rewritten, since
they record what was assessed on their dates. cargo check, clippy -D warnings,
check_docs.py pass.

### 13. Fuzzing and mutation testing (2026-12-02)
**Status: done (2026-12-02).** Four libFuzzer targets, 2 h each: no crash in
`kelvin-core`/`kelvin-kdf` (4 crashes, all defects of the f64 reference model,
fixed). cargo-mutants: `kelvin-core` no survivors; 118 left in `kelvin-kdf`,
mostly Lyapunov/energy diagnostics outside the keystream. Bugs found and fixed:
`Fixed::checked_mul`/`checked_div`. Open: `OrbitalState::chaotic_default()` is
unbound at step 0 (not changed). Q3 (older kdf Kani harnesses) and Q18
(Clippy on the fuzz crate) are logged there too. Full log:
[fuzz and mutation report](documentation/verification/evidence/fuzz_mutation_2026-12-02.md#work-log-from-todomd).

### 14. Mutation testing, second pass (Q7)
**Status: done (2026-12-03).** cargo-mutants on the six security-relevant
files: survivors on the touched functions 140 -> 34, each judged equivalent
(list in the log). Found and fixed: `subtle-ct` `ct_eq` did not compile.
Q27 (2026-12-06, cargo-mutants 27.1.0, `-p kelvin-kdf --features
kelvin-kdf/serde -f schedule.rs -f extractor.rs`): 122 mutants, 49 caught, 71
missed, 2 unviable. 70 of the 71 are inside `#[cfg(kani)]` modules
(`kani_proofs`, `kani_framing`) that `cargo test` never compiles; Kani checks
them. The one outside is `Drop for KeySchedule::drop` -> `()`: the body moved
to `KeySchedule::wipe`, which a new test (`wipe_clears_seed_and_counters`)
checks; that `drop` calls it cannot be observed in safe code (the crate forbids
`unsafe`), so this mutant still survives (judged: one-line delegation).
Full test runs to the end (Q27, `cargo test --workspace`, Windows host):
release 547 passed / 0 failed / 16 ignored (before the new test), debug 548
passed / 0 failed / 16 ignored; `clippy --workspace --all-targets -D warnings`
clean. Full log:
[fuzz and mutation report](documentation/verification/evidence/fuzz_mutation_2026-12-02.md#work-log-from-todomd).

## Cleanup

- `kelvin-core/src/quantum.rs` and `kelvin-core/src/reference.rs` are
  placeholders exported from `lib.rs`; review before publishing an API.
- Done (2026-12-02, Q4): the 14 uncompiled `proofs/kani/*.rs` templates were
  compiled and run; 27 harnesses kept (in `run-kani.sh`), the rest deleted with
  reasons ([Kani work log](documentation/verification/kani_results.md#work-log-from-todomd)).
- Done (2026-12-04, Q22): the paired `proofs/kani/C<n>_*.rs` / `verify_*.rs`
  files hold different harnesses (no file duplicates another); the header of
  `kelvin-core/src/kani_harnesses.rs` lists which harness is in which file.
  Count unchanged (84).
- Done (2026-12-04, Q22): TODO.md split from 996 lines. Items 1, 3, 4, 5, 6, 9,
  12, 13, 14, the Kani details and the Q4 cleanup log moved verbatim (checked
  line by line: nothing dropped) to the `## Work log (from TODO.md)` section of
  the matching file: `documentation/verification/C1`, `C2`, `C3` readmes,
  `kani_results.md`, `code_verification.md`, `evidence/constant_time_2026-12-04.md`,
  `evidence/period_observed_2026-12-02.md`, and three new files,
  `verification/accel_overflow.md`, `verification/integrator_reversibility.md`,
  `evidence/fuzz_mutation_2026-12-02.md`. Reading taken: items 2, 7 and 8 stay
  as they were, because S2 (Q21: items 2, 7) and S1 (Q19: item 8) were editing
  them at the same time; move them once those tasks are done. `deny.toml`:
  "All four" (the list has three) is now "Each of these".
