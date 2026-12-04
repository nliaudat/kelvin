# Side-channel audit of the encrypt and decrypt paths (2026-11-29)

Source: `dev` at `82c2529`. Method: reading the code, plus one temporary test for
finding 1. **No timing measurement was made**, so nothing here shows that any
path is constant-time.

## Scope

Read: `kelvin/src/{authenticated,streaming,photon,prism,split,flare,quantum,encrypt,decrypt}.rs`,
`KelvinChaos::process_chunk` in `kelvin/src/lib.rs`,
`kelvin-stream/src/{chacha,aes_ctr}.rs` (the wrappers), the `Div`, `Mul` and
`sqrt` code in `kelvin-core/src/fixed_math.rs`, and
`kelvin-kdf/src/orbital_state.rs`.

Not covered: the code inside dependencies (RustCrypto, BLAKE3, `sha3-kmac`),
the compiled machine code, configuration parsing, `kelvin-cli`, `kelvin-ffi` and
`kelvin-pyo3`.

## Encrypt and decrypt paths

| Path | Observation |
|------|-------------|
| XOR loops (Photon, Prism, Split, Flare, Quantum, Chaos, streaming) | Branches and indices depend on lengths and counters, not on key or plaintext bytes |
| Authenticated chunks | Tag compared with `subtle::ConstantTimeEq` before decrypting; the early return on the version byte depends on received data only |
| `SecureDecryptor::finalize` | Tag compared with `ct_eq` after a length check; plaintext is released before verification, as documented |
| ChaCha20-Poly1305, AES-256-GCM | Delegated to the RustCrypto crates, not audited here |

No place in these paths was found that needs an additional `subtle` primitive.

## Findings

### 1. Flare scheme keys are not isolated from each other (fixed)

Not a side channel; found while reading. **Fixed on 2026-11-29**, after this
audit; the text below describes the code at `82c2529`.

`generate_fhe_key` produces keystream and then XORs it with a mask computed as
BLAKE3 of the constant domain separator, the scheme suffix and the length. The
mask contains **no secret**. For the same seed, stream position and length, the
keys of two schemes therefore differ by a publicly computable value:

```
key_ckks = key_bfv XOR mask(bfv, len) XOR mask(ckks, len)
```

A temporary test (not committed) recovered the CKKS and TFHE keys from the BFV
key alone, using two further `KelvinFlare` instances with the same seed to
produce the keys it compared against.

- Affected: instances created from the same seed that request keys for different
  schemes at the same position, for example one process per scheme.
- Not affected by this argument: successive calls on one instance, which use
  different stream positions. `test_fhe_key_scheme_isolation` only tests that
  case, so it passes.
- This contradicts the statement in `documentation/concept/usage.md` that the keys of
  different schemes are cryptographically isolated.
- By reading, not run: the mask hashes `len.to_le_bytes()` of a `usize`, which
  is 4 bytes on 32-bit targets and 8 on 64-bit ones, so `generate_fhe_key` would
  return different keys on the two.

**The fix:** `generate_fhe_key` now returns the BLAKE3 XOF output over a new
domain separator, the scheme, the length as `u64`, the current seed pool (never
output) and `len` bytes of keystream. This relies on BLAKE3 behaving as a
pseudorandom function; nothing about it is machine-checked. Tests cover the
cross-instance case and pin one output. The pinned output was run on a 64-bit
target only.

**All keys from `generate_fhe_key` changed.** Data protected with earlier keys
needs the earlier version, and those earlier keys remain related as described
above. `generate_secret_key` is unchanged.

### 2. Quantum (H) mode simulates in floating point

`KelvinQuantum` refreshes its seed from `kelvin_kdf::OrbitalState`, which holds
positions and velocities in `f64` and hashes their bytes into the new entropy.

- `SECURITY.md` assumption 4 (integer-only arithmetic) therefore does not cover
  this mode. Floating-point operation timing can depend on operand values on some
  processors.
- Whether every supported target produces bit-identical results here has not
  been checked in this audit.

### 3. Simulation

Unchanged from `THREAT_MODEL.md`: the integrator is not shown to be
constant-time, and a `verlet_step` timing variation (|t| ≈ 75 in one DudeCT
configuration) is on record. In Chaos (V2) mode the simulation runs between
keystream blocks. The periodic stability checks in that mode branch on
secret-derived values.
