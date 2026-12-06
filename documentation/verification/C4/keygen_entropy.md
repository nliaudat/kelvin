# C4: how much entropy a generated configuration really has (Q24, 2026-12-06)

Scope: configurations made by `kelvin keygen` (`kelvin-cli/src/keygen.rs`,
`generate_config`). Not user-supplied configurations (no bound at all).

## What the code does

`generate_config` calls `rand::thread_rng()` (rand 0.8: ChaCha12 keyed by a
32-byte seed from the OS RNG, reseeded after 64 KiB; keygen uses 448 bytes).
Everything else is a deterministic function of the words it draws (8 bodies,
56 `u64` words if no rejection loop repeats: sun mass 2 words, sun position
and velocity 6 x 2 words, each planet mass 2 words + 4 float words):

| Field | Draw | Values |
|---|---|---|
| sun mass | `i128` in `[-2^62, 2^62]` + `2^64` | `2^63 + 1` (the rejection loop never rejects) |
| sun position, 3 | `i128` in `[2^20, 2^30)` | `2^30 - 2^20` each |
| sun velocity, 3 | `i128` in `[2^10, 2^20)` | `2^20 - 2^10` each |
| planet mass, 7 | `i128` in `[2^30, 2^35)` | `31 * 2^30` each |
| planet angles, 4 per planet | `f64` (top 52 bits of one word), `acos`, `sin`, `cos`, `sqrt`, cast to `i128` after `* 2^64` | at most `2^52` each |

No clamping, rounding or softening is applied between the draw and
`OrbitalConfig::new` (it only validates). The extraction input at step t is
`Phi^t(config)`; `Phi` is an exactly invertible integer map (Lean
`Integrator.lean`, `verlet_reversal.rs`), so it neither adds nor removes
entropy.

## (a) Number of distinct configurations

At most `2^256`: the configuration is a function of the 256-bit seed (the
seed is the only randomness; reseeding does not occur in 448 bytes). The
integer fields alone could hold `|core| >= 2^457.6` (n = 8) and the float
fields up to `28 * 52` more bits; the seed caps all of it at 256.

## (b) Can two seeds give the same extraction input?

Where bits are dropped:
- the integer draws use a 128-bit word pair per field and keep about
  `log2(range)` bits (63, 30, 20, 34.95): the surplus low bits are discarded
  by design (widening multiply), and
- the float draws use 52 of 64 bits (the low 12 are discarded), and the
  `f64 -> Fixed` cast truncates.

Measured (tests in `kelvin-cli/src/keygen.rs`, release build):
- `distinct_seeds_give_distinct_extraction_inputs`: 10^6 seeds
  (`KELVIN_Q24_SEEDS=1000000`), 128-bit hash of all bodies: 1,000,000
  accepted by `OrbitalConfig::new` (0 rejected), 0 collisions.
  (Chaos check and monitoring were not run; their acceptance rate is not
  measured, as stated in the .ocv header.)
- `every_drawn_word_reaches_the_configuration`: replays the keygen code with
  one bit of one drawn word flipped. Bits 0-11 of every float word never
  matter (as expected); other bit flips leave the bodies unchanged in a
  word-dependent share of cases (the table is printed with `--nocapture`;
  the sun and planet integer words lose their low bits by design). I did
  not interpret the table word by word; it shows only that the discarded
  bits are the ones the draw code discards.

Reasoning: two seeds give equal configurations only if their 56 words agree on
all consequential bits, about `458 + (float bits)` bits, i.e. only if ChaCha12
(distinct keys) produced words that agree on that many bits. No such pair is
known and none was found in 10^6; for N seeds the generic birthday bound is
`N^2 * 2^-459`, negligible. So the map seed -> configuration is injective for
practical purposes and the entropy is not reduced below 256 by any step
of keygen.

## (c) Min-entropy of the extraction input

`H_min <= 256` bits, and `= 256 - log2(max seeds per configuration)`. Taking
one seed per configuration (no collision found, ChaCha12 collision-free on
the used prefix as an assumption), `H_min = 256` bits for generated keys,
before refusals: if validation, the chaos check or monitoring reject some
seeds with acceptance probability alpha, the distribution is conditioned and
the min-entropy is `256 - log2(1/alpha)` at worst (alpha: 1.0 for validation,
chaos/monitoring not measured). Not more than 256 bits is claimed. No Lean
statement was added: the only counting fact needed (a function of a b-bit
seed takes at most `2^b` values) is already `QuantumSearchSpace.lean`.

Consequence for C4 (see the CryptoVerif model `kelvin_extraction_keygen.ocv`):
brute force over the seed costs `2^256` classically, `2^128` with Grover; this
is the `2^-256` term (`Pprg`).
