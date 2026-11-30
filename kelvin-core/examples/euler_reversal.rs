//! Reversibility experiment for the explicit Euler integrator.
//!
//! Claim under test (integrator.rs): "Harder to reverse = Numerical
//! dissipation creates one-way function property".
//!
//! Three attacks, each run N steps forward from a known state, then back:
//!   A. Naive time reversal with Euler: flip every velocity, run N Euler
//!      steps, flip again.
//!   B. Same velocity flip with Verlet (control: Verlet is time-symmetric).
//!   C. Exact algebraic inverse of one explicit Euler step, solved by
//!      fixed-point iteration, applied N times.
//!
//! Run: cargo run --release --example euler_reversal -p kelvin-core

use kelvin_core::{compute_accelerations, euler_step, verlet_step, Fixed, OrbitalBody, Vec3};

fn fx(raw: i128) -> Fixed {
    Fixed::from_raw(raw)
}

fn v3(x: i128, y: i128, z: i128) -> Vec3 {
    Vec3::new(fx(x), fx(y), fx(z))
}

struct System {
    name: &'static str,
    bodies: Vec<OrbitalBody>,
    dt: Fixed,
    softening: Fixed,
    g: Fixed,
}

/// Bodies and parameters from `sample_key.json`.
fn sample_key() -> System {
    System {
        name: "sample_key.json",
        bodies: vec![
            OrbitalBody::new(
                fx(18446744073709551616),
                v3(750297755, 332974768, 689314691),
                v3(253938, 770075, 741396),
            ),
            OrbitalBody::new(
                fx(29646498041),
                v3(-841412050248844181504, 1584313299859236716544, -429884634285243498496),
                v3(7256400392136569856, -2605889975185025024, 8695519663433055232),
            ),
            OrbitalBody::new(
                fx(23174461117),
                v3(-1313522601950808375296, -2204895702269450518528, 1034140499158214377472),
                v3(6102858981180856320, 818959701609807872, 7219635139689517056),
            ),
        ],
        dt: fx(18014398509481984),
        softening: fx(281474976710656),
        g: fx(728248265982611292160),
    }
}

/// The bound 3-body system used in stability.rs tests (tighter orbits,
/// stronger forces, so rounding matters more).
fn tight_system() -> System {
    System {
        name: "stable_three_body (tests)",
        bodies: vec![
            OrbitalBody::new(Fixed::ONE, Vec3::ZERO, Vec3::ZERO),
            OrbitalBody::new(
                fx(1 << 54),
                Vec3::new(Fixed::ONE, Fixed::ZERO, Fixed::ZERO),
                Vec3::new(Fixed::ZERO, Fixed::from_int(6), Fixed::ZERO),
            ),
            OrbitalBody::new(
                fx(1 << 53),
                Vec3::new(Fixed::ZERO, Fixed::from_int(2), Fixed::ZERO),
                Vec3::new(Fixed::from_int(-4), Fixed::ZERO, Fixed::ZERO),
            ),
        ],
        dt: fx(18014398509481984),
        softening: fx(281474976710656),
        g: fx(728248265982611292160),
    }
}

fn flip(bodies: &mut [OrbitalBody]) {
    for b in bodies.iter_mut() {
        b.velocity = -b.velocity;
    }
}

/// Max |Δ| over all position and velocity components, in units, plus the
/// number of differing raw components (out of 6 per body).
fn diff(a: &[OrbitalBody], b: &[OrbitalBody]) -> (f64, f64, usize) {
    let mut dp: f64 = 0.0;
    let mut dv: f64 = 0.0;
    let mut n = 0;
    for (p, q) in a.iter().zip(b) {
        for (x, y) in [
            (p.position.x, q.position.x),
            (p.position.y, q.position.y),
            (p.position.z, q.position.z),
        ] {
            dp = dp.max((x - y).abs().to_f64());
            n += (x != y) as usize;
        }
        for (x, y) in [
            (p.velocity.x, q.velocity.x),
            (p.velocity.y, q.velocity.y),
            (p.velocity.z, q.velocity.z),
        ] {
            dv = dv.max((x - y).abs().to_f64());
            n += (x != y) as usize;
        }
    }
    (dp, dv, n)
}

/// Exact inverse of one `euler_step`.
///
/// Forward:  x' = x + v*dt ;  v' = v + a(x)*dt   (all in Q32.64, `*` rounds)
/// Inverse:  pick x, set v = v' - a(x)*dt, then x = x' - v*dt; repeat until
/// x stops changing. At the fixed point, euler_step(x, v) == (x', v')
/// bit for bit, because `+`/`-` in Fixed are exact.
/// Returns the number of iterations, or None if it did not converge.
fn euler_inverse_step(bodies: &mut [OrbitalBody], dt: Fixed, s: Fixed, g: Fixed) -> Option<u32> {
    let target: Vec<OrbitalBody> = bodies.to_vec();
    // Initial guess: x0 = x' - v'*dt.
    let mut guess: Vec<OrbitalBody> = target.clone();
    for (b, t) in guess.iter_mut().zip(&target) {
        b.position = t.position - t.velocity.scale(dt);
    }
    for it in 1..=64 {
        let acc = compute_accelerations(&guess, s, g);
        let mut next = guess.clone();
        for ((b, t), a) in next.iter_mut().zip(&target).zip(&acc) {
            b.velocity = t.velocity - a.scale(dt);
            b.position = t.position - b.velocity.scale(dt);
        }
        let stable = next == guess;
        guess = next;
        if stable {
            bodies.copy_from_slice(&guess);
            return Some(it);
        }
    }
    None
}

fn run(sys: &System, n: u64) {
    let (dt, s, g) = (sys.dt, sys.softening, sys.g);
    let init = sys.bodies.clone();

    // Forward with Euler.
    let mut fwd = init.clone();
    for _ in 0..n {
        euler_step(&mut fwd, dt, s, g);
    }
    let (fp, _, _) = diff(&init, &fwd);

    // A. Naive velocity flip, Euler.
    let mut a = fwd.clone();
    flip(&mut a);
    for _ in 0..n {
        euler_step(&mut a, dt, s, g);
    }
    flip(&mut a);
    let (ap, av, an) = diff(&init, &a);

    // B. Velocity flip, Verlet (forward with Verlet too).
    let mut b = init.clone();
    for _ in 0..n {
        verlet_step(&mut b, dt, s, g);
    }
    flip(&mut b);
    for _ in 0..n {
        verlet_step(&mut b, dt, s, g);
    }
    flip(&mut b);
    let (bp, bv, bn) = diff(&init, &b);

    // C. Exact algebraic inverse of Euler.
    let mut c = fwd.clone();
    let mut max_it = 0;
    let mut ok = true;
    for _ in 0..n {
        match euler_inverse_step(&mut c, dt, s, g) {
            Some(it) => max_it = max_it.max(it),
            None => {
                ok = false;
                break;
            }
        }
    }
    let (cp, cv, cn) = diff(&init, &c);
    // Re-run forward from the recovered state: does it land on x_N exactly?
    let mut chk = c.clone();
    for _ in 0..n {
        euler_step(&mut chk, dt, s, g);
    }
    let (_, _, kn) = diff(&fwd, &chk);

    println!("\n[{}]  N = {}  (distance travelled: max |x_N - x_0| = {:.3e})", sys.name, n, fp);
    println!("  A Euler + velocity flip   : max|dx| = {:.3e}  max|dv| = {:.3e}  differing words = {}/{}",
        ap, av, an, 6 * init.len());
    println!("  B Verlet + velocity flip  : max|dx| = {:.3e}  max|dv| = {:.3e}  differing words = {}/{}",
        bp, bv, bn, 6 * init.len());
    println!("  C Euler exact inverse     : max|dx| = {:.3e}  max|dv| = {:.3e}  differing words = {}/{}  (converged: {}, max iters/step: {}, forward(recovered) == x_N: {})",
        cp, cv, cn, 6 * init.len(), ok, max_it, kn == 0);
}

fn main() {
    let ns = [1_000u64, 10_000, 100_000];
    for sys in [sample_key(), tight_system()] {
        for &n in &ns {
            run(&sys, n);
        }
    }
}
