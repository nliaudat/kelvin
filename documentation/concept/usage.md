# Kelvin Usage Guide

Kelvin is a **key derivation function with a sequential work factor on top of SHAKE256** (128-bit post-quantum), with stream-cipher modes. The work factor is an n-body orbital simulation; it is a cost parameter, not a security argument (the integrator is invertible, not one-way). This guide covers how to use the CLI tool and how to integrate the library into your Rust projects.


---

## 1. Getting Started

### Prerequisites
- [Rust](https://rustup.rs/) (1.80 or later; `kelvin-kdf` declares `rust-version = "1.80"`)
- Git

### Build the CLI
```bash
git clone https://github.com/nliaudat/kelvin
cd kelvin
cargo build --release -p kelvin-cli
```
The binary will be located at `target/release/kelvin`.

---

## 2. CLI Usage

### Generate an Orbital Configuration
The configuration is your **Shared Secret**. It contains the planetary parameters and simulation settings.

```bash
# Security Levels: standard, paranoid, maximum
kelvin keygen --level standard --output my_secret.json
```

### Encrypt a File
The default mode (`--mode secure`, V1) derives a key from the orbital simulation and encrypts with ChaCha20-Poly1305 (AEAD). The `chaos`, `photon` and `quantum` modes instead XOR the data with a keystream derived from SHAKE256 (see *Authenticated Encryption* below).


```bash
# Default: Verlet integration (symplectic, energy-conserving)
kelvin encrypt --config my_secret.json --input database.tar --output database.tar.enc

# Euler integration: numerically unstable, faster chaos amplification
kelvin encrypt --config my_secret.json --input database.tar --output database.tar.enc --euler
```

### Decrypt a File
Decryption is the exact inverse of encryption, using the same **Orbital Keystream**. The same config and integration method must be used. `encrypt` without `--nonce` prints a fresh session nonce, and `decrypt` requires it (add `--nonce <hex>` to the commands below; see *Session Nonces*).

```bash
# Default: Verlet integration (symplectic, energy-conserving)
kelvin decrypt --config my_secret.json --input database.tar.enc --output database_restored.tar

# Euler integration (must match encryption)
kelvin decrypt --config my_secret.json --input database.tar.enc --output database_restored.tar --euler
```

### Identity (Asymmetric Keys)
Kelvin derives multiple Post-Quantum (PQ) and classical asymmetric identities from the orbital state. ML-DSA-65 / ML-KEM-768 give post-quantum identification of peers; the simulation adds no post-quantum strength of its own.

```bash
# Default: Show ML-DSA-65 (Post-Quantum Signature Identity)
kelvin identify --config my_secret.json

# Show all identities (ML-DSA-65, ML-KEM-768, and Curve25519)
kelvin identify --config my_secret.json --all

# Show specific identities
kelvin identify --config my_secret.json --ecc --kem
```

### Authenticated Encryption (`--auth`, on by default)
V2 (Chaos), V3 (Photon), and H (Quantum) modes are pure XOR stream ciphers with no built-in authentication. The CLI therefore appends a version byte plus a 32-byte KMAC128 tag (NIST SP 800-185; 33 bytes in total) to the ciphertext by default, defeating malleability. Pass `--no-auth` to opt out.

Each tag also covers the chunk's position and marks the final chunk, so a
ciphertext with reordered, repeated or missing chunks is rejected. This is
format version 2: files written with version 1 must be decrypted with an older
build and encrypted again.

In every mode, `secure` included, the CLI writes to a temporary file and renames
it into place only on success. A failed decryption leaves no output, and
`--output` may not be the `--input` file. A `secure` file always ends with a
short (possibly empty) chunk; a `secure` file written by an older build whose
plaintext length was an exact multiple of the chunk size lacks it and is
reported as truncated. With `--no-auth` there is no integrity check at all.

```bash
# Chaos mode (authenticated by default)
kelvin encrypt --mode chaos --config my_secret.json --input file.txt --output file.enc --nonce 01
kelvin decrypt --mode chaos --config my_secret.json --input file.enc --output file.txt --nonce 01

# Photon and quantum modes work the same way
kelvin encrypt --mode photon  --config my_secret.json --input file.txt --output file.enc --nonce 01
kelvin encrypt --mode quantum --config my_secret.json --input file.txt --output file.enc --nonce 01
```

> **Note:** `secure` mode (V1 ChaCha20-Poly1305 AEAD) is always authenticated and ignores `--auth` / `--no-auth`.

### Session Nonces (`--nonce`)

Deploying one config in two instances with the same nonce reuses keystream
(two-time pad, see `COMPLIANCE.md` §3). The CLI makes the safe path default:
`encrypt` without `--nonce` generates a fresh 16-byte nonce, prints it, and
you pass it back at decrypt time (which requires `--nonce` and never
guesses). The nonce is public — transport it alongside the config, like a
salt.

```bash
# No flag: fresh nonce generated and printed
kelvin encrypt --config my_secret.json --input a.txt --output a.enc
# Generated session nonce: 9f2c… (store it)

kelvin decrypt --config my_secret.json --input a.enc --output a.txt --nonce 9f2c…

# Explicit nonces also work (e.g. for scripted deployments)
kelvin encrypt --config my_secret.json --input b.txt --output b.enc --nonce 02
```

Pass `--nonce=` explicitly for pre-nonce legacy files (same keystream as
before nonces existed). Reusing a config *with the same nonce* still reuses
keystream — never do that.

### Analyze Configuration Quality
Verify that a configuration has sufficient chaos and sensitivity to initial conditions.
```bash
kelvin analyze --config my_secret.json
```
This performs a bit-flip on the Sun mass and measures the **Avalanche Effect** on the resulting Curve25519 identity.

---

## 3. Rust API Usage

Add `kelvin` to your `Cargo.toml`:
```toml
[dependencies]
kelvin = { git = "https://github.com/nliaudat/kelvin", features = ["serde"] }
```

### Integration Method: Euler vs Verlet

Kelvin supports two integration methods for the orbital simulation:

| Method | CLI Flag | Property | Best For |
|--------|----------|----------|----------|
| **Verlet** (default) | *(none)* | Symplectic, energy-conserving, physically realistic | Standard encryption, backward compatibility |
| **Euler** | `--euler` | 1st-order, numerically unstable, faster chaos amplification | Maximum entropy per step, shorter Lyapunov time |

Euler's numerical instability amplifies chaos ~10x faster than Verlet, producing more entropy per CPU cycle. See [`Euler_vs_Verlet.md`](Euler_vs_Verlet.md) for the full theoretical analysis.

### Basic Encryption/Decryption
```rust
use kelvin::{IntegrationMethod, Kelvin, OrbitalConfig};
use std::fs;

fn main() -> anyhow::Result<()> {
    // 1. Load configuration
    let config_json = fs::read_to_string("my_secret.json")?;
    let config = OrbitalConfig::from_json(&config_json)?;

    // 2. Initialize Kelvin with a unique session nonce (runs Lyapunov
    //    estimation and initial simulation)
    let nonce = b"deployment-01";
    let mut k = Kelvin::new_with_nonce(config.clone(), nonce)?;

    // 3. Encrypt data in-place (V1 is AEAD: reserve 16 bytes for the tag)
    let mut data = b"Hello Kelvin Chaos!".to_vec();
    data.extend_from_slice(&[0u8; 16]);
    k.encrypt(&mut data)?;

    println!("Encrypted: {:02x?}", data);

    // 4. Decrypt (requires a new instance with the SAME config + nonce;
    //    tag occupies the last 16 bytes and is verified, not returned)
    let mut k2 = Kelvin::new_with_nonce(config, nonce)?;
    k2.decrypt(&mut data)?;

    assert_eq!(&data[..data.len() - 16], b"Hello Kelvin Chaos!");
    Ok(())
}
```

### Using Euler Integration

To use Euler integration instead of the default Verlet, pass `IntegrationMethod::Euler` to the constructor:

```rust
use kelvin::{IntegrationMethod, Kelvin, OrbitalConfig};

let config = OrbitalConfig::from_json(&config_json)?;

// Euler integration: numerically unstable, faster chaos amplification
let mut k = Kelvin::new_with_method(config, IntegrationMethod::Euler)?;

// Encrypt/decrypt works identically
let mut data = b"Hello Kelvin Chaos!".to_vec();
k.encrypt(&mut data)?;
```

The same applies to `KelvinStreaming`:

```rust
use kelvin::{IntegrationMethod, KelvinStreaming, OrbitalConfig};

let config = OrbitalConfig::from_json(&config_json)?;

// V2 streaming with Euler integration
let mut ks = KelvinStreaming::new_with_method(config, 1024 * 1024, IntegrationMethod::Euler)?;
ks.encrypt(&mut data)?;
```

### Authenticated Encryption (V2/V3/H + KMAC128)

For modes that lack built-in authentication (Chaos, Photon, Quantum), wrap the engine in its authenticated variant to append a KMAC128 tag (32-byte tag plus a 1-byte format version; NIST SP 800-185):

```rust
use kelvin::{
    KelvinPhotonAuthenticated, KelvinStreamingAuthenticated,
    KelvinQuantumAuthenticated, OrbitalConfig, AUTH_OVERHEAD,
};

// V2 Chaos + KMAC128
let config = OrbitalConfig::from_json(&config_json)?;
let mut ks = KelvinStreamingAuthenticated::new(config, 1024 * 1024)?;
let mut data = b"Hello authenticated streaming!".to_vec();
data.resize(data.len() + AUTH_OVERHEAD, 0); // room for version byte + tag
ks.encrypt_final(&mut data)?; // the only (and therefore last) chunk

// V3 Photon + KMAC128
let (seed, _bodies) = kelvin::simulate_and_extract_seed_with_method(
    &config, kelvin::IntegrationMethod::Verlet
)?;
let mut photon = KelvinPhotonAuthenticated::new(seed, 100_000);
let mut data = b"Hello authenticated photon!".to_vec();
data.resize(data.len() + AUTH_OVERHEAD, 0);
photon.encrypt_final(&mut data)?;

// H Quantum + KMAC128 (authenticated Quantum exposes only
// new(seed, max_reseeds); bare KelvinQuantum has with_config with
// QUANTUM_DEFAULT_ORBITAL_STEPS = 1,000 and
// QUANTUM_DEFAULT_RESEED_INTERVAL = 64 MiB defaults)
let mut quantum = KelvinQuantumAuthenticated::new(seed, 100_000);
let mut data = b"Hello authenticated quantum!".to_vec();
data.resize(data.len() + AUTH_OVERHEAD, 0);
quantum.encrypt_final(&mut data)?;
```

> **Important:** The authenticated wrappers append a version byte and a 32-byte KMAC128 tag (`AUTH_OVERHEAD` = 33 bytes) to the ciphertext. During decryption, the tag is verified in constant time using `subtle::ConstantTimeEq`. If the tag is missing or tampered, decryption returns an error.
>
> For a stream of several chunks, call `encrypt` / `decrypt` for every chunk but
> the last, and `encrypt_final` / `decrypt_final` for the last one. The receiver
> must treat input that ends before a successful `decrypt_final` as truncated.
> Use separate instances to encrypt and to decrypt.

### Accessing Asymmetric Keys
```rust
let kp = k.asymmetric_keypair();
// Classical
println!("Curve25519: {:x?}", kp.curve_public.as_bytes());
// Post-Quantum
println!("ML-KEM-768: {:x?}", kp.kem_public.to_bytes());
println!("ML-DSA-65:  {:x?}", kp.dsa_public.to_bytes());
```

---

## 4. Security Recommendations

### Security Level Recommendations

Kelvin provides three security levels that control the number of bodies and simulation steps:

| Level | Bodies | Steps | Use Case |
|-------|--------|-------|----------|
| `standard` | 8 | 1,000,000 | General purpose — fast setup, strong chaos |
| `paranoid` | 8 | 10,000,000 | Sensitive data — deeper simulation, higher entropy |
| `maximum` | 10 | 100,000,000 | **Highest security** — maximum bodies and steps for strongest entropy |

**Recommendation:** Use `standard` for everyday encryption, `paranoid` for sensitive data, and `maximum` for the strongest possible security (note: `maximum` takes significantly longer to generate).

### Chaotic Regime Enforcement
Kelvin will refuse to initialize if the `total_steps` requested in the configuration are less than the **Lyapunov Horizon**.
- **Always use `keygen`** to create configurations, as it selects parameters that reach the chaotic regime within the requested steps.
- If you manually edit a JSON config, ensure the simulation time is long enough to fully "scramble" the state.

### Large Files and Reseeding
Kelvin automatically reseeds the keystream by advancing through the **key schedule's virtual step counter** (not by re-running the simulation).
- Large files (GBs) will trigger multiple reseeding events.
- If the key schedule is exhausted, the library will return a `SeedExhausted` error.
- Each key can safely encrypt ~4 GiB of data. The total safe encryption capacity is `max_keys × 4 GiB`.

### Integrity & Authentication
> [!CAUTION]
> V2 (Chaos), V3 (Photon), and H (Quantum) modes are **pure XOR stream ciphers** — they do not provide built-in message authentication. Without authentication, an attacker can flip ciphertext bits and cause predictable plaintext changes (malleability).
>
> KMAC128 authentication is on by default for these modes (opt out with
> `--no-auth`). The tag is verified in constant time during decryption.
>
> V1 (Secure) mode uses ChaCha20Poly1305 AEAD and has built-in authentication — both flags are ignored for this mode.

---

## 5. Understanding Time Evolution

Kelvin's KDF pipeline operates in two distinct time domains. Understanding the difference is critical for correct usage.

### 5.1 Real Time (Orbital Simulation)

The **real simulation** runs once during `Kelvin::new()`:

```
OrbitalConfig → simulate_with_monitoring(bodies, total_steps)
                ↓
                Final orbital state (positions, velocities, forces)
                ↓
                extract_seed(state) → 2048-byte entropy pool
```

- Runs for `config.total_steps` iterations of Verlet integration
- Monitored for stability (ejections, collapses)
- The Lyapunov estimator verifies the system has entered the chaotic regime
- **This simulation runs exactly once** — it is never re-run during encryption

### 5.2 Virtual Time (Key Schedule)

The **key schedule** manages a virtual step counter that tracks how much of the orbital "time budget" has been consumed:

```
2048-byte seed → KeySchedule::new(seed, total_steps, reseed_interval, safe_steps)
                 ↓
                 max_keys = safe_steps / reseed_interval
                 ↓
                 Each next_key() call:
                   1. Derives key+nonce via HKDF-SHA512 from current seed
                   2. Advances virtual step: step += reseed_interval
                   3. Reseeds entropy pool via BLAKE3
                   4. Checks exhaustion: step >= safe_steps?
```

- **Virtual steps** are not real simulation iterations — they are a counter
- The schedule is **exhausted** when `step >= min(safe_steps, total_steps)`
- Once exhausted, no more keys can be derived (returns `None`)

### 5.3 The Dual Role of `min_chaos_steps`

The Lyapunov estimator computes `min_chaos_steps` — the minimum simulation steps needed to reach the chaotic regime. This value serves **two roles**:

| Role | Context | Meaning |
|------|---------|---------|
| **Lower bound** | Initialization check | `total_steps >= min_chaos_steps` — the simulation must run long enough to enter chaos |
| **Upper bound** | Key schedule (`safe_steps`) | Virtual steps cannot exceed `min_chaos_steps` — you cannot derive keys beyond the reliable horizon |

### 5.4 Practical Example

```
Configuration (illustrative; horizons are config-dependent):
  total_steps = 1000       (real simulation runs 1000 steps)
  reseed_interval = 10     (each key consumes 10 virtual steps)
  min_chaos_steps = 254    (from Lyapunov estimation, test-vector config)

Key Schedule (safe_steps = 254 × expansion_factor; shown with factor 1):
  max_keys = 254 / 10 = 25  (integer division)
  Key 1:  step=10,  keys=1
  ...
  Key 25: step=250, keys=25 → EXHAUSTED at step 250 (safe_steps=254)
```

### 5.5 Checking Remaining Capacity

```rust
let remaining = k.remaining_safe_bytes();  // bytes before exhaustion
```

This returns `remaining_keys × 4 GiB` (conservative estimate for V1 ChaCha20Poly1305 mode). For stream cipher modes (V3/H), the limit is the key schedule's virtual step budget — each key can encrypt well beyond 4 GiB. When the safe bytes counter reaches 0, the `Kelvin` instance can no longer encrypt or decrypt — you must create a new instance with a different configuration.

---

## 6. V2 Streaming Mode — Per-Step Stream Cipher (Real-Time Per-Step Simulation)

V2 Streaming (`KelvinStreaming`) is a **per-step stream cipher** mode that replaces the virtual-time key schedule with a true per-step simulation. Each chunk of data advances the orbital simulation by one simulation step (Verlet or Euler), extracting keystream from the current chaotic state via SHAKE256 XOR. There is no wire nonce — instance separation comes from session nonces (`KelvinStreaming::new_with_nonce`, CLI `--nonce`): same config + different nonces = independent keystreams, while config reuse *with the same nonce* still reuses keystream. Within one instance, each step produces a unique keystream from fresh chaotic dynamics.


### Key Differences from V1

| Feature | V1 (`Kelvin`) | V2 (`KelvinStreaming`) |
|---------|---------------|------------------------|
| Simulation | Runs once upfront | One step per chunk |
| Keystream | Finite (key schedule) | Bounded by 1B-step cap (practically unlimited) |
| Setup time | Seconds to minutes | Instant |
| Cipher | ChaCha20Poly1305 AEAD | XOR with SHAKE256 XOF |
| Authentication | AEAD tag | None in the raw type (CLI wraps with KMAC128 by default) |
| Key rotation | Automatic via schedule | N/A (each step is unique) |

### Rust API

```rust
use kelvin::{KelvinStreaming, OrbitalConfig};

// Create streaming instance (instant — no upfront simulation)
let config = OrbitalConfig::from_json(&config_json)?;
let mut ks = KelvinStreaming::new(config, 1024 * 1024)?; // 1 MiB per step

// Encrypt (advances simulation by 1 step per bytes_per_step chunk)
let mut data = b"Hello, V2 streaming!".to_vec();
ks.encrypt(&mut data)?;

// Decrypt with a new instance (same config = same keystream)
let config = OrbitalConfig::from_json(&config_json)?;
let mut ks2 = KelvinStreaming::new(config, 1024 * 1024)?;
ks2.decrypt(&mut data)?;
assert_eq!(&data, b"Hello, V2 streaming!");
```

### How `bytes_per_step` Works

The `bytes_per_step` parameter controls how many keystream bytes are produced per simulation step (Verlet or Euler). This is critical for understanding the streaming API's behavior:

- **Fixed-size chunking**: `process_chunk()` internally processes data in fixed-size chunks of `bytes_per_step` bytes, advancing the simulation by one step per chunk. This ensures the keystream is **deterministic regardless of caller chunking** — a 100-byte call and two 50-byte calls produce the same ciphertext for the same total bytes.
- **Partial chunks**: A final partial chunk still advances the simulation by one step, but only XORs the needed bytes. The remaining keystream bytes are discarded.
- **Consistency with `estimate_time`**: Both `process_chunk()` and `estimate_time()` use the same `bytes_per_step` field, so time estimates are always accurate regardless of chunk size.

```rust
// Example: bytes_per_step = 1024
let mut ks = KelvinStreaming::new(config, 1024)?;

// A 100-byte call → 1 simulation step (100 of 1024 keystream bytes used)
let mut small = vec![0u8; 100];
ks.encrypt(&mut small)?;

// A 2000-byte call → 2 simulation steps (1024 + 976 bytes)
let mut large = vec![0u8; 2000];
ks.encrypt(&mut large)?;

// Total: 3 steps, 2100 bytes processed
assert_eq!(ks.step(), 3);
assert_eq!(ks.bytes_processed(), 2100);
```

### Benchmarking and ETA

```rust
// Benchmark simulation speed
let rate = ks.benchmark(1000); // steps/sec

// Estimate time for a file
let (steps, seconds) = ks.estimate_time(file_size, rate);
println!("Need {steps} steps, ~{seconds:.1}s");
```

The `estimate_time` function divides the file size by `bytes_per_step` to compute the number of steps needed, then divides by the benchmark rate for the time estimate. This is always consistent with actual processing because both use the same `bytes_per_step` value.

### Example

```bash
cargo run --example simple_streaming -p kelvin
```

### 3D Orbital Visualizer

The demo kit includes a 3D orbital visualizer (`kelvin-demo/orbital_visualizer.html`) that provides real-time visualization of the n-body simulation:

- **Open in browser**: No server required — just open the HTML file.
- **Load config**: Use the file picker to load a `key.json` file and visualize its orbital dynamics.
- **Controls**: Drag to rotate, scroll to zoom, Space/P to pause, R to reset.
- **KDF pipeline display**: Hover over each stage (Extract, Expand, Encrypt, Sign) for detailed information about the cryptographic pipeline.
- **Performance**: Key material display is throttled to once per second to avoid redundant SHAKE256 calculations during high-speed simulation.

### Security Notes

- **V2 is a pure XOR stream cipher at the type level** — no authentication in `KelvinStreaming` itself; the CLI enables KMAC128 by default (use an external MAC if you drive the type directly).
- Each step produces `bytes_per_step` bytes of keystream from SHAKE256 XOF.
- The domain separator `b"kelvin-streaming-v2-v1-000000000"` ensures domain separation from V1.
- **Deterministic**: same config + same step count = same keystream, regardless of how the caller chunks the data (as long as total bytes processed is the same).
- **Long but bounded keystream**: Unlike V1's finite key schedule, V2 can keep simulating up to the 1B-step safety cap (100M Euler) — there is no `SeedExhausted` error within that bound.

---

## 7. Prism Mode — Stream Key Generator for Homomorphic Encryption

`KelvinPrism` is a standalone stream key generator designed for integration with
homomorphic encryption (HE) systems. It produces domain-separated stream key
material that can be plugged into any FHE library (SEAL, HElib, TFHE, etc.).

> ⚠️ **Known Prior Art:** Chaotic key generation for FHE was previously proposed
> by Jawad (2025) [DUff-skg] using a Duffing oscillator (2-DOF) with RK4
> floating-point integration. Kelvin-Flare provides an alternative approach
> using 48-DOF n-body gravitational dynamics at standard (30-DOF in the
> 5-body analysis config) with fixed-point arithmetic and full analysis.


### Architecture

```
2048B seed → HKDF-SHA512 → 64B XOF seed → SHAKE256 → unlimited keystream keys
```

Each reseed derives a fresh 2048-byte pool via BLAKE3 for forward secrecy.
The domain separators (`DOMSEP_PRISM_KEYSTREAM_V1`, `DOMSEP_PRISM_RESEED_V1`)
ensure cryptographic isolation from V3 Photon keystream.

### Rust API

```rust
use kelvin::{KelvinPrism, PHOTON_BASE_SEED_SIZE};

// 1. Get a 2048-byte seed from orbital simulation
let (seed, _bodies) = kelvin::simulate_and_extract_seed(&config)?;

// 2. Create a Prism instance (max 100,000 reseeds)
let mut prism = KelvinPrism::new(seed, 100_000);

// 3. Generate an OTP key for FHE recryption
let otp_key = prism.generate_otp_key(32)?;

// 4. Split a key for XOR homomorphism: A ⊕ B = K
let (a, b) = prism.split_key(256)?;

// 5. Encrypt/decrypt with domain-separated keystream
let mut data = b"Secret message".to_vec();
prism.encrypt(&mut data)?;
prism.decrypt(&mut data)?;
assert_eq!(&data, b"Secret message");

// 6. Static recryption (pure XOR, no state)
KelvinPrism::recrypt(&mut data, &otp_key);
```

### Key Features

| Feature | Description |
|---------|-------------|
| **Domain separation** | Prism keys cannot collide with V3 Photon keystream |
| **Forward secrecy** | BLAKE3 reseeding ensures past keys are not recoverable from future state |
| **Quantum resistance** | SHAKE256 provides 256-bit classical / 128-bit quantum security |
| **No authentication** | XOR is malleable — use with external MAC or in environments where malleability is acceptable |

### Use Cases

1. **Recryption layer**: Generate keystream keys for `parasol_runtime::recrypt_one_time_pad`
   or any FHE library's recryption API.
2. **Split-key XOR homomorphism**: Use `split_key()` to produce (A, B) where
   A ⊕ B = K, enabling XOR operations on encrypted data.
3. **Chaotic FHE key generation**: Use `generate_otp_key()` to produce
   high-entropy key material for FHE secret keys.

See the [Homomorphic Cryptosystem Analysis](homomorphic_cryptosystem.md) for
full details on integrating Kelvin with FHE systems.

---

## 8. Split Mode — XOR Key-Splitter for Homomorphic Encryption

`KelvinSplit` is a dedicated XOR key-splitter designed for the **split-key XOR
homomorphism**:

```
split_key(len) → (A, B) where A ⊕ B = K
```

This enables XOR operations on encrypted data without revealing plaintexts:

1. Generate master key `K` and split into `(A, B)` where `A ⊕ B = K`
2. Encrypt plaintexts: `E1 = P1 ⊕ A`, `E2 = P2 ⊕ B`
3. On server: `E3 = E1 ⊕ E2 = K ⊕ P1 ⊕ P2`
4. Decrypt with `K`: `E3 ⊕ K = P1 ⊕ P2`

The server can XOR the two ciphertexts without ever seeing the plaintexts or
the master key `K`.

### Architecture

```
2048B seed → HKDF-SHA512 → 64B XOF seed → SHAKE256 → unlimited keystream
```

Each reseed derives a fresh 2048-byte pool via BLAKE3 for forward secrecy.
The domain separators (`DOMSEP_SPLIT_KEYSTREAM_V1`, `DOMSEP_SPLIT_RESEED_V1`)
ensure cryptographic isolation from Prism, Flare, and V3 Photon keystream.

### Rust API

```rust
use kelvin::{KelvinSplit, PHOTON_BASE_SEED_SIZE};

// 1. Get a 2048-byte seed from orbital simulation
let (seed, _bodies) = kelvin::simulate_and_extract_seed(&config)?;

// 2. Create a Split instance (max 100,000 reseeds)
let mut split = KelvinSplit::new(seed, 100_000);

// 3. Split a key for XOR homomorphism: A ⊕ B = K
let (a, b) = split.split_key(256)?;

// 4. Generate a master key directly
let master_key = split.generate_master_key(256)?;

// 5. Encrypt/decrypt with domain-separated keystream
let mut data = b"Secret message".to_vec();
split.encrypt(&mut data)?;
split.decrypt(&mut data)?;
assert_eq!(&data, b"Secret message");
```

### Key Features

| Feature | Description |
|---------|-------------|
| **Dedicated split-key API** | `split_key()` produces `(A, B)` where `A ⊕ B = K` |
| **Domain separation** | Split keys cannot collide with Prism, Flare, or V3 Photon keystream |
| **Forward secrecy** | BLAKE3 reseeding ensures past keys are not recoverable from future state |
| **Quantum resistance** | SHAKE256 provides 256-bit classical / 128-bit quantum security |
| **No authentication** | XOR is malleable — use with external MAC or in environments where malleability is acceptable |

### Use Cases

1. **Split-key XOR homomorphism**: Use `split_key()` to produce (A, B) where
   A ⊕ B = K, enabling XOR operations on encrypted data.
2. **Master key generation**: Use `generate_master_key()` to produce the
   master key K directly.
3. **Encryption/decryption**: Use `encrypt()`/`decrypt()` for domain-separated
   stream cipher encryption.

---

## 9. Flare Mode — Chaotic FHE Secret Key Generator

`KelvinFlare` is a domain-separated keystream generator designed specifically
for generating **chaotic FHE secret keys**. Inspired by the DUff-skg paper
(Jawad, 2025) which uses Duffing oscillators for FHE key generation,
Kelvin-Flare replaces the 2-DOF Duffing system with Kelvin's orbital
chaos (48 DOF at standard; 30 DOF in the 5-body analysis config) for
even higher-quality key material.

### Architecture

```
2048B seed → HKDF-SHA512 → 64B XOF seed → SHAKE256 → unlimited FHE key material
```

Each reseed derives a fresh 2048-byte pool via BLAKE3 for forward secrecy.
The domain separators (`DOMSEP_FLARE_KEYSTREAM_V1`, `DOMSEP_FLARE_RESEED_V1`)
ensure cryptographic isolation from Split, Prism, and V3 Photon.

### Supported FHE Schemes

| Scheme | Description |
|--------|-------------|
| **BFV** (Brakerski-Fan-Vercauteren) | Integer arithmetic |
| **CKKS** (Cheon-Kim-Kim-Song) | Approximate floating-point arithmetic |
| **TFHE** (Chillotti et al.) | Fast boolean gate evaluation |

### Comparison with DUff-skg

| Aspect | DUff-skg (Jawad, 2025) | Kelvin-Flare |
|--------|------------------------|--------------|
| Chaos source | Duffing oscillator (2 DOF) | Orbital simulation (48 DOF standard; 30 DOF at N=5) |
| Key space | 2³²⁵ | ≤ 2²⁵⁶ for generated keys (≤256-bit CSPRNG seed); 2¹⁹²⁰ representable configurations, not a security level |
| NIST tests | ✅ Passed | ✅ Passed (Kelvin's own tests) |
| Integration | BFV, CKKS, TFHE | Same standards |
| Forward secrecy | ❌ Not specified | ✅ BLAKE3 reseeding |
| Domain isolation | ❌ Single domain | ✅ Isolated from other Kelvin modes |

### Rust API

```rust
use kelvin::{FlareScheme, KelvinFlare, PHOTON_BASE_SEED_SIZE};

// 1. Get a 2048-byte seed from orbital simulation
let (seed, _bodies) = kelvin::simulate_and_extract_seed(&config)?;

// 2. Create a Flare instance (max 100,000 reseeds)
let mut flare = KelvinFlare::new(seed, 100_000);

// 3. Generate a raw secret key (256 bytes)
let secret_key = flare.generate_secret_key(256)?;

// 4. Generate a key formatted for a specific FHE scheme
let bfv_key = flare.generate_fhe_key(FlareScheme::Bfv, 256)?;
let ckks_key = flare.generate_fhe_key(FlareScheme::Ckks, 256)?;
let tfhe_key = flare.generate_fhe_key(FlareScheme::Tfhe, 256)?;
```

### Key Features

| Feature | Description |
|---------|-------------|
| **Scheme-specific derivation** | Each scheme key is derived by BLAKE3 from the scheme, the length and secret material (relies on BLAKE3 as a pseudorandom function) |
| **Higher-dimensional chaos** | 30 DOF vs 2 DOF (Duffing) provides richer entropy for FHE secret keys |
| **Forward secrecy** | BLAKE3 reseeding ensures past keys are not recoverable from future state |
| **Domain isolation** | Flare keys cannot collide with Split, Prism, or V3 Photon keystream |
| **Quantum resistance** | SHAKE256 provides 256-bit classical / 128-bit quantum security |

> **Compatibility (2026-11-29).** `generate_fhe_key` returns different keys than
> earlier versions. In those versions, the key for one scheme could be computed
> from the key for another created from the same seed
> ([audit](../security/side_channel_audit_2026-11-29.md), finding 1).

### Scheme-Specific Notes

- **BFV**: Keys should be at least 32 bytes for 256-bit security.
  Larger keys (64-128 bytes) are recommended for production use.
- **CKKS**: Keys should be at least 32 bytes. CKKS uses the same
  secret key distribution as BFV in most implementations.
- **TFHE**: Keys should be at least 32 bytes. TFHE typically uses
  smaller keys due to its gate-by-gate evaluation model.

### Use Cases

1. **Chaotic FHE key generation**: Generate secret keys for BFV, CKKS, and
   TFHE schemes using high-DOF n-body gravitational chaos.
2. **Raw secret key generation**: Use `generate_secret_key()` to produce
   high-entropy key material for custom FHE implementations.
3. **Hybrid systems**: Combine with `KelvinPrism` and `KelvinSplit` for
   a complete FHE integration suite — all domain-separated from each other.
