# C4 for generated keys: one final statement (Q25, 2026-12-06)

Status: **conditional, not proved in general.** This file states exactly what
the CryptoVerif model `formal/cryptoverif/kelvin_extraction_keygen.ocv` gives,
and nothing beyond it. Sources: `keygen_entropy.md` (Q24), TODO.md items 2 and 7.

## Statement

Let K be the 256-bit OS seed behind `rand::thread_rng()` in one
`kelvin keygen` run, C = generate_config(K) the configuration (8 bodies,
standard/paranoid), Phi the rounded Verlet step, H = SHAKE256 with the header
`mkhdr(domain, nonce, step)`, f the key-schedule PRF. Instance A (nonce nA)
sets up at step tS: seedA = H(hdr(ORBITAL, nA, tS), Phi^tS(C)),
key1 = f(seedA, "key"), then streams blocks at steps t1, t2 with domain
STREAM; instance B (nonce nB) extracts seedB from the same C.

**Theorem (model, CryptoVerif 2.13).** Assume E1-E3, E5, K1-K3 below. For every
adversary that makes at most qH queries to H, runs in time `time`, and is
given nonce1, seed2, the block at t1, seedB and the float part R of the keygen
draw (not K), its advantage in distinguishing from uniform

- the keystream block at t2 is at most
  `6*qH/|core| + 2*Pprg(time_1)`;
- the first ChaCha20 key key1 is at most
  `2*Pf(time_2, 3) + 6*qH/|core| + 2*Pprg(time_1)`.

(CryptoVerif output lines `RESULT Proved secrecy of ksA2 ...` and
`... of key1 ...`, rerun 2026-12-06, "All queries proved". The model was not
changed since Q21, commit ca2b476; output identical to the recorded bounds.)

## Assumptions

- E1 SHAKE256 is a random oracle (ROM_hash_large_2 on (header, state)).
- E2 The header is an injective framing of (domain, nonce, step); the
  domains and nonces differ, the steps tS, t1, t2 differ.
- E3 Phi^t(C(u, w)) is a bijection of u with public inverse (U is copied
  verbatim into the bodies; Verlet step is exactly invertible, `Integrator.lean`).
- E5 The key schedule (HKDF-Expand with SHA3-512 for key and nonce,
  BLAKE3-with-prefix for the reseed) is one PRF f keyed by the seed with
  distinct labels (A1-A4 of `kelvin_key_schedule.ocv`; for BLAKE3 a
  random-oracle-style assumption on the keyed prefix, not a standard PRF
  theorem).
- K1 The OS RNG gives a uniform 256-bit K.
- K2 ChaCha12 keyed by K, for the 448 bytes keygen reads, is a PRG: its output
  (U, R) is indistinguishable from uniform over the field ranges.
- K3 as E3, stated per public float part.

## Terms

| Term | Meaning | Size |
|---|---|---|
| `Pf(time_2, 3)` | PRF advantage of the key schedule, 3 labelled queries (key, nonce, reseed) | assumed (E5), not measured |
| `6*qH/|core|` | guessing the integer part U among the qH oracle queries; the factor 6 is what CryptoVerif reports (one qH/|core| per hash call on a simulated state: the extraction, two stream blocks, and the second instance), I did not re-derive it by hand | `|core| >= 2^457.6` so `<= qH * 2^-455` |
| `Pprg(time_1)` | ChaCha12 as PRG of the 256-bit seed | `>= N/2^256` for N tried keys (key search); equal to that only if no attack beats key search (K2) |

`time_1`, `time_2` are the adversary time plus the model's own overhead (the
`RESULT time_1 = ...` lines in the output: qH^2 equality tests on headers
etc.); they are polynomial in qH.

## What it gives in bits

With the `Pprg` term at its key-search value and the other terms negligible:

- classical: advantage about `2*N*2^-256` for N <= qH + time: need `N ~ 2^255`
  tried keys for advantage near 1, i.e. 255-256 bits of work (also bounded
  by the `6*qH*2^-457.6` term, irrelevant: the seed is the limit).
- Grover: key search over 256 bits costs about `2^128` quantum evaluations
  (the model is classical: CryptoVerif has no quantum adversary, so this is
  the generic search estimate, not a theorem of the model). That is the
  128-bit post-quantum level the project claims for generated keys, only if
  there is no better attack on ChaCha12 or on the seed -> configuration map.
- refusals: if validation, the chaos check or monitoring accept a seed with
  probability alpha, every term is multiplied by at most 1/alpha. alpha is
  1.0 for validation in 10^6 seeds, not measured for the other two.

The configuration never carries more than 256 bits (`keygen_entropy.md`);
nothing here claims the 457-bit figure for the real RNG.

## What it does not cover

- the AEAD layer: key1 is shown to look uniform, not that ChaCha20-Poly1305
  (or Photon/Flare/Quantum modes) is secure with it; no IND-CPA/INT-CTXT
  theorem is claimed here
- side channels and timing (C5 is open; Q20 found no key-dependent branch,
  not constant time)
- the other modes (Photon, Flare, Quantum, ...): the model covers the
  extraction step and the ChaCha20 key schedule only
- more than two instances, more than two keystream steps, the unbounded chain
  (reseed beyond epoch 2: `kelvin_key_schedule_epoch2.ocv` covers epoch 2)
- the n-body step being invertible: Phi^t is a public bijection; the
  statement does not rely on one-wayness of the integration, and none is
  claimed (C1 "no loss per step"). All hardness is SHAKE256 plus the 256-bit seed
- configurations not made by `kelvin keygen` (hand-written, imported, other
  programs): no entropy bound; only the Q16 statement in terms of |config|
- the real rand crate's reseed after 64 KiB (keygen reads 448 bytes), the
  10-body "maximum" profile (|core| >= 2^527.5, same argument, not run
  separately)
- attacks outside the model: an adversary with a break of SHAKE256 as a RO,
  of ChaCha12, or the E5 assumption on BLAKE3

## Controls

- `kelvin_extraction_keygen_leak_key.ocv` (K also given to the adversary):
  neither query is proved, as it should be (rerun 2026-12-06).
- `kelvin_extraction_same_header.ocv` (identical framing): not proved
  (Q16), so the domain separation of E2 is needed.

## Checking text against output

Rerun 2026-12-06 in `kelvin-cryptoverif:latest`: `ksA2` `6 * qH / |core| + 2 *
Pprg(time_1)`; `key1` `2 * Pf(time_2, 3) + 6 * qH / |core| + 2 * Pprg(time_1)`.
Each term in the tables above is a term of those lines. The statement
introduces no term the output lacks.
