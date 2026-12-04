//! Q11 / TODO item 9: overflow in `compute_accelerations`.
//!
//! * the two trajectories from `verlet_reversal.rs` that overflowed in a debug
//!   build (the states one step before the panic) now step without panic;
//! * the new code equals the former code bit for bit on every input where the
//!   former code had no overflow (`former` below is the code before Q11, with
//!   every operation checked);
//! * extreme inputs (positions near the `i128` limits, coincident bodies, the
//!   heaviest masses `validate` accepts, 100 bodies) do not panic with
//!   overflow checks on.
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
    /// Raw value in [-2^bits, 2^bits].
    fn raw(&mut self, bits: u32) -> i128 {
        let span = 1u128 << bits;
        let r = ((self.next() as u128) << 64 | self.next() as u128) % (2 * span + 1);
        r as i128 - span as i128
    }
}

fn mul(a: Fixed, b: Fixed) -> Option<Fixed> {
    a.checked_mul(b)
}
fn add(a: Fixed, b: Fixed) -> Option<Fixed> {
    a.to_raw().checked_add(b.to_raw()).map(Fixed::from_raw)
}
fn sub(a: Fixed, b: Fixed) -> Option<Fixed> {
    a.to_raw().checked_sub(b.to_raw()).map(Fixed::from_raw)
}

/// `compute_accelerations` as it was before Q11 (2026-12-03), with every
/// operation checked: `None` if any intermediate or sum did not fit (the
/// former code then wrapped or, with overflow checks on, panicked).
fn former(bodies: &[OrbitalBody], softening: Fixed, g: Fixed) -> Option<Vec<Vec3>> {
    let n = bodies.len();
    let mut acc = vec![[Fixed::ZERO; 3]; n];
    let softening_sq = mul(softening, softening)?;
    for i in 0..n {
        for j in (i + 1)..n {
            let (pi, pj) = (bodies[i].position, bodies[j].position);
            let d = [sub(pj.x, pi.x)?, sub(pj.y, pi.y)?, sub(pj.z, pi.z)?];
            let len_sq = add(add(mul(d[0], d[0])?, mul(d[1], d[1])?)?, mul(d[2], d[2])?)?;
            let dist_sq = add(len_sq, softening_sq)?;
            let dist = dist_sq.sqrt();
            let dist_cubed = mul(dist_sq, dist)?;
            let heavier = bodies[i].mass.max(bodies[j].mass).max(Fixed::ONE);
            let gm = mul(g, heavier)?;
            let floor = Fixed::from_raw(((gm.to_raw().unsigned_abs() >> 63) + 1) as i128);
            let factor = g.checked_div(dist_cubed.max(floor))?;
            let fj = mul(factor, bodies[j].mass)?;
            let fi = mul(factor, bodies[i].mass)?;
            for k in 0..3 {
                acc[i][k] = add(acc[i][k], mul(d[k], fj)?)?;
                acc[j][k] = sub(acc[j][k], mul(d[k], fi)?)?;
            }
        }
    }
    Some(acc.iter().map(|a| Vec3::new(a[0], a[1], a[2])).collect())
}

fn body(m: i128, p: [i128; 3], v: [i128; 3]) -> OrbitalBody {
    let f = Fixed::from_raw;
    OrbitalBody::new(f(m), Vec3::new(f(p[0]), f(p[1]), f(p[2])), Vec3::new(f(v[0]), f(v[1]), f(v[2])))
}

/// The two states (one step before the panic) from `verlet_reversal.rs`
/// `unstep_inverts_verlet_step_close_encounters`, configs 197 (step 16) and 264
/// (step 17). An earlier close encounter had ejected a body to about 2^21 AU;
/// after the drift `dist_cubed` of its pairs wrapped, met the floor, and gave
/// the largest force, which overflowed the sum.
fn failing_states() -> Vec<Vec<OrbitalBody>> {
    vec![
        vec![
            body(18446744073709551616, [-67122626089736670165, -2702735279189771880801, 72522933578729093283], [-25649649957928923978, -171456649026980156435351, 34579600333550584269]),
            body(1014058824347729, [930443903352808803084, -4752146797779862605087, -1636435231802121799340], [68075734772569544866089, -311364873238964291788866, -116631741439610687392329]),
            body(1321684034800426, [-104048348508739083475, 37400845147505877407220229, 274705293326838764927], [-2388661873913141534708, 2393655607368496557905525602, 12973849733791463723320]),
            body(1911777808447461, [104180106844676895423, -43477197286387782773, 93987921057634584127], [-32749649885352766046, -49257605707468400345, -32406303942981849672]),
            body(1459625262993317, [-70461054218794454280, 96154214752003761062, 56931099644668737371], [-38043608273960802644, -27320154338703908492, 31258808301150905169]),
        ],
        vec![
            body(18446744073709551616, [5055305817890759843, 16947915597257252086732, -724299550059680091112], [-54424622240674703759, 1021042307159327924640515, -41957989337252473035911]),
            body(8343167830714405, [5643405388766264398, -37478850905932330003086503, 1538710597471707015054807], [-19000271618126191568, -2257549427883829532534176409, 92686355807739815734198941]),
            body(5285600021120215, [-103041569719456574223, -21647513409665958838, 92975755939629485256], [29138925344639789845, 38621821526292787855, 39537973091240264220]),
            body(1668784519061837, [110071297399715672862, 78106490471510725995, -94067914636674458177], [12551689717043992681, 17559776486648970697, 10531577462683389700]),
        ],
    ]
}

#[test]
fn former_overflow_trajectories_step_without_panic() {
    for (c, start) in failing_states().into_iter().enumerate() {
        // Unchanged where the former code fits (the state before the step).
        assert_eq!(
            former(&start, SOFTENING_FACTOR, DEFAULT_G),
            Some(compute_accelerations(&start, SOFTENING_FACTOR, DEFAULT_G)),
            "state {c}"
        );
        let mut s = start.clone();
        // Kick and drift as in `verlet_step`; the former code overflowed in the
        // second acceleration evaluation.
        let half = DEFAULT_DT / Fixed::from_int(2);
        let a = compute_accelerations(&s, SOFTENING_FACTOR, DEFAULT_G);
        for (b, a) in s.iter_mut().zip(a.iter()) {
            b.velocity += a.scale(half);
        }
        for b in s.iter_mut() {
            b.position += b.velocity.scale(DEFAULT_DT);
        }
        assert_eq!(former(&s, SOFTENING_FACTOR, DEFAULT_G), None, "state {c}: former code fits?");
        let acc = compute_accelerations(&s, SOFTENING_FACTOR, DEFAULT_G);
        // The ejected bodies (about 2^21 AU away) now feel nothing from, and
        // exert nothing on, the others: every acceleration is ordinary.
        for (i, a) in acc.iter().enumerate() {
            for x in [a.x, a.y, a.z] {
                assert!(x.to_raw().unsigned_abs() < 1u128 << 64, "state {c} body {i}: |a| >= 1 AU/yr^2");
            }
        }
        // And whole steps go on without panic.
        let mut s = start;
        for _ in 0..50 {
            verlet_step(&mut s, DEFAULT_DT, SOFTENING_FACTOR, DEFAULT_G);
        }
    }
}

/// Random configuration whose scale is drawn per body: close pairs, ordinary
/// orbits, far bodies, and positions near the `i128` limits.
fn random_bodies(r: &mut Rng, n: usize, mass_bits: u32) -> Vec<OrbitalBody> {
    let mut v: Vec<OrbitalBody> = Vec::new();
    for _ in 0..n {
        let m = Fixed::from_raw(1 + (r.raw(mass_bits).unsigned_abs() as i128));
        let bits = if r.next().is_multiple_of(8) {
            [84u32, 86, 90, 96, 100, 126][(r.next() % 6) as usize]
        } else {
            [10u32, 30, 44, 60, 64, 66, 70][(r.next() % 7) as usize]
        };
        let base = if !v.is_empty() && r.next().is_multiple_of(3) {
            v[(r.next() as usize) % v.len()].position
        } else {
            Vec3::ZERO
        };
        let off = Vec3::new(Fixed::from_raw(r.raw(bits)), Fixed::from_raw(r.raw(bits)), Fixed::from_raw(r.raw(bits)));
        let pos = Vec3::new(
            Fixed::from_raw(base.x.to_raw().saturating_add(off.x.to_raw())),
            Fixed::from_raw(base.y.to_raw().saturating_add(off.y.to_raw())),
            Fixed::from_raw(base.z.to_raw().saturating_add(off.z.to_raw())),
        );
        v.push(OrbitalBody::new(m, pos, Vec3::ZERO));
    }
    v
}

/// New == former wherever the former code fits; no panic anywhere.
fn compare(seed: u64, configs: usize, mass_bits: u32, softening: Fixed) -> (usize, usize) {
    let mut r = Rng(seed);
    let (mut same, mut changed) = (0, 0);
    for c in 0..configs {
        let n = 2 + (r.next() % 9) as usize;
        let b = random_bodies(&mut r, n, mass_bits);
        let new = compute_accelerations(&b, softening, DEFAULT_G);
        match former(&b, softening, DEFAULT_G) {
            Some(old) => {
                assert_eq!(new, old, "config {c}: output changed where the former code fit");
                same += 1;
            }
            None => changed += 1,
        }
    }
    println!("seed {seed:#x}: {same} identical, {changed} where the former code overflowed");
    (same, changed)
}

#[test]
fn identical_where_the_former_code_fits() {
    // Masses up to 2^-10..2^10 solar masses around 1 (raw up to 2^74).
    let (same, changed) = compare(0x5131_3141, 20_000, 74, SOFTENING_FACTOR);
    assert!(same > 5_000 && changed > 1_000, "coverage: {same} / {changed}");
    // Masses up to 100 (raw 2^70.6): the default validated range.
    let (same, changed) = compare(0x5131_3142, 20_000, 70, SOFTENING_FACTOR);
    assert!(same > 5_000 && changed > 1_000, "coverage: {same} / {changed}");
    // Larger softening (2^-4 AU).
    let (same, _) = compare(0x5131_3143, 5_000, 70, Fixed::from_raw(1 << 60));
    assert!(same > 1_000);
}

#[test]
fn extreme_inputs_do_not_overflow() {
    let g = DEFAULT_G;
    // Heaviest mass `validate` accepts: G * m fits (binary search on raw).
    let (mut lo, mut hi) = (1i128, i128::MAX);
    while lo < hi {
        let mid = lo + (hi - lo + 1) / 2;
        if g.checked_mul(Fixed::from_raw(mid)).is_some() {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let m_max = Fixed::from_raw(lo);
    assert!(g.checked_mul(m_max).is_some());
    let lim = i128::MAX;
    let positions = [0i128, 1, -1, 1 << 40, 1 << 64, 1 << 84, 1 << 95, 1 << 100, lim, -lim, i128::MIN];
    for &mass in &[SOLAR_MASS, Fixed::from_int(100), m_max, Fixed::from_raw(1)] {
        for &softening in &[SOFTENING_FACTOR, Fixed::from_raw(1), Fixed::from_raw(1 << 90), Fixed::from_raw(lim)] {
            // 100 bodies on top of each other (all pairs at the floor), and
            // 100 bodies spread over the extreme positions.
            for spread in [false, true] {
                let bodies: Vec<OrbitalBody> = (0..100)
                    .map(|i| {
                        let p = if spread { positions[i % positions.len()] } else { 0 };
                        let q = if spread { positions[(i / positions.len()) % positions.len()] } else { i as i128 };
                        OrbitalBody::new(mass, Vec3::new(Fixed::from_raw(p), Fixed::from_raw(q), Fixed::from_raw(p.wrapping_neg())), Vec3::ZERO)
                    })
                    .collect();
                let _ = compute_accelerations(&bodies, softening, g);
            }
        }
    }
    // Random extreme configurations with the heaviest accepted masses.
    let mut r = Rng(0x4558_5452);
    for _ in 0..3_000 {
        let n = 2 + (r.next() % 30) as usize;
        let mut b = random_bodies(&mut r, n, 70);
        for x in b.iter_mut() {
            if r.next().is_multiple_of(2) {
                x.mass = m_max;
            }
        }
        let _ = compute_accelerations(&b, SOFTENING_FACTOR, g);
    }
}

/// With the default softening and masses up to 100, the per-pair floor never
/// binds: a single close pair stays below 2^47 AU/yr^2 per component.
#[test]
fn close_pair_acceleration_scale() {
    let mut worst = 0u128;
    for &m in &[SOLAR_MASS, Fixed::from_int(100)] {
        for e in 0..=70 {
            for d in [1i128 << e, (1i128 << e) * 3 / 2] {
                let b = [
                    OrbitalBody::new(m, Vec3::ZERO, Vec3::ZERO),
                    OrbitalBody::new(m, Vec3::new(Fixed::from_raw(d), Fixed::from_raw(d / 3), Fixed::ZERO), Vec3::ZERO),
                ];
                let a = compute_accelerations(&b, SOFTENING_FACTOR, DEFAULT_G);
                assert_eq!(Some(a.clone()), former(&b, SOFTENING_FACTOR, DEFAULT_G));
                worst = worst.max(a[0].x.to_raw().unsigned_abs());
            }
        }
    }
    println!("largest single-pair component: 2^{} AU/yr^2 (bit length - 64)", 128 - worst.leading_zeros() as i32 - 64);
    assert!(worst < 1u128 << (64 + 47));
}
