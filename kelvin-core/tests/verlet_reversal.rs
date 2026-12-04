//! Q2 / TODO items 4 and 12: the exact inverse of the Verlet step, and
//! velocity-flip reversal, checked bit for bit on the real Rust integrator.
//!
//! `unstep` mirrors `unstepR` in `proofs/lean/src/KelvinProofs/Integrator.lean`:
//! undo the second kick, the drift, then the first kick, with the same `Fixed`
//! operations (`compute_accelerations`, `scale`, `dt / 2`). The Lean theorem
//! (`unstepR_stepR`) covers any rounding; this test is the link to the actual
//! Rust code, on finitely many inputs. It is a test, not a proof of the Rust.
use kelvin_core::{
    compute_accelerations, verlet_step, Fixed, OrbitalBody, Vec3, DEFAULT_DT, DEFAULT_G,
    SOFTENING_FACTOR, SOLAR_MASS,
};

/// xorshift64*: deterministic, no dependency.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// Uniform raw value in [-span, span].
    fn raw(&mut self, span: i128) -> i128 {
        let r = ((self.next() as u128) << 64 | self.next() as u128) % (2 * span as u128 + 1);
        r as i128 - span
    }
}

/// One Verlet step undone with the same operations, in reverse order.
fn unstep(bodies: &mut [OrbitalBody], dt: Fixed, softening: Fixed, g: Fixed) {
    let half_dt = dt / Fixed::from_int(2);
    // undo the second kick (accelerations at the end positions x1)
    let acc = compute_accelerations(bodies, softening, g);
    for (b, a) in bodies.iter_mut().zip(acc.iter()) {
        b.velocity -= a.scale(half_dt);
    }
    // undo the drift (uses v1, now restored)
    for b in bodies.iter_mut() {
        b.position -= b.velocity.scale(dt);
    }
    // undo the first kick (accelerations at the start positions x0)
    let acc = compute_accelerations(bodies, softening, g);
    for (b, a) in bodies.iter_mut().zip(acc.iter()) {
        b.velocity -= a.scale(half_dt);
    }
}

fn au(r: &mut Rng, span_au: i128) -> Fixed {
    Fixed::from_raw(r.raw(span_au << 64))
}

fn random_config(r: &mut Rng, n: usize, close: bool) -> Vec<OrbitalBody> {
    let mut v = Vec::new();
    for i in 0..n {
        let mass = if i == 0 {
            SOLAR_MASS
        } else {
            SOLAR_MASS / Fixed::from_int(1 + (r.next() % 20_000) as i64)
        };
        let pos = Vec3::new(au(r, 6), au(r, 6), au(r, 6));
        let vel = Vec3::new(au(r, 3), au(r, 3), au(r, 3));
        v.push(OrbitalBody::new(mass, pos, vel));
    }
    if close && n >= 2 {
        // Body 1 within a few raw units of body 0 (and at times of body 2):
        // the softened dist_cubed is at its floor.
        let tiny = |r: &mut Rng| {
            let sh = r.next() % 40;
            Fixed::from_raw(r.raw(1i128 << sh))
        };
        let p0 = v[0].position;
        v[1].position = p0 + Vec3::new(tiny(r), tiny(r), tiny(r));
        if n >= 3 && r.next().is_multiple_of(2) {
            let p1 = v[1].position;
            v[2].position = p1 + Vec3::new(tiny(r), tiny(r), tiny(r));
        }
        // include exactly coincident bodies sometimes
        if r.next().is_multiple_of(8) {
            v[1].position = p0;
        }
    }
    v
}

/// Returns (steps checked, configurations cut short by an overflow panic).
/// With overflow checks on (debug), an overflow panic abandons the trajectory
/// and is counted; since Q11 none is expected (TODO item 9). In release `+`/`-`
/// would wrap, which the Lean model covers (a wrapping add is undone by a
/// wrapping subtract).
fn check_inverse(seed: u64, configs: usize, close: bool, steps: usize) -> (usize, usize) {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let mut r = Rng(seed);
    let (mut checked, mut aborted) = (0, 0);
    for c in 0..configs {
        let n = 2 + (r.next() % 4) as usize; // 2..=5 bodies
        let mut s = random_config(&mut r, n, close);
        for k in 0..steps {
            let before = s.clone();
            let mut fwd = s.clone();
            let ok = catch_unwind(AssertUnwindSafe(|| {
                verlet_step(&mut fwd, DEFAULT_DT, SOFTENING_FACTOR, DEFAULT_G);
                let mut back = fwd.clone();
                unstep(&mut back, DEFAULT_DT, SOFTENING_FACTOR, DEFAULT_G);
                back
            }));
            match ok {
                Ok(back) => {
                    assert_eq!(back, before, "config {c} (close={close}) step {k}: unstep(step(s)) != s");
                    checked += 1;
                    s = fwd;
                }
                Err(_) => {
                    aborted += 1;
                    break;
                }
            }
        }
    }
    println!("close={close}: {checked} steps inverted exactly, {aborted} configs cut short by overflow");
    (checked, aborted)
}

#[test]
fn unstep_inverts_verlet_step_random() {
    let (checked, aborted) = check_inverse(0x4B45_4C56, 300, false, 20);
    assert_eq!((checked, aborted), (6000, 0));
}

#[test]
fn unstep_inverts_verlet_step_close_encounters() {
    // Before Q11 (2026-12-03) 2 of these 300 trajectories overflowed in a
    // debug build (TODO item 9); `compute_accelerations` now gives far pairs
    // no force and bounds each pair, so every build completes all steps.
    let (checked, aborted) = check_inverse(0x434C_4F53, 300, true, 20);
    assert_eq!((checked, aborted), (6000, 0));
}

fn flip(b: &mut [OrbitalBody]) {
    for x in b.iter_mut() {
        x.velocity = -x.velocity;
    }
}

/// N steps, flip every velocity, N steps, flip back: the start state.
fn velocity_flip(n: u64, seed: u64) {
    let mut r = Rng(seed);
    for c in 0..3 {
        let start = random_config(&mut r, 5, c == 2);
        let mut s = start.clone();
        for _ in 0..n {
            verlet_step(&mut s, DEFAULT_DT, SOFTENING_FACTOR, DEFAULT_G);
        }
        assert_ne!(s, start);
        flip(&mut s);
        for _ in 0..n {
            verlet_step(&mut s, DEFAULT_DT, SOFTENING_FACTOR, DEFAULT_G);
        }
        flip(&mut s);
        assert_eq!(s, start, "config {c}: velocity-flip reversal after {n} steps");
    }
}

#[test]
fn velocity_flip_reverses_10_000_steps() {
    velocity_flip(10_000, 0x464C_4950);
}

#[test]
#[ignore = "long: 3 x 2,000,000 steps; run with --release -- --ignored"]
fn velocity_flip_reverses_1_000_000_steps() {
    velocity_flip(1_000_000, 0x464C_4950);
}
