//! Tests of the dimensionless numbers (seed): the replay of every fixture row with the routes
//! O, X and P, and properties of the numbers.

mod common;

use ricemath_fluid_particles::numbers::{
    archimedes_number, packed_bed_reynolds_number, particle_reynolds_number,
};
use ricemath_fluid_particles::{Error, Float};

/// The rows and the error rows of each function in `values.tsv`.
const COUNTS_F64: [(usize, usize); 3] = [(52, 15), (56, 19), (39, 20)];

/// The rows and the error rows of each function in `values_f32.tsv`.
const COUNTS_F32: [(usize, usize); 3] = [(52, 16), (56, 20), (39, 20)];

fn counts(r: common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    [
        counts(common::replay::<T, _>(
            "particle_reynolds_number",
            |_, a| particle_reynolds_number(a[0], a[1], a[2], a[3]),
        )),
        counts(common::replay::<T, _>(
            "packed_bed_reynolds_number",
            |_, a| packed_bed_reynolds_number(a[0], a[1], a[2], a[3], a[4]),
        )),
        counts(common::replay::<T, _>("archimedes_number", |_, a| {
            archimedes_number(a[0], a[1], a[2], a[3], a[4])
        })),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS_F64);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS_F32);
}

/// Route P: the Reynolds number scales with the velocity and the diameter, and the
/// Archimedes number with the cube of the diameter (exact for factors that are powers of 2).
#[test]
fn scaling() {
    let re = particle_reynolds_number(0.3_f64, 2e-3, 998.2, 1.002e-3).unwrap();
    let re2 = particle_reynolds_number(0.6_f64, 2e-3, 998.2, 1.002e-3).unwrap();
    assert_eq!(re2.to_bits(), (2.0 * re).to_bits());
    let ar = archimedes_number(1e-4_f64, 2650.0, 1000.0, 1e-3, 9.81).unwrap();
    let ar2 = archimedes_number(2e-4_f64, 2650.0, 1000.0, 1e-3, 9.81).unwrap();
    assert!(common::close(ar2, 8.0 * ar, 4.0));
}

/// Route P: the Archimedes number is the force balance of Stokes' law: at the Stokes
/// terminal velocity `v = g d^2 drho / (18 mu)` the Reynolds number is `Ar / 18`.
#[test]
fn archimedes_is_18_times_the_stokes_reynolds_number() {
    let (d, rp, rf, mu, g) = (5e-5_f64, 2650.0, 1000.0, 1e-3, 9.81);
    let v = g * d * d * (rp - rf) / (18.0 * mu);
    let re = particle_reynolds_number(v, d, rf, mu).unwrap();
    let ar = archimedes_number(d, rp, rf, mu, g).unwrap();
    assert!(common::close(ar, 18.0 * re, 8.0));
}

/// Route P: the f32 functions agree with the f64 functions at f32 inputs.
#[test]
fn f32_agrees_with_f64() {
    for d in [1e-5_f32, 1e-3, 0.02] {
        let a = archimedes_number(d, 2500.0, 1.2, 1.8e-5, 9.81).unwrap();
        let b = archimedes_number(
            f64::from(d),
            2500.0,
            1.2f32.into(),
            1.8e-5f32.into(),
            9.81f32.into(),
        )
        .unwrap();
        assert!(Float::abs(f64::from(a) - b) <= 16.0 * f64::from(f32::EPSILON) * b);
    }
}

/// The input checks come first, in the order of the arguments.
#[test]
fn checks_in_order() {
    assert!(matches!(
        archimedes_number(-1.0_f64, f64::NAN, 1.0, 1.0, 1.0),
        Err(Error::InvalidInput {
            name: "diameter",
            ..
        })
    ));
    assert!(matches!(
        packed_bed_reynolds_number(0.1_f32, 1e-3, 1000.0, 1e-3, 0.0),
        Err(Error::InvalidInput {
            name: "voidage",
            ..
        })
    ));
}
