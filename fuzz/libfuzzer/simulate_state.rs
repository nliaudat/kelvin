//! cargo-fuzz (libFuzzer) target: `OrbitalState` simulation.
//! Expected: `Ok` or `Err(OrbitalOverflow)`. Any panic or hang is a bug.
#![no_main]
use kelvin_kdf::OrbitalState;
use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;

#[derive(Debug, Arbitrary)]
struct Input {
    masses: [f64; 5],
    positions: [[f64; 3]; 5],
    velocities: [[f64; 3]; 5],
    steps: u16,
}

fn state(i: &Input) -> OrbitalState {
    OrbitalState {
        masses: i.masses,
        positions: i.positions,
        velocities: i.velocities,
        step: 0,
        euler_steps: 0,
        verlet_steps: 0,
        lyapunov_estimate: 0.0,
    }
}

fuzz_target!(|i: Input| {
    let steps = u64::from(i.steps) % 2_000;
    let _ = state(&i).verlet_steps(steps);
    let _ = state(&i).euler_steps(steps);
    if steps > 0 {
        let _ = state(&i).estimate_lyapunov(steps);
    }
});
