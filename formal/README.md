# Kelvin — formal models

Placeholder models used to smoke-test the toolchain in `docker/formal/`. They
are deliberately trivial.

| File | Tool | What it checks |
|------|------|----------------|
| `proverif/kelvin_smoke.pv` | ProVerif | a private key used only through a hash is not derivable |
| `proverif/kelvin_key_schedule.pv` | ProVerif | ProVerif version of `tamarin/kelvin_key_schedule.spthy`, unbounded sessions, reveals tied to the same session (expected 4 queries **true**, reachability **false** with a trace) |
| `proverif/kelvin_hybrid_keys.pv` | ProVerif | ProVerif version of `tamarin/kelvin_hybrid_keys.spthy` (expected 4 independence queries **true**; `AllExposed ⇒ Broken` **false**, with a trace that reveals the state; reachability **false**) |
| `tamarin/kelvin_smoke.spthy` | Tamarin | a generated key is never learned by the adversary |
| `tamarin/nonce_reuse.spthy` | Tamarin | reusing `(config, nonce)` leaks the message (expected **falsified**) |
| `tamarin/nonce_fresh.spthy` | Tamarin | fresh nonces keep the message secret (expected **verified**) |
| `tamarin/kelvin_key_schedule.spthy` | Tamarin | `KeySchedule::next_key`, three epochs: forward secrecy (a stolen seed never gives an earlier seed or key) and key/nonce domain separation with public nonces (expected **verified**, 5 lemmas) |
| `tamarin/kelvin_key_schedule_same_label.spthy` | Tamarin | control: one HKDF label for key and nonce (expected key lemmas **falsified**) |
| `tamarin/kelvin_hybrid_keys.spthy` | Tamarin | `HybridKeyPair::from_bodies`: breaking one of Curve25519, ML-KEM-768, ML-DSA-65, Ed25519 never gives another's private key; revealing the orbital state gives all four (expected **verified**, 6 lemmas) |
| `tamarin/kelvin_hybrid_keys_same_tag.spthy` | Tamarin | control: ML-KEM seed extracted with the Curve25519 tag (expected those two lemmas **falsified**) |
| `easycrypt/smoke.ec` | EasyCrypt | the prover and SMT backend run |

The two `nonce_*` models are a matched pair: the first demonstrates the
two-time-pad attack documented in `COMPLIANCE.md`, the second shows that nonce
freshness removes it (given the PRF assumption on `h`).

## Writing a real Kelvin model

These files are scaffolds. A meaningful model would need, at minimum:

1. an explicit handshake that establishes the orbital configuration (the secret
   input), because Kelvin is symmetric-only;
2. nonce generation and uniqueness, since `(config, nonce)` reuse is a two-time
   pad (see `COMPLIANCE.md` §3);
3. the domain-separation tags used by `kelvin-kdf/src/extractor.rs`;
4. an explicit leakage/compromise model for the orbital state.

Until that model exists, no protocol-level claim about Kelvin is proved.

## CryptoVerif (computational)

`formal/cryptoverif/*.ocv` model `KeySchedule::next_key` with HKDF and the
BLAKE3 reseed as one PRF keyed by the seed (labels key, nonce, reseed).
`kelvin_key_schedule.ocv` and `kelvin_key_schedule_epoch2.ocv` prove key
secrecy given the public nonce and the next seed; `..._same_label.ocv` is the
control and is not proved. Assumptions are listed in each file header and in
TODO.md item 7. This is the key schedule only, not the orbital extraction.

`kelvin_extraction.ocv` (+ `kelvin_extraction_seed.ocv`, control
`kelvin_extraction_same_header.ocv`) adds the SHAKE256 extraction of the
simulated orbital state (random oracle), the keystream blocks and a second
instance: the seed, the first key and a keystream block are secret up to
`8·qH/|config|` (+`2·Pf`), for a uniform configuration and a bijective
simulation `Φ^t`. The entropy of real configurations is not bounded, so C4
is still not proved (TODO.md items 2, 7).

`kelvin_extraction_keygen.ocv` (control `kelvin_extraction_keygen_leak_key.ocv`)
is the same game for configurations made by `kelvin keygen` (ChaCha12 keyed
by a 256-bit OS seed, modelled as a PRG): key 1 and a keystream block are
secret up to `2·Pf + 6·qH/|core| + 2·Pprg`, `|core| ≥ 2^457.6`. Generated
keys only, conditional on SHAKE256 as a random oracle and ChaCha12 as a PRG
(TODO.md item 7, Q21).
