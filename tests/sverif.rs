//! Independent fresh oracle replay and acceptance edge probes.
mod common;
use ricemath_fluid_particles::{
    DragLaw, Error, Float, drag_basic, drag_curve, drag_shape, drag_simple, fluidization, hindered,
    law, numbers, packed_bed, terminal, transient,
};
macro_rules! dispatch {
    ($name:expr, $a:expr, $( $n:literal => $module:ident::$f:ident($($i:literal),*) );* $(;)?) => {
        match $name { $($n => $module::$f($($a[$i]),*),)*
            "terminal_reynolds_number" => terminal::terminal_reynolds_number($a[0], T::ONE, drag_basic::stokes_drag_coefficient),
            "terminal_velocity" => terminal::terminal_velocity($a[0], $a[1], $a[2], $a[3], $a[4], T::ONE, drag_basic::stokes_drag_coefficient),
            "drag_coefficient" => law::drag_coefficient(DragLaw::Stokes, $a[0]),
            "settling_velocity" => law::settling_velocity(DragLaw::Stokes, $a[0], $a[1], $a[2], $a[3], $a[4]),
            _ => panic!("unknown function {}", $name),
        }
    };
}
fn call<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    dispatch!(name, a,
        "wen_yu_voidage_inertial" => fluidization::wen_yu_voidage_inertial(0); "wen_yu_voidage_viscous" => fluidization::wen_yu_voidage_viscous(0); "fluidized_bed_pressure_drop" => fluidization::fluidized_bed_pressure_drop(0, 1, 2, 3, 4); "bed_height_at_voidage" => fluidization::bed_height_at_voidage(0, 1, 2); "stokes_drag_coefficient" => drag_basic::stokes_drag_coefficient(0); "oseen_drag_coefficient" => drag_basic::oseen_drag_coefficient(0);
        "schiller_naumann_drag_coefficient" => drag_basic::schiller_naumann_drag_coefficient(0); "clift_gauvin_drag_coefficient" => drag_curve::clift_gauvin_drag_coefficient(0); "haider_levenspiel_drag_coefficient" => drag_curve::haider_levenspiel_drag_coefficient(0); "morrison_drag_coefficient" => drag_curve::morrison_drag_coefficient(0); "almedeij_drag_coefficient" => drag_curve::almedeij_drag_coefficient(0); "ceylan_drag_coefficient" => drag_curve::ceylan_drag_coefficient(0);
        "holzer_sommerfeld_drag_coefficient" => drag_shape::holzer_sommerfeld_drag_coefficient(0, 1, 2); "tran_cong_drag_coefficient" => drag_shape::tran_cong_drag_coefficient(0, 1, 2); "engelund_hansen_drag_coefficient" => drag_simple::engelund_hansen_drag_coefficient(0); "graf_drag_coefficient" => drag_simple::graf_drag_coefficient(0); "mikhailov_freire_drag_coefficient" => drag_simple::mikhailov_freire_drag_coefficient(0); "haider_levenspiel_shape_drag_coefficient" => drag_shape::haider_levenspiel_shape_drag_coefficient(0, 1);
        "ganser_drag_coefficient" => drag_shape::ganser_drag_coefficient(0, 1); "cheng_drag_coefficient" => drag_simple::cheng_drag_coefficient(0); "khan_richardson_drag_coefficient" => drag_simple::khan_richardson_drag_coefficient(0); "swamee_ojha_drag_coefficient" => drag_simple::swamee_ojha_drag_coefficient(0); "rouse_drag_coefficient" => drag_simple::rouse_drag_coefficient(0); "hadamard_rybczynski_factor" => drag_shape::hadamard_rybczynski_factor(0);
        "hadamard_rybczynski_drag_coefficient" => drag_shape::hadamard_rybczynski_drag_coefficient(0, 1); "hadamard_rybczynski_terminal_velocity" => drag_shape::hadamard_rybczynski_terminal_velocity(0, 1, 2, 3, 4, 5); "ergun_minimum_fluidization_reynolds" => fluidization::ergun_minimum_fluidization_reynolds(0, 1, 2); "wen_yu_minimum_fluidization_reynolds" => fluidization::wen_yu_minimum_fluidization_reynolds(0); "chitester_minimum_fluidization_reynolds" => fluidization::chitester_minimum_fluidization_reynolds(0); "grace_minimum_fluidization_reynolds" => fluidization::grace_minimum_fluidization_reynolds(0);
        "richardson_minimum_fluidization_reynolds" => fluidization::richardson_minimum_fluidization_reynolds(0); "saxena_vogel_minimum_fluidization_reynolds" => fluidization::saxena_vogel_minimum_fluidization_reynolds(0); "babu_minimum_fluidization_reynolds" => fluidization::babu_minimum_fluidization_reynolds(0); "thonglimp_minimum_fluidization_reynolds" => fluidization::thonglimp_minimum_fluidization_reynolds(0); "richardson_zaki_exponent" => hindered::richardson_zaki_exponent(0, 1); "garside_al_dibouni_exponent" => hindered::garside_al_dibouni_exponent(0); "rowe_exponent" => hindered::rowe_exponent(0);
        "hindered_settling_velocity" => hindered::hindered_settling_velocity(0, 1, 2); "expanded_bed_voidage" => hindered::expanded_bed_voidage(0, 1, 2); "particle_reynolds_number" => numbers::particle_reynolds_number(0, 1, 2, 3); "packed_bed_reynolds_number" => numbers::packed_bed_reynolds_number(0, 1, 2, 3, 4); "archimedes_number" => numbers::archimedes_number(0, 1, 2, 3, 4); "ergun_pressure_gradient" => packed_bed::ergun_pressure_gradient(0, 1, 2, 3, 4);
        "kta_pressure_gradient" => packed_bed::kta_pressure_gradient(0, 1, 2, 3, 4); "kozeny_carman_pressure_gradient" => packed_bed::kozeny_carman_pressure_gradient(0, 1, 2, 3, 4); "ergun_superficial_velocity" => packed_bed::ergun_superficial_velocity(0, 1, 2, 3, 4); "dimensionless_diameter" => numbers::dimensionless_diameter(0, 1, 2, 3, 4); "dimensionless_velocity" => numbers::dimensionless_velocity(0, 1, 2, 3, 4); "stokes_number" => numbers::stokes_number(0, 1, 2, 3, 4);
        "ferguson_church_dimensionless_velocity" => numbers::ferguson_church_dimensionless_velocity(0, 1, 2); "stokes_terminal_velocity" => terminal::stokes_terminal_velocity(0, 1, 2, 3, 4); "stokes_relaxation_time" => transient::stokes_relaxation_time(0, 1, 2); "stokes_transient_velocity" => transient::stokes_transient_velocity(0, 1, 2, 3); "stokes_transient_distance" => transient::stokes_transient_distance(0, 1, 2, 3); "francis_wall_factor" => hindered::francis_wall_factor(0);
        "haberman_sayre_wall_factor" => hindered::haberman_sayre_wall_factor(0); "munroe_wall_factor" => hindered::munroe_wall_factor(0); "di_felice_wall_factor" => hindered::di_felice_wall_factor(0, 1);
    )
}
fn fresh<T: Float>(precision: &str) {
    let mut failures = Vec::new();
    let mut count = 0;
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(2)
    {
        let f: Vec<_> = line.split('\t').collect();
        if f[0] != precision {
            continue;
        }
        count += 1;
        let a: Vec<_> = f[2..8]
            .iter()
            .filter_map(|v| common::opt(v).map(T::from_f64))
            .collect();
        let got = call(f[1], &a);
        let o = common::num(f[8]);
        let bound = common::num(f[10]) * common::eps::<T>() * common::num(f[9]);
        match got {
            Ok(y) => {
                let y = y.to_f64();
                if !common::within((y - o).abs(), bound) {
                    failures.push(format!("{line}: got {y:e}, bound {bound:e}"));
                }
                if let Some(x) = common::opt(f[11]) {
                    if !common::within((y - x).abs(), bound + (x - o).abs()) {
                        failures.push(format!("route X {line}: {y:e}"));
                    }
                }
            }
            Err(e) => failures.push(format!("{line}: {e}")),
        }
    }
    assert!(count >= 62 * 3);
    common::finish(precision, &failures);
}
#[test]
fn fresh_f64() {
    fresh::<f64>("f64");
}
#[test]
fn fresh_f32() {
    fresh::<f32>("f32");
}
#[test]
fn closure_errors_preserve_payloads() {
    for error in [
        Error::InvalidInput {
            name: "closure",
            reason: "probe",
        },
        Error::OutOfRange {
            name: "closure",
            reason: "probe",
        },
        Error::NoValue { reason: "probe" },
        Error::NoConvergence { reason: "probe" },
    ] {
        assert_eq!(
            terminal::terminal_reynolds_number(1.0_f64, 1.0, |_| Err(error)),
            Err(error)
        );
        assert_eq!(
            terminal::terminal_reynolds_number(1.0_f32, 1.0, |_| Err(error)),
            Err(error)
        );
    }
}
#[test]
fn extreme_viscosity_factor() {
    assert!(common::close(
        drag_shape::hadamard_rybczynski_factor(f64::MAX).unwrap(),
        1.0,
        16.0
    ));
    assert!(common::close(
        drag_shape::hadamard_rybczynski_factor(f32::MAX).unwrap(),
        1.0_f32,
        16.0
    ));
    // rational oracle 1 - 1/(3 (1+k)) at a moderate contrast
    let f = drag_shape::hadamard_rybczynski_factor(1.0e6_f64).unwrap();
    assert!(common::close(f, 1.0 - 1.0 / (3.0 * (1.0 + 1.0e6)), 16.0));
    assert!(common::close(
        drag_shape::hadamard_rybczynski_drag_coefficient(0.5_f64, f64::MAX).unwrap(),
        48.0,
        16.0
    ));
    assert!(common::close(
        drag_shape::hadamard_rybczynski_drag_coefficient(0.5_f32, f32::MAX).unwrap(),
        48.0_f32,
        16.0
    ));
    let v = drag_shape::hadamard_rybczynski_terminal_velocity(
        1e-4_f64,
        1000.01,
        1000.0,
        1e-3,
        f64::MAX,
        9.81,
    )
    .unwrap();
    let rigid = terminal::stokes_terminal_velocity(1e-4_f64, 1000.01, 1000.0, 1e-3, 9.81).unwrap();
    assert!(common::close(v, rigid, 16.0));
    assert!(matches!(
        drag_shape::hadamard_rybczynski_factor(-1.0_f64),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        drag_shape::hadamard_rybczynski_factor(f64::INFINITY),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        drag_shape::hadamard_rybczynski_drag_coefficient(2.0_f64, f64::MAX),
        Err(Error::OutOfRange { .. })
    ));
}
#[test]
fn units_and_solids_inventory() {
    let re = numbers::particle_reynolds_number(-0.731_f64, 0.00137, 1000.0, 0.001).unwrap();
    assert!(common::close(
        re,
        numbers::particle_reynolds_number(73.1, 0.137, 1.0, 0.01).unwrap(),
        16.0
    ));
    let h = fluidization::bed_height_at_voidage(1.731_f64, 0.371, 0.731).unwrap();
    assert!(common::close(
        h * (1.0 - 0.731),
        1.731 * (1.0 - 0.371),
        16.0
    ));
    assert!(common::close(
        fluidization::fluidized_bed_pressure_drop(h, 0.731, 2650.0, 1000.0, 9.81).unwrap(),
        fluidization::fluidized_bed_pressure_drop(1.731, 0.371, 2650.0, 1000.0, 9.81).unwrap(),
        16.0
    ));
}

#[test]
fn documented_inertial_voidage_admissibility() {
    // Given small valid sphericity, when the algebraic fit is called, then no physical clamp is applied.
    fn check<T: Float>() {
        let e = fluidization::wen_yu_voidage_inertial(T::from_f64(0.01)).unwrap();
        assert!(e > T::ONE && e.is_finite());
        assert!(matches!(
            fluidization::bed_height_at_voidage(T::ONE, T::HALF, e),
            Err(Error::InvalidInput {
                name: "voidage",
                ..
            })
        ));
        for p in [T::ZERO, -T::ONE, T::TWO, T::NAN] {
            assert!(matches!(
                fluidization::wen_yu_voidage_inertial(p),
                Err(Error::InvalidInput {
                    name: "sphericity",
                    ..
                })
            ));
        }
        assert!(fluidization::wen_yu_voidage_inertial(T::ONE).unwrap() < T::ONE);
    }
    check::<f32>();
    check::<f64>();
    let spec = include_str!("../spec/bed_voidage.yaml");
    assert!(spec.contains("admissibility_note:"));
    assert!(spec.contains("not clamped or rejected"));
}

#[test]
fn documented_later_scope_matches_implemented_specs() {
    // Given later implemented specs, when reading release scope, then their functions are inventoried.
    let plan = include_str!("../PLAN.md");
    for spec in [
        include_str!("../spec/drag_more_curve.yaml"),
        include_str!("../spec/drag_more_simple.yaml"),
        include_str!("../spec/drag_more_shape.yaml"),
        include_str!("../spec/fluid_sphere.yaml"),
        include_str!("../spec/fluidization_more.yaml"),
        include_str!("../spec/wall_factor.yaml"),
        include_str!("../spec/settling_numbers.yaml"),
        include_str!("../spec/bed_voidage.yaml"),
    ] {
        assert!(spec.contains("status: implemented"));
        let functions = spec
            .split_once("functions: [")
            .unwrap()
            .1
            .split_once(']')
            .unwrap()
            .0;
        for name in functions.split(',').map(str::trim) {
            assert!(plan.contains(name), "release scope missing {name}");
        }
    }
}
