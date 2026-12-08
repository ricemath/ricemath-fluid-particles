//! SCRATCH search; replaced before commit.
use ricemath_fluid_particles::fluidization::wen_yu_voidage_viscous;

fn mutant32(s: f32) -> f32 {
    let rhs = (2.0 * 33.7 / 0.0408) as f32 * (s * s);
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..128 {
        let mid = (lo + hi) * 0.5;
        if 150.0f32 * (1.0 - mid) <= rhs * mid * mid * mid { hi = mid } else { lo = mid }
    }
    (lo + hi) * 0.5
}
fn mutant64(s: f64) -> f64 {
    let rhs = (2.0 * 33.7 / 0.0408) * (s * s);
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    for _ in 0..128 {
        let mid = (lo + hi) * 0.5;
        if 150.0 * (1.0 - mid) <= rhs * mid * mid * mid { hi = mid } else { lo = mid }
    }
    (lo + hi) * 0.5
}

#[test]
fn scratch_search() {
    let mut n = 0;
    for k in 1..=1000u32 {
        let s = k as f32 / 1000.0;
        let r = wen_yu_voidage_viscous(s).unwrap();
        let m = mutant32(s);
        if r != m && n < 15 { println!("f32 k={k} s={s} real={r:e} mut={m:e}"); n += 1; }
    }
    let mut n = 0;
    for k in 1..=1000u32 {
        let s = k as f64 / 1000.0;
        let r = wen_yu_voidage_viscous(s).unwrap();
        let m = mutant64(s);
        if r != m && n < 15 { println!("f64 k={k} s={s} real={r:e} mut={m:e}"); n += 1; }
    }
}
