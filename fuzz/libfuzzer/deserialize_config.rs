//! cargo-fuzz (libFuzzer) target: `OrbitalConfig` deserialization.
//! Any panic is a bug; `Err` is the expected outcome for most inputs.
#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        let _ = kelvin_kdf::OrbitalConfig::from_json(s);
    }
    let _ = kelvin_kdf::OrbitalConfig::from_binary(data);
});
