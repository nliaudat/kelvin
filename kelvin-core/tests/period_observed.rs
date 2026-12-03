//! C6: run exact-state Floyd on the real Verlet simulation.
//! `None` only means "no repeat within budget", never "period is long".
use kelvin_core::{
    detect_orbital_period, Fixed, OrbitalBody, Vec3, DEFAULT_DT, DEFAULT_G, SOFTENING_FACTOR,
    SOLAR_MASS,
};

fn config() -> [OrbitalBody; 3] {
    [
        OrbitalBody::new(Fixed::ONE, Vec3::ZERO, Vec3::ZERO),
        OrbitalBody::new(
            SOLAR_MASS / Fixed::from_int(1047),
            Vec3::new(Fixed::from_int(5), Fixed::ZERO, Fixed::ZERO),
            Vec3::new(Fixed::ZERO, Fixed::from_int(3), Fixed::ZERO),
        ),
        OrbitalBody::new(
            SOLAR_MASS / Fixed::from_int(10000),
            Vec3::new(Fixed::from_int(-3), Fixed::from_int(4), Fixed::ZERO),
            Vec3::new(Fixed::from_int(-2), Fixed::from_int(-1), Fixed::ZERO),
        ),
    ]
}

#[test]
fn no_repeat_within_budget_is_reported_honestly() {
    let r = detect_orbital_period(&config(), DEFAULT_DT, SOFTENING_FACTOR, DEFAULT_G, 20_000);
    println!("observed (budget 20000): {r:?}");
    // Pins the observation recorded in TODO.md.
    assert_eq!(r, None);
}

/// Parameters of `sample_key.json`, read without a JSON dependency: the file is
/// a flat list of integers in a fixed order (3 bodies x 7 fields, then
/// total_steps, reseed_interval, dt, softening, g).
fn sample_key() -> ([OrbitalBody; 3], Fixed, Fixed, Fixed) {
    let text = include_str!("../../sample_key.json");
    let mut nums: Vec<i128> = Vec::new();
    let mut cur = String::new();
    for c in text.chars().chain(std::iter::once(' ')) {
        if c.is_ascii_digit() || (c == '-' && cur.is_empty()) {
            cur.push(c);
        } else if !cur.is_empty() {
            nums.push(cur.parse().expect("integer"));
            cur.clear();
        }
    }
    assert_eq!(nums.len(), 26, "unexpected sample_key.json layout");
    let f = |i: usize| Fixed::from_raw(nums[i]);
    let body = |o: usize| {
        OrbitalBody::new(
            f(o),
            Vec3::new(f(o + 1), f(o + 2), f(o + 3)),
            Vec3::new(f(o + 4), f(o + 5), f(o + 6)),
        )
    };
    ([body(0), body(7), body(14)], f(23), f(24), f(25))
}

/// Long observation (C6): Floyd on 10^7 steps (the hare takes 2*10^7) for
/// several configurations in parallel. Run with:
///   cargo test --release -p kelvin-core --test period_observed -- --ignored --nocapture
/// `None` means "no period found within N steps". It is an observation, not a
/// proof that the period is longer.
#[test]
#[ignore = "long: ~3*10^7 Verlet steps per configuration"]
fn long_observation_1e7_steps() {
    const N: usize = 10_000_000;
    let (sk, sk_dt, sk_soft, sk_g) = sample_key();
    let jobs: Vec<(&str, [OrbitalBody; 3], Fixed, Fixed, Fixed)> = vec![
        (
            "default 3-body (DEFAULT_DT, SOFTENING_FACTOR, DEFAULT_G)",
            config(),
            DEFAULT_DT,
            SOFTENING_FACTOR,
            DEFAULT_G,
        ),
        (
            "default 3-body, dt/2",
            config(),
            DEFAULT_DT / Fixed::from_int(2),
            SOFTENING_FACTOR,
            DEFAULT_G,
        ),
        ("sample_key.json (its own dt, softening, g)", sk, sk_dt, sk_soft, sk_g),
        ("sample_key.json bodies, default softening", sk, sk_dt, SOFTENING_FACTOR, sk_g),
    ];
    let handles: Vec<_> = jobs
        .into_iter()
        .map(|(name, init, dt, soft, g)| {
            std::thread::spawn(move || {
                let t = std::time::Instant::now();
                let r = detect_orbital_period(&init, dt, soft, g, N);
                let msg = match r {
                    None => format!("no period found within {N} steps"),
                    Some(c) => format!("period found: mu = {}, lambda = {}", c.mu, c.lambda),
                };
                println!("[{name}] {msg} ({:.0?})", t.elapsed());
                (name, r)
            })
        })
        .collect();
    for h in handles {
        let _ = h.join().expect("thread");
    }
}
