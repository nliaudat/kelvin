//! Reversal from partial knowledge: the attacker sees ONLY the positions of
//! all bodies at the last k consecutive steps (no velocities), after a long
//! run of N steps. Can they rebuild the full state and run back to step 0?
//!
//! Key fact: a drift adds round(v*dt) to x, so two consecutive positions give
//! round(v*dt) exactly, which pins v to a window of about 1/dt raw values
//! (1024 for dt = 2^-10). Between snapshots v changes by a KNOWN amount
//! (accelerations depend only on positions, which are known), so every extra
//! snapshot is a new constraint on the same unknown v. Each velocity
//! component is solved independently by filtering its candidate window.
//!
//! Run: cargo run --release --example partial_knowledge_reversal -p kelvin-core

// Research example, not on the cryptographic path: it measures reversal in f64
// and uses the float functions that clippy.toml bans from library code.
#![allow(
    clippy::disallowed_methods,
    clippy::needless_range_loop,
    clippy::unnecessary_map_or,
    clippy::ptr_arg
)]

use kelvin_core::{compute_accelerations, euler_step, verlet_step, Fixed, OrbitalBody, Vec3};
use std::time::Instant;

fn fx(raw: i128) -> Fixed {
    Fixed::from_raw(raw)
}
fn ff(x: f64) -> Fixed {
    Fixed::from_raw((x * 18446744073709551616.0) as i128)
}
fn v3(x: i128, y: i128, z: i128) -> Vec3 {
    Vec3::new(fx(x), fx(y), fx(z))
}
fn comps(v: Vec3) -> [Fixed; 3] {
    [v.x, v.y, v.z]
}
fn from_comps(c: [Fixed; 3]) -> Vec3 {
    Vec3::new(c[0], c[1], c[2])
}

#[derive(Clone, Copy, PartialEq)]
enum Method {
    Verlet,
    Euler,
}

struct System {
    name: &'static str,
    bodies: Vec<OrbitalBody>,
    dt: Fixed,
    softening: Fixed,
    g: Fixed,
}

fn params(name: &'static str, bodies: Vec<OrbitalBody>) -> System {
    System {
        name,
        bodies,
        dt: fx(18014398509481984),      // 2^-10
        softening: fx(281474976710656), // 2^-16
        g: fx(728248265982611292160),   // ~4 pi^2
    }
}

fn sample_key() -> System {
    params(
        "sample_key.json (3 bodies)",
        vec![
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
    )
}

fn tight3() -> System {
    params(
        "stable_three_body (3 bodies)",
        vec![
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
    )
}

fn five_body() -> System {
    let tau = core::f64::consts::TAU;
    let mut b = vec![OrbitalBody::new(Fixed::ONE, Vec3::ZERO, Vec3::ZERO)];
    for (i, &(r, m)) in
        [(1.0f64, 3e-6f64), (1.7, 1e-4), (2.9, 1e-3), (5.2, 3e-4)].iter().enumerate()
    {
        let ang = 1.3 * i as f64;
        let v = tau / r.sqrt();
        b.push(OrbitalBody::new(
            ff(m),
            Vec3::new(ff(r * ang.cos()), ff(r * ang.sin()), ff(0.02 * i as f64)),
            Vec3::new(ff(-v * ang.sin()), ff(v * ang.cos()), ff(0.01)),
        ));
    }
    params("5 bodies (sun + 4 planets)", b)
}

fn step(m: Method, b: &mut [OrbitalBody], s: &System) {
    match m {
        Method::Verlet => verlet_step(b, s.dt, s.softening, s.g),
        Method::Euler => euler_step(b, s.dt, s.softening, s.g),
    }
}

/// All raw v with round(v*dt) == d, filtered by the extra constraints
/// round((v + off_j)*dt) == d_j.
fn solve_component(d: Fixed, extra: &[(Fixed, Fixed)], dt: Fixed) -> Vec<Fixed> {
    let w = (((1i128 << 64) / dt.to_raw()) + 4).max(4);
    let c = (d / dt).to_raw();
    let mut out = Vec::new();
    for raw in (c - w)..=(c + w) {
        let v = fx(raw);
        if v * dt == d && extra.iter().all(|(off, dj)| (v + *off) * dt == *dj) {
            out.push(v);
        }
    }
    out
}

/// From k position snapshots (steps N-k+1 ..= N), rebuild velocities at
/// step N. Returns (velocities if unique, log2 of total candidate count).
fn recover(m: Method, snaps: &[Vec<Vec3>], s: &System) -> (Option<Vec<Vec3>>, f64) {
    let k = snaps.len();
    let nb = snaps[0].len();
    let h = s.dt / Fixed::from_int(2);
    // Known velocity increments between snapshots (per body).
    // Verlet: unknown u = half-step velocity of the first step;
    //         u_{j} = u_0 + sum_{i=1..j} 2*round(a(x_i)*h)
    //         v_N  = u_{k-2} + round(a(x_{k-1})*h)
    // Euler:  unknown u = v at first snapshot;
    //         u_{j} = u_0 + sum_{i=0..j-1} round(a(x_i)*dt);  v_N = u_{k-1}
    let accs: Vec<Vec<Vec3>> = snaps
        .iter()
        .map(|p| {
            let tmp: Vec<OrbitalBody> = p
                .iter()
                .zip(&s.bodies)
                .map(|(x, b)| OrbitalBody::new(b.mass, *x, Vec3::ZERO))
                .collect();
            compute_accelerations(&tmp, s.softening, s.g)
        })
        .collect();
    let mut offs = vec![vec![Vec3::ZERO; nb]; k]; // offset of u_j vs u_0
    for j in 1..k {
        for bi in 0..nb {
            let inc = match m {
                Method::Verlet => {
                    let r = accs[j][bi].scale(h);
                    r + r
                },
                Method::Euler => accs[j - 1][bi].scale(s.dt),
            };
            offs[j][bi] = offs[j - 1][bi] + inc;
        }
    }
    let mut log2 = 0.0;
    let mut unique = true;
    let mut vel_n = vec![Vec3::ZERO; nb];
    for bi in 0..nb {
        let mut out = [Fixed::ZERO; 3];
        for ci in 0..3 {
            let d0 = comps(snaps[1][bi] - snaps[0][bi])[ci];
            let extra: Vec<(Fixed, Fixed)> = (1..k - 1)
                .map(|j| (comps(offs[j][bi])[ci], comps(snaps[j + 1][bi] - snaps[j][bi])[ci]))
                .collect();
            let cands = solve_component(d0, &extra, s.dt);
            log2 += (cands.len().max(1) as f64).log2();
            if std::env::var("PER").ok().map_or(false, |v| v == k.to_string()) && cands.len() > 1 {
                eprintln!("    body {} comp {}: {} candidates", bi, ci, cands.len());
            }
            if cands.len() != 1 {
                unique = false;
                continue;
            }
            let u0 = cands[0];
            out[ci] = match m {
                Method::Verlet => {
                    u0 + comps(offs[k - 2][bi])[ci] + comps(accs[k - 1][bi].scale(h))[ci]
                },
                Method::Euler => u0 + comps(offs[k - 1][bi])[ci],
            };
        }
        vel_n[bi] = from_comps(out);
    }
    (if unique { Some(vel_n) } else { None }, log2)
}

fn euler_inverse_step(b: &mut [OrbitalBody], s: &System) -> bool {
    let target = b.to_vec();
    let mut guess = target.clone();
    for (g, t) in guess.iter_mut().zip(&target) {
        g.position = t.position - t.velocity.scale(s.dt);
    }
    for _ in 0..64 {
        let acc = compute_accelerations(&guess, s.softening, s.g);
        let mut next = guess.clone();
        for ((g, t), a) in next.iter_mut().zip(&target).zip(&acc) {
            g.velocity = t.velocity - a.scale(s.dt);
            g.position = t.position - g.velocity.scale(s.dt);
        }
        let stable = next == guess;
        guess = next;
        if stable {
            b.copy_from_slice(&guess);
            return true;
        }
    }
    false
}

fn run_back(m: Method, state: &mut Vec<OrbitalBody>, n: u64, s: &System) {
    match m {
        Method::Verlet => {
            for b in state.iter_mut() {
                b.velocity = -b.velocity;
            }
            for _ in 0..n {
                step(m, state, s);
            }
            for b in state.iter_mut() {
                b.velocity = -b.velocity;
            }
        },
        Method::Euler => {
            for _ in 0..n {
                if !euler_inverse_step(state, s) {
                    break;
                }
            }
        },
    }
}

fn differing(a: &[OrbitalBody], b: &[OrbitalBody]) -> (usize, f64) {
    let mut n = 0;
    let mut mx: f64 = 0.0;
    for (p, q) in a.iter().zip(b) {
        for (x, y) in comps(p.position)
            .iter()
            .zip(comps(q.position))
            .chain(comps(p.velocity).iter().zip(comps(q.velocity)))
        {
            n += (*x != y) as usize;
            mx = mx.max((*x - y).abs().to_f64());
        }
    }
    (n, mx)
}

fn diag(n: u64) {
    let sys = five_body();
    let mut st = sys.bodies.clone();
    let every = 1000u64;
    let mut cps = vec![st.clone()];
    for i in 1..=n {
        step(Method::Euler, &mut st, &sys);
        if i % every == 0 {
            cps.push(st.clone());
        }
    }
    let mut back = st.clone();
    let (mut nonconv, mut first_bad) = (0u64, None);
    for i in (0..n).rev() {
        if !euler_inverse_step(&mut back, &sys) {
            nonconv += 1;
        }
        if i % every == 0 && first_bad.is_none() && back != cps[(i / every) as usize] {
            let (nd, mx) = differing(&back, &cps[(i / every) as usize]);
            first_bad = Some((i, nd, mx));
        }
    }
    println!("Euler 5-body exact inverse from TRUE state at N={}: non-converged steps = {}, first checkpoint (going back) that differs: {:?}", n, nonconv, first_bad);
    // same for sun-velocity plateau: show per-body candidate counts with k=10000 for Verlet sample_key
}

fn main() {
    if std::env::args().nth(2).as_deref() == Some("diag") {
        diag(std::env::args().nth(1).unwrap().parse().unwrap());
        return;
    }
    let n: u64 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(1_000_000);
    let ks = [2usize, 3, 10, 100, 500, 1000, 2000, 3000, 5000, 10000];
    for sys in [sample_key(), tight3(), five_body()] {
        for m in [Method::Verlet, Method::Euler] {
            let t0 = Instant::now();
            let init = sys.bodies.clone();
            let mut st = init.clone();
            let kmax = *ks.iter().max().unwrap();
            let mut hist: Vec<Vec<Vec3>> = Vec::new();
            for i in 0..n {
                step(m, &mut st, &sys);
                if i + kmax as u64 >= n {
                    hist.push(st.iter().map(|b| b.position).collect());
                }
            }
            let reach = st.iter().map(|b| b.position.length().to_f64()).fold(0.0, f64::max);
            println!(
                "\n[{}] {} — N = {}  (farthest body at step N: {:.2} AU, forward {:.1}s)",
                sys.name,
                if m == Method::Verlet { "Verlet" } else { "Euler" },
                n,
                reach,
                t0.elapsed().as_secs_f64()
            );
            let mut done = false;
            for &k in &ks {
                if done {
                    break;
                }
                let snaps = &hist[hist.len() - k..];
                let (vel, log2) = recover(m, snaps, &sys);
                match vel {
                    None => println!(
                        "  k={:>2} positions: velocities ambiguous, ~2^{:.1} candidate states",
                        k, log2
                    ),
                    Some(v) => {
                        done = true;
                        let mut state: Vec<OrbitalBody> = sys
                            .bodies
                            .iter()
                            .zip(snaps[k - 1].iter().zip(&v))
                            .map(|(b, (x, vv))| OrbitalBody::new(b.mass, *x, *vv))
                            .collect();
                        let ok_now = state.iter().zip(&st).all(|(a, b)| a == b);
                        let t1 = Instant::now();
                        run_back(m, &mut state, n, &sys);
                        let (nd, mx) = differing(&state, &init);
                        println!(
                            "  k={:>2} positions: state at N rebuilt exactly: {} → back to step 0: {} differing words of {} (max |d| {:.1e}) [{:.1}s]",
                            k, ok_now, nd, 6 * init.len(), mx, t1.elapsed().as_secs_f64()
                        );
                    },
                }
            }
        }
    }
}
