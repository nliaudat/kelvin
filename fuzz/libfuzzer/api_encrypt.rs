//! cargo-fuzz (libFuzzer) target: encrypt/decrypt round trip of the API types.
#![no_main]
use kelvin::{
    KelvinPhoton, KelvinPhotonAuthenticated, KelvinQuantum, KelvinQuantumAuthenticated,
    AUTH_OVERHEAD,
};
use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;

#[derive(Debug, Arbitrary)]
struct Input {
    seed_bytes: Vec<u8>,
    max_reseeds: u8,
    data: Vec<u8>,
}

fuzz_target!(|i: Input| {
    let mut seed = [0u8; 2048];
    if !i.seed_bytes.is_empty() {
        for (k, b) in seed.iter_mut().enumerate() {
            *b = i.seed_bytes[k % i.seed_bytes.len()];
        }
    }
    let max_reseeds = u64::from(i.max_reseeds % 100);
    let data: Vec<u8> = i.data.iter().copied().take(4096).collect();

    if max_reseeds > 0 {
        let mut buf = data.clone();
        if KelvinPhoton::new(seed, max_reseeds).encrypt(&mut buf).is_ok() {
            KelvinPhoton::new(seed, max_reseeds).decrypt(&mut buf).expect("decrypt");
            assert_eq!(buf, data, "KelvinPhoton round trip");
        }
    }
    if let Ok(mut q) = KelvinQuantum::with_config(seed, max_reseeds, 1024, 100, 1024) {
        let mut buf = data.clone();
        if q.encrypt(&mut buf).is_ok() {
            KelvinQuantum::with_config(seed, max_reseeds, 1024, 100, 1024)
                .expect("second instance")
                .decrypt(&mut buf)
                .expect("decrypt");
            assert_eq!(buf, data, "KelvinQuantum round trip");
        }
    }
    if max_reseeds > 0 {
        let n = data.len().saturating_sub(AUTH_OVERHEAD);
        let mut buf = data.clone();
        if KelvinPhotonAuthenticated::new(seed, max_reseeds).encrypt(&mut buf).is_ok() {
            KelvinPhotonAuthenticated::new(seed, max_reseeds).decrypt(&mut buf).expect("auth decrypt");
            assert_eq!(&buf[..n], &data[..n], "KelvinPhotonAuthenticated round trip");
        }
        let mut buf = data.clone();
        if KelvinQuantumAuthenticated::new(seed, max_reseeds).encrypt(&mut buf).is_ok() {
            KelvinQuantumAuthenticated::new(seed, max_reseeds).decrypt(&mut buf).expect("auth decrypt");
            assert_eq!(&buf[..n], &data[..n], "KelvinQuantumAuthenticated round trip");
        }
    }
});
