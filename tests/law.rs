//! Replay and bitwise equivalence tests for every drag law and terminal velocity.

mod common;

use ricemath_fluid_particles::law::{DragLaw, drag_coefficient, settling_velocity};
use ricemath_fluid_particles::terminal::terminal_velocity;
use ricemath_fluid_particles::{Error, Float, drag_basic, drag_curve, drag_shape, drag_simple};

fn law<T: Float>(variant: &str) -> DragLaw<T> {
    let (name, shape) = variant.split_once('/').unwrap_or((variant, "1"));
    let sphericity = T::from_f64(shape.parse::<f64>().unwrap());
    match name {
        "stokes" => DragLaw::Stokes,
        "oseen" => DragLaw::Oseen,
        "schiller_naumann" => DragLaw::SchillerNaumann,
        "clift_gauvin" => DragLaw::CliftGauvin,
        "haider_levenspiel" => DragLaw::HaiderLevenspiel,
        "morrison" => DragLaw::Morrison,
        "cheng" => DragLaw::Cheng,
        "khan_richardson" => DragLaw::KhanRichardson,
        "swamee_ojha" => DragLaw::SwameeOjha,
        "rouse" => DragLaw::Rouse,
        "haider_levenspiel_shape" => DragLaw::HaiderLevenspielShape { sphericity },
        "ganser" => DragLaw::Ganser { sphericity },
        _ => panic!("unknown drag law: {variant}"),
    }
}

/// Independent function and range table; shape laws use sphericity 0.7.
fn cases<T: Float>() -> [(&'static str, common::DragFn<T>, f64); 12] {
    [
        (
            "stokes",
            drag_basic::stokes_drag_coefficient,
            drag_basic::STOKES_RE_MAX,
        ),
        (
            "oseen",
            drag_basic::oseen_drag_coefficient,
            drag_basic::OSEEN_RE_MAX,
        ),
        (
            "schiller_naumann",
            drag_basic::schiller_naumann_drag_coefficient,
            drag_basic::SCHILLER_NAUMANN_RE_MAX,
        ),
        (
            "clift_gauvin",
            drag_curve::clift_gauvin_drag_coefficient,
            drag_curve::CLIFT_GAUVIN_RE_MAX,
        ),
        (
            "haider_levenspiel",
            drag_curve::haider_levenspiel_drag_coefficient,
            drag_curve::HAIDER_LEVENSPIEL_RE_MAX,
        ),
        (
            "morrison",
            drag_curve::morrison_drag_coefficient,
            drag_curve::MORRISON_RE_MAX,
        ),
        (
            "cheng",
            drag_simple::cheng_drag_coefficient,
            drag_simple::CHENG_RE_MAX,
        ),
        (
            "khan_richardson",
            drag_simple::khan_richardson_drag_coefficient,
            drag_simple::KHAN_RICHARDSON_RE_MAX,
        ),
        (
            "swamee_ojha",
            drag_simple::swamee_ojha_drag_coefficient,
            drag_simple::SWAMEE_OJHA_RE_MAX,
        ),
        (
            "rouse",
            drag_simple::rouse_drag_coefficient,
            drag_simple::ROUSE_RE_MAX,
        ),
        (
            "haider_levenspiel_shape/0.7",
            |re| drag_shape::haider_levenspiel_shape_drag_coefficient(re, T::from_f64(0.7)),
            drag_shape::HAIDER_LEVENSPIEL_SHAPE_RE_MAX,
        ),
        (
            "ganser/0.7",
            |re| drag_shape::ganser_drag_coefficient(re, T::from_f64(0.7)),
            drag_shape::GANSER_RE_MAX,
        ),
    ]
}

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("drag_coefficient", |v, a| {
        drag_coefficient(law::<T>(v), a[0])
    });
    assert_eq!((r.rows, r.error_rows), (76, 14));
    let r = common::replay::<T, _>("settling_velocity", |v, a| {
        settling_velocity(law::<T>(v), a[0], a[1], a[2], a[3], a[4])
    });
    assert_eq!((r.rows, r.error_rows), (68, 26));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

/// Conversion to f64 preserves every f32 bit, including the sign of zero.
fn bits<T: Float>(value: Result<T, Error>) -> Result<u64, Error> {
    value.map(|v| v.to_f64().to_bits())
}

fn dispatch_matches_functions<T: Float>() {
    for (name, direct, maximum) in cases::<T>() {
        let selected = law::<T>(name);
        assert_eq!(bits(Ok(selected.re_max())), bits(Ok(T::from_f64(maximum))));
        for re in [0.01, 1.0, 100.0, -1.0, maximum * 2.0] {
            let re = T::from_f64(re);
            assert_eq!(
                bits(drag_coefficient(selected, re)),
                bits(direct(re)),
                "{name} re={re}"
            );
        }
        for diameter in [1e-5, 1e-4] {
            let d = T::from_f64(diameter);
            let rp = T::from_f64(2650.0);
            let rf = T::from_f64(1000.0);
            let mu = T::from_f64(1e-3);
            let g = T::from_f64(9.81);
            let got = settling_velocity(selected, d, rp, rf, mu, g);
            let want = terminal_velocity(d, rp, rf, mu, g, selected.re_max(), |re| {
                drag_coefficient(selected, re)
            });
            assert_eq!(bits(got), bits(want), "{name} diameter={d}");
        }
    }
}

#[test]
fn dispatch_is_bitwise_equivalent_f64() {
    dispatch_matches_functions::<f64>();
}

#[test]
fn dispatch_is_bitwise_equivalent_f32() {
    dispatch_matches_functions::<f32>();
}

fn fixture_variants<T: Float>() {
    let table = common::Table::read::<T>();
    let function = table.col("function");
    let variant = table.col("variant");
    for target in ["drag_coefficient", "settling_velocity"] {
        let mut seen = Vec::new();
        for row in table.rows.iter().filter(|row| row[function] == target) {
            let parsed = law::<T>(&row[variant]);
            assert!(!parsed.re_max().is_nan());
            seen.push(row[variant].split('/').next().unwrap());
        }
        for (name, _, _) in cases::<T>() {
            assert!(
                seen.contains(&name.split('/').next().unwrap()),
                "{target}: missing {name}"
            );
        }
    }
}

#[test]
fn every_fixture_variant_is_recognized() {
    fixture_variants::<f64>();
    fixture_variants::<f32>();
}
