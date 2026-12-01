//! Tests of the packed-bed pressure gradient (Ergun, KTA, Kozeny-Carman) and of the Ergun
//! superficial velocity: replay of every fixture row (routes O, X and P) and the route P
//! properties.

mod common;

use ricemath_fluid_particles::packed_bed::{
    ergun_pressure_gradient, ergun_superficial_velocity, kozeny_carman_pressure_gradient,
    kta_pressure_gradient,
};
use ricemath_fluid_particles::{Error, Float};

/// Rows and error rows of each function, the same in `values.tsv` and `values_f32.tsv`.
const COUNTS: [(usize, usize); 4] = [(169, 19), (169, 124), (168, 79), (169, 19)];

fn counts(r: common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

fn replay_all<T: Float>() -> [(usize, usize); 4] {
    [
        counts(common::replay::<T, _>("ergun_pressure_gradient", |_, a| {
            ergun_pressure_gradient(a[0], a[1], a[2], a[3], a[4])
        })),
        counts(common::replay::<T, _>("kta_pressure_gradient", |_, a| {
            kta_pressure_gradient(a[0], a[1], a[2], a[3], a[4])
        })),
        counts(common::replay::<T, _>(
            "kozeny_carman_pressure_gradient",
            |_, a| kozeny_carman_pressure_gradient(a[0], a[1], a[2], a[3], a[4]),
        )),
        counts(common::replay::<T, _>(
            "ergun_superficial_velocity",
            |_, a| ergun_superficial_velocity(a[0], a[1], a[2], a[3], a[4]),
        )),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS);
}

/// Route P: Kozeny-Carman is the viscous Ergun term with 180 in place of 150.
#[test]
fn kozeny_carman_is_the_viscous_ergun_term() {
    let (d, rho, mu) = (1e-3_f64, 1000.0, 1e-3);
    for e in [0.35_f64, 0.4, 0.5] {
        for v in [1e-6_f64, 1e-5, 1e-4] {
            let kc = kozeny_carman_pressure_gradient(d, e, v, rho, mu).unwrap();
            let viscous = ergun_pressure_gradient(d, e, v, 1e-300, mu).unwrap();
            assert!(
                common::close(kc, 1.2 * viscous, 8.0),
                "e={e} v={v} kc={kc} ergun={viscous}"
            );
        }
    }
}

/// Route P: velocity to gradient to velocity recovers the velocity.
#[test]
fn ergun_round_trip() {
    let (d, e) = (2e-3_f64, 0.4_f64);
    for (rho, mu) in [(1000.0_f64, 1e-3), (1.2, 1.8e-5)] {
        for v in [1e-6_f64, 1e-3, 0.1, 3.0] {
            let g = ergun_pressure_gradient(d, e, v, rho, mu).unwrap();
            let back = ergun_superficial_velocity(d, e, g, rho, mu).unwrap();
            assert!(
                (back - v).abs() <= 1e-12 * v,
                "v={v} rho={rho} back={back} gradient={g}"
            );
        }
    }
}

/// Route P: each gradient rises strictly with the superficial velocity.
#[test]
fn gradients_rise_with_velocity() {
    let e1 = ergun_pressure_gradient(1e-3_f64, 0.4, 1e-6, 1000.0, 1e-3).unwrap();
    let e2 = ergun_pressure_gradient(1e-3_f64, 0.4, 1e-5, 1000.0, 1e-3).unwrap();
    let e3 = ergun_pressure_gradient(1e-3_f64, 0.4, 1e-4, 1000.0, 1e-3).unwrap();
    assert!(e1 < e2 && e2 < e3, "{e1} {e2} {e3}");
    let k1 = kozeny_carman_pressure_gradient(1e-3_f64, 0.4, 1e-6, 1000.0, 1e-3).unwrap();
    let k2 = kozeny_carman_pressure_gradient(1e-3_f64, 0.4, 1e-5, 1000.0, 1e-3).unwrap();
    let k3 = kozeny_carman_pressure_gradient(1e-3_f64, 0.4, 1e-4, 1000.0, 1e-3).unwrap();
    assert!(k1 < k2 && k2 < k3, "{k1} {k2} {k3}");
    let t1 = kta_pressure_gradient(0.06_f64, 0.39, 0.001, 4.0, 3.5e-5).unwrap();
    let t2 = kta_pressure_gradient(0.06_f64, 0.39, 0.01, 4.0, 3.5e-5).unwrap();
    let t3 = kta_pressure_gradient(0.06_f64, 0.39, 0.1, 4.0, 3.5e-5).unwrap();
    assert!(t1 < t2 && t2 < t3, "{t1} {t2} {t3}");
}

/// Route P: KTA and Kozeny-Carman reject inputs outside the stated ranges.
#[test]
fn stated_ranges() {
    assert!(matches!(
        kta_pressure_gradient(1e-3_f64, 0.5, 0.01, 1000.0, 1e-3),
        Err(Error::OutOfRange {
            name: "voidage",
            ..
        })
    ));
    // Re' = 1000 * 1e-6 * 1e-3 / (1e-3 * 0.6) < 1, and voidage 0.4 is inside the KTA band.
    assert!(matches!(
        kta_pressure_gradient(1e-3_f64, 0.4, 1e-6, 1000.0, 1e-3),
        Err(Error::OutOfRange {
            name: "velocity",
            ..
        })
    ));
    // Re' = 1000 * 0.1 * 1e-3 / (1e-3 * 0.6) > 10.
    assert!(matches!(
        kozeny_carman_pressure_gradient(1e-3_f64, 0.4, 0.1, 1000.0, 1e-3),
        Err(Error::OutOfRange {
            name: "velocity",
            ..
        })
    ));
}

/// Route P: a zero gradient gives a zero velocity, and a voidage of 1 is not a voidage.
#[test]
fn zero_gradient_and_voidage_one() {
    assert_eq!(
        ergun_superficial_velocity(2e-3_f64, 0.4, 0.0, 1000.0, 1e-3),
        Ok(0.0)
    );
    for bad in [
        ergun_pressure_gradient(1e-3_f64, 1.0, 0.1, 1000.0, 1e-3),
        kta_pressure_gradient(1e-3_f64, 1.0, 0.1, 1000.0, 1e-3),
        kozeny_carman_pressure_gradient(1e-3_f64, 1.0, 0.1, 1000.0, 1e-3),
        ergun_superficial_velocity(1e-3_f64, 1.0, 1.0, 1000.0, 1e-3),
    ] {
        assert!(matches!(
            bad,
            Err(Error::InvalidInput {
                name: "voidage",
                ..
            })
        ));
    }
}
