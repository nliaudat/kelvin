//! Hybrid Post-Quantum asymmetric key derivation for Kelvin.
//!
//! Enables deriving hybrid key pairs from orbital chaos, combining:
//! - **ML-DSA-65**: FIPS 204 standardized digital signatures (Primary Identity)
//! - **ML-KEM-768**: FIPS 203 standardized key encapsulation
//! - **Curve25519**: Classical elliptic curve Diffie-Hellman
//! - **Ed25519**: Classical digital signatures (via RustCrypto `ed25519-dalek`)
//!
//! Also provides adapters for RustCrypto's `signature` crate traits,
//! enabling interoperability with the broader Rust cryptographic ecosystem.
//!
//! ## References
//!
//! - NIST (2024). "FIPS 203: Module-Lattice-Based Key-Encapsulation Mechanism Standard."
//! - NIST (2024). "FIPS 204: Module-Lattice-Based Digital Signature Standard."
//! - Bernstein, D. J. (2006). "Curve25519: New Diffie-Hellman Speed Records."
//!   *Public Key Cryptography — PKC 2006*, 335–352.
//!   doi:10.1007/11745853_21
//! - Langley, A., Hamburg, M., & Turner, S. (2016). "Elliptic Curves for Security."
//!   RFC 7748. doi:10.17487/RFC7748
//! - Bernstein, D. J., et al. (2012). "High-speed high-security signatures."
//!   *Journal of Cryptographic Engineering*, 2(2), 77–89.
//!   doi:10.1007/s13389-012-0027-1

use crate::{extract_seed, OrbitalConfig};
use curve25519_dalek::scalar::Scalar;
use ed25519_dalek::{SigningKey as EdSigningKey, VerifyingKey as EdVerifyingKey};
use kelvin_core::{simulate, OrbitalBody};
use ml_dsa::{Keypair, MlDsa65, SigningKey, VerifyingKey};
use ml_kem::{DecapsulationKey, EncapsulationKey, MlKem768};
use x25519_dalek::{PublicKey, StaticSecret};

/// Errors related to asymmetric key operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsymmetricError {
    /// Simulation error during key derivation.
    SimulationError,
    /// Configuration has not reached the chaotic regime.
    InsufficientChaos,
}

/// A Hybrid Post-Quantum key pair derived from an orbital configuration.
///
/// Contains:
/// - Curve25519 (Classical ECDH)
/// - ML-KEM-768 (Post-Quantum KEM)
/// - ML-DSA-65 (Post-Quantum Signature, Primary Identity)
/// - Ed25519 (Classical Signature)
#[derive(Clone)]
pub struct OrbitalKeyPair {
    /// The derived Curve25519 private key.
    pub curve_private: StaticSecret,
    /// The derived Curve25519 public key.
    pub curve_public: PublicKey,
    /// The derived ML-KEM-768 decapsulation key.
    pub kem_private: DecapsulationKey<MlKem768>,
    /// The derived ML-KEM-768 encapsulation key.
    pub kem_public: EncapsulationKey<MlKem768>,
    /// The derived ML-DSA-65 signing key.
    pub dsa_private: SigningKey<MlDsa65>,
    /// The derived ML-DSA-65 verifying key.
    pub dsa_public: VerifyingKey<MlDsa65>,
    /// The derived Ed25519 signing key.
    pub ed_private: EdSigningKey,
    /// The derived Ed25519 verifying key.
    pub ed_public: EdVerifyingKey,
}

impl core::fmt::Debug for OrbitalKeyPair {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("OrbitalKeyPair")
            .field("curve_public", &self.curve_public)
            .field("kem_public", &self.kem_public)
            .field("dsa_public", &self.dsa_public)
            .field("ed_public", &self.ed_public)
            .field("private_material", &"<REDACTED>")
            .finish()
    }
}

impl OrbitalKeyPair {
    /// Derive a Hybrid key pair from an existing orbital state.
    pub fn from_bodies(
        bodies: &[OrbitalBody],
        step: u64,
        g: kelvin_core::Fixed,
        softening: kelvin_core::Fixed,
    ) -> Self {
        // 1. Derive Curve25519 (Classical ECDH)
        let seed_ecc = extract_seed(bodies, step, g, softening, b"kelvin-curve25519-v1");
        let scalar = Scalar::from_bytes_mod_order_wide(&seed_ecc);
        let curve_private = StaticSecret::from(scalar.to_bytes());
        let curve_public = PublicKey::from(&curve_private);

        // 2. Derive ML-KEM-768 (Post-Quantum KEM)
        let seed_kem = extract_seed(bodies, step, g, softening, b"kelvin-ml-kem-v1");
        let kem_private = DecapsulationKey::<MlKem768>::from_seed(seed_kem.into());
        let kem_public = kem_private.encapsulation_key().clone();

        // 3. Derive ML-DSA-65 (Post-Quantum Signature)
        let seed_dsa = extract_seed(bodies, step, g, softening, b"kelvin-ml-dsa-v1");
        let dsa_seed_32: [u8; 32] = seed_dsa[0..32].try_into().expect("SHA3-512 must be 64 bytes");
        let dsa_private = SigningKey::<MlDsa65>::from_seed(&dsa_seed_32.into());
        let dsa_public = dsa_private.verifying_key().clone();

        // 4. Derive Ed25519 (Classical Signature)
        let seed_ed = extract_seed(bodies, step, g, softening, b"kelvin-ed25519-v1");
        let mut ed_seed = [0u8; 32];
        ed_seed.copy_from_slice(&seed_ed[..32]);
        let ed_private = EdSigningKey::from_bytes(&ed_seed);
        let ed_public = ed_private.verifying_key();

        OrbitalKeyPair {
            curve_private,
            curve_public,
            kem_private,
            kem_public,
            dsa_private,
            dsa_public,
            ed_private,
            ed_public,
        }
    }

    /// Derive a Hybrid key pair from an orbital configuration.
    ///
    /// This method:
    /// 1. Verifies that the configuration has reached the chaotic regime (Lyapunov horizon).
    /// 2. Runs the orbital simulation as specified in the config.
    /// 3. Extracts entropy and computes the hybrid key pair.
    pub fn derive(config: &OrbitalConfig) -> Result<Self, AsymmetricError> {
        // Enforce Lyapunov horizon check (Safety first)
        let estimator = crate::lyapunov::LyapunovEstimator::new(
            &config.bodies,
            config.dt,
            config.softening,
            config.g,
            kelvin_core::IntegrationMethod::default(),
        );

        let result = estimator
            .estimate(config.total_steps, config.total_steps)
            .map_err(|_| AsymmetricError::SimulationError)?;

        if config.total_steps < result.min_chaos_steps {
            return Err(AsymmetricError::InsufficientChaos);
        }

        let mut bodies = config.bodies.clone();

        // Run simulation
        simulate(&mut bodies, config.total_steps, config.dt, config.softening, config.g);

        Ok(Self::from_bodies(&bodies, config.total_steps, config.g, config.softening))
    }

    /// Sign a message using ML-DSA-65 (Post-Quantum).
    ///
    /// Uses `ml-dsa`'s re-exported `signature` v3 `Signer` trait.
    pub fn sign_ml_dsa(&self, msg: &[u8]) -> Vec<u8> {
        use ml_dsa::signature::Signer;
        self.dsa_private.try_sign(msg).expect("ML-DSA signing should not fail").encode().to_vec()
    }

    /// Verify an ML-DSA-65 signature.
    ///
    /// Uses `ml-dsa`'s re-exported `signature` v3 `Verifier` trait.
    pub fn verify_ml_dsa(&self, msg: &[u8], signature: &[u8]) -> Result<(), signature::Error> {
        use ml_dsa::signature::Verifier;
        let sig = ml_dsa::Signature::try_from(signature).map_err(|_| signature::Error::new())?;
        self.dsa_public.verify(msg, &sig).map_err(|_| signature::Error::new())
    }

    /// Sign a message using Ed25519 (Classical).
    ///
    /// Uses `ed25519-dalek`'s re-exported `signature` v3 `Signer` trait.
    pub fn sign_ed25519(&self, msg: &[u8]) -> ed25519_dalek::Signature {
        use ed25519_dalek::Signer;
        self.ed_private.sign(msg)
    }

    /// Verify an Ed25519 signature.
    ///
    /// Uses `ed25519-dalek`'s re-exported `signature` v3 `Verifier` trait.
    pub fn verify_ed25519(
        &self,
        msg: &[u8],
        signature: &ed25519_dalek::Signature,
    ) -> Result<(), signature::Error> {
        use ed25519_dalek::Verifier;
        self.ed_public.verify(msg, signature).map_err(|_| signature::Error::new())
    }
}

impl Drop for OrbitalKeyPair {
    fn drop(&mut self) {
        // StaticSecret (x25519-dalek) implements ZeroizeOnDrop automatically.
        // EdSigningKey (ed25519-dalek) implements ZeroizeOnDrop automatically.
        // ML-DSA SigningKey and ML-KEM DecapsulationKey zeroize on drop.
        //
        // No explicit zeroization needed — all private key types in this struct
        // implement ZeroizeOnDrop or zeroize their internal state on drop.
    }
}

// ── RustCrypto `signature` trait adapters ──

/// Adapter implementing RustCrypto's `Signer` trait for ML-DSA-65.
///
/// Uses `ml-dsa`'s re-exported `signature` v3 internally.
#[allow(dead_code)]
pub struct MlDsaSigner(pub SigningKey<MlDsa65>);

impl signature::Signer<Vec<u8>> for MlDsaSigner {
    fn try_sign(&self, msg: &[u8]) -> Result<Vec<u8>, signature::Error> {
        use ml_dsa::signature::Signer as _;
        self.0.try_sign(msg).map(|sig| sig.encode().to_vec()).map_err(|_| signature::Error::new())
    }
}

/// Adapter implementing RustCrypto's `Verifier` trait for ML-DSA-65.
///
/// Uses `ml-dsa`'s re-exported `signature` v3 internally.
#[allow(dead_code)]
pub struct MlDsaVerifier(pub VerifyingKey<MlDsa65>);

impl signature::Verifier<Vec<u8>> for MlDsaVerifier {
    fn verify(&self, msg: &[u8], signature: &Vec<u8>) -> Result<(), signature::Error> {
        use ml_dsa::signature::Verifier as _;
        let sig = ml_dsa::Signature::try_from(signature.as_slice())
            .map_err(|_| signature::Error::new())?;
        self.0.verify(msg, &sig).map_err(|_| signature::Error::new())
    }
}

/// Adapter implementing RustCrypto's `Signer` trait for Ed25519.
///
/// Uses `ed25519-dalek`'s re-exported `signature` v3 internally.
#[allow(dead_code)]
pub struct Ed25519Signer(pub EdSigningKey);

impl signature::Signer<ed25519_dalek::Signature> for Ed25519Signer {
    fn try_sign(&self, msg: &[u8]) -> Result<ed25519_dalek::Signature, signature::Error> {
        use ed25519_dalek::Signer as _;
        Ok(self.0.sign(msg))
    }
}

/// Adapter implementing RustCrypto's `Verifier` trait for Ed25519.
///
/// Uses `ed25519-dalek`'s re-exported `signature` v3 internally.
#[allow(dead_code)]
pub struct Ed25519Verifier(pub EdVerifyingKey);

impl signature::Verifier<ed25519_dalek::Signature> for Ed25519Verifier {
    fn verify(
        &self,
        msg: &[u8],
        signature: &ed25519_dalek::Signature,
    ) -> Result<(), signature::Error> {
        use ed25519_dalek::Verifier as _;
        self.0.verify(msg, signature).map_err(|_| signature::Error::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kelvin_core::{Fixed, OrbitalBody, Vec3};

    fn test_config() -> OrbitalConfig {
        let sun = OrbitalBody::new(Fixed::ONE, Vec3::ZERO, Vec3::ZERO);
        let planet1 = OrbitalBody::new(
            Fixed::from_raw(1 << 54),
            Vec3::new(Fixed::ONE, Fixed::ZERO, Fixed::ZERO),
            Vec3::new(Fixed::ZERO, Fixed::from_int(6), Fixed::ZERO),
        );
        let planet2 = OrbitalBody::new(
            Fixed::from_raw(1 << 53),
            Vec3::new(Fixed::ZERO, Fixed::from_int(2), Fixed::ZERO),
            Vec3::new(Fixed::from_int(-4), Fixed::ZERO, Fixed::ZERO),
        );
        let planet3 = OrbitalBody::new(
            Fixed::from_raw(1 << 52),
            Vec3::new(Fixed::from_int(-1), Fixed::from_int(-1), Fixed::ZERO),
            Vec3::new(Fixed::from_int(3), Fixed::from_int(-2), Fixed::ZERO),
        );
        let planet4 = OrbitalBody::new(
            Fixed::from_raw(1 << 51),
            Vec3::new(Fixed::from_int(2), Fixed::from_int(-1), Fixed::from_int(1)),
            Vec3::new(Fixed::from_int(-2), Fixed::from_int(3), Fixed::ZERO),
        );

        OrbitalConfig::new(
            vec![sun, planet1, planet2, planet3, planet4],
            1000,
            10,
            kelvin_core::DEFAULT_DT,
            Fixed::from_raw(1 << 44),
            kelvin_core::DEFAULT_G,
        )
        .unwrap()
    }

    #[test]
    fn test_asymmetric_derivation_deterministic() {
        use ml_kem::KeyExport;
        let config = test_config();

        let kp1 = OrbitalKeyPair::derive(&config).unwrap();
        let kp2 = OrbitalKeyPair::derive(&config).unwrap();

        assert_eq!(kp1.curve_private.to_bytes(), kp2.curve_private.to_bytes());
        assert_eq!(kp1.curve_public.as_bytes(), kp2.curve_public.as_bytes());

        // Verify PQ keys are deterministic
        assert_eq!(kp1.kem_public.to_bytes(), kp2.kem_public.to_bytes());
        assert_eq!(kp1.dsa_public.to_bytes(), kp2.dsa_public.to_bytes());

        // Verify Ed25519 keys are deterministic
        assert_eq!(kp1.ed_public.to_bytes(), kp2.ed_public.to_bytes());
    }

    #[test]
    fn test_asymmetric_derivation_different_configs() {
        use ml_kem::KeyExport;
        let config1 = test_config();
        let mut config2 = test_config();
        config2.total_steps += 1;

        let kp1 = OrbitalKeyPair::derive(&config1).unwrap();
        let kp2 = OrbitalKeyPair::derive(&config2).unwrap();

        assert_ne!(kp1.curve_private.to_bytes(), kp2.curve_private.to_bytes());
        assert_ne!(kp1.kem_public.to_bytes(), kp2.kem_public.to_bytes());
        assert_ne!(kp1.ed_public.to_bytes(), kp2.ed_public.to_bytes());
    }

    #[test]
    fn test_ml_dsa_sign_verify() {
        let config = test_config();
        let kp = OrbitalKeyPair::derive(&config).unwrap();
        let msg = b"Test message for ML-DSA signing";

        let signature = kp.sign_ml_dsa(msg);
        assert!(kp.verify_ml_dsa(msg, &signature).is_ok());

        // Tampered message should fail
        assert!(kp.verify_ml_dsa(b"wrong message", &signature).is_err());
    }

    #[test]
    fn test_ed25519_sign_verify() {
        let config = test_config();
        let kp = OrbitalKeyPair::derive(&config).unwrap();
        let msg = b"Test message for Ed25519 signing";

        let signature = kp.sign_ed25519(msg);
        assert!(kp.verify_ed25519(msg, &signature).is_ok());

        // Tampered message should fail
        assert!(kp.verify_ed25519(b"wrong message", &signature).is_err());
    }

    #[test]
    fn test_signature_trait_ml_dsa() {
        let config = test_config();
        let kp = OrbitalKeyPair::derive(&config).unwrap();
        let msg = b"Test for signature trait";

        let signer = MlDsaSigner(kp.dsa_private.clone());
        let verifier = MlDsaVerifier(kp.dsa_public.clone());

        let sig = signature::Signer::<Vec<u8>>::sign(&signer, msg);
        assert!(signature::Verifier::<Vec<u8>>::verify(&verifier, msg, &sig).is_ok());
    }

    #[test]
    fn test_signature_trait_ed25519() {
        let config = test_config();
        let kp = OrbitalKeyPair::derive(&config).unwrap();
        let msg = b"Test for Ed25519 signature trait";

        let signer = Ed25519Signer(kp.ed_private.clone());
        let verifier = Ed25519Verifier(kp.ed_public);

        let sig = signature::Signer::<ed25519_dalek::Signature>::sign(&signer, msg);
        assert!(
            signature::Verifier::<ed25519_dalek::Signature>::verify(&verifier, msg, &sig).is_ok()
        );
    }

    // ── Mutation-testing additions (2026-12-02): verifiers must reject ──

    #[test]
    fn ml_dsa_verifier_adapter_rejects_wrong_message_and_tampered_signature() {
        let kp = OrbitalKeyPair::derive(&test_config()).unwrap();
        let verifier = MlDsaVerifier(kp.dsa_public.clone());
        let sig = kp.sign_ml_dsa(b"message");
        assert!(signature::Verifier::<Vec<u8>>::verify(&verifier, b"message", &sig).is_ok());
        assert!(signature::Verifier::<Vec<u8>>::verify(&verifier, b"other", &sig).is_err());
        let mut bad = sig.clone();
        bad[0] ^= 1;
        assert!(signature::Verifier::<Vec<u8>>::verify(&verifier, b"message", &bad).is_err());
        let truncated = sig[..sig.len() - 1].to_vec();
        assert!(signature::Verifier::<Vec<u8>>::verify(&verifier, b"message", &truncated).is_err());
        assert!(kp.verify_ml_dsa(b"message", &bad).is_err());
    }

    #[test]
    fn ed25519_verifier_adapter_rejects_wrong_message_and_tampered_signature() {
        let kp = OrbitalKeyPair::derive(&test_config()).unwrap();
        let verifier = Ed25519Verifier(kp.ed_public);
        let sig = kp.sign_ed25519(b"message");
        assert!(
            signature::Verifier::<ed25519_dalek::Signature>::verify(&verifier, b"message", &sig)
                .is_ok()
        );
        assert!(
            signature::Verifier::<ed25519_dalek::Signature>::verify(&verifier, b"other", &sig)
                .is_err()
        );
        let mut raw = sig.to_bytes();
        raw[10] ^= 1;
        let bad = ed25519_dalek::Signature::from_bytes(&raw);
        assert!(
            signature::Verifier::<ed25519_dalek::Signature>::verify(&verifier, b"message", &bad)
                .is_err()
        );
        assert!(kp.verify_ed25519(b"message", &bad).is_err());
    }

    #[test]
    fn signatures_from_another_key_pair_are_rejected() {
        let kp1 = OrbitalKeyPair::derive(&test_config()).unwrap();
        let mut cfg2 = test_config();
        cfg2.g = kelvin_core::DEFAULT_G + Fixed::from_raw(1 << 40);
        let kp2 = OrbitalKeyPair::derive(&cfg2).unwrap();
        assert!(kp2.verify_ed25519(b"m", &kp1.sign_ed25519(b"m")).is_err());
        assert!(kp2.verify_ml_dsa(b"m", &kp1.sign_ml_dsa(b"m")).is_err());
    }

    #[test]
    fn debug_output_hides_private_keys() {
        let kp = OrbitalKeyPair::derive(&test_config()).unwrap();
        let text = format!("{kp:?}");
        assert!(text.starts_with("OrbitalKeyPair"), "{text}");
        assert!(text.contains("<REDACTED>"), "{text}");
        // The Ed25519 secret scalar seed must not appear in any common rendering.
        let secret = kp.ed_private.to_bytes();
        assert!(!text.contains(&format!("{:?}", secret.to_vec())), "{text}");
    }

    fn unhex<const N: usize>(s: &str) -> [u8; N] {
        let mut out = [0u8; N];
        for (i, b) in out.iter_mut().enumerate() {
            *b = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap();
        }
        out
    }

    /// Known answers for the primitives `from_bodies` calls, so that a
    /// dalek upgrade (2.x/4.x -> 3.x/5.1 on 2026-12-04, RUSTSEC-2026-0620)
    /// cannot silently change derived keys. RFC 8032 section 7.1 TEST 1.
    #[test]
    fn ed25519_rfc8032_test1_known_answer() {
        let sk = EdSigningKey::from_bytes(&unhex::<32>(
            "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60",
        ));
        assert_eq!(
            sk.verifying_key().to_bytes(),
            unhex::<32>("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a")
        );
        use ed25519_dalek::Signer as _;
        let sig = sk.sign(b"");
        assert_eq!(
            sig.to_bytes(),
            unhex::<64>(
                "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b"
            )
        );
    }

    /// RFC 7748 section 6.1 (Alice): X25519 public key from a static secret.
    #[test]
    fn x25519_rfc7748_known_answer() {
        let secret = StaticSecret::from(unhex::<32>(
            "77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a",
        ));
        assert_eq!(
            PublicKey::from(&secret).as_bytes(),
            &unhex::<32>("8520f0098930a754748b7ddcb43ef75a0dbf3a0d26381af4eba4a98eaa9b4e6a")
        );
    }

    /// `Scalar::from_bytes_mod_order_wide` reduces modulo the group order l:
    /// l itself (little-endian, zero-extended to 64 bytes) maps to 0, l+1 to 1.
    #[test]
    fn scalar_wide_reduction_known_answer() {
        let mut wide = [0u8; 64];
        wide[..32].copy_from_slice(&unhex::<32>(
            "edd3f55c1a631258d69cf7a2def9de1400000000000000000000000000000010",
        ));
        assert_eq!(Scalar::from_bytes_mod_order_wide(&wide).to_bytes(), [0u8; 32]);
        wide[0] += 1;
        let mut one = [0u8; 32];
        one[0] = 1;
        assert_eq!(Scalar::from_bytes_mod_order_wide(&wide).to_bytes(), one);
    }
}
