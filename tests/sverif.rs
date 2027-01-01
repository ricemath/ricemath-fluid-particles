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
    let parameters = parameters();
    let mut seen = std::collections::BTreeSet::new();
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
        if seen.insert(f[1]) {
            nonfinite_payload(f[1], &a, &parameters[f[1]]);
        }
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
    // Given small valid sphericity, when the fit is called, then it is rejected, not clamped.
    fn check<T: Float>() {
        assert!(matches!(
            fluidization::wen_yu_voidage_inertial(T::from_f64(0.01)),
            Err(Error::OutOfRange {
                name: "sphericity",
                ..
            })
        ));
        let e = fluidization::wen_yu_voidage_inertial(T::ONE).unwrap();
        assert!(e > T::ZERO && e < T::ONE);
        assert!(fluidization::bed_height_at_voidage(T::ONE, T::HALF, e).is_ok());
    }
    check::<f32>();
    check::<f64>();
    let spec = include_str!("../spec/bed_voidage.yaml");
    assert!(spec.contains("admissibility_note:"));
    assert!(spec.contains("rejected with OutOfRange"));
    let doc = include_str!("../docs/precision-policy.md");
    assert!(doc.contains("rejected with `OutOfRange`"));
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

// SKIPPED: pinned catalog/paper sources and pending-row evidence are unavailable locally.
// Missing binding declarations are not classified as defects without that evidence.
fn parameters() -> std::collections::BTreeMap<String, Vec<String>> {
    let mut result = std::collections::BTreeMap::new();
    for entry in std::fs::read_dir("spec").unwrap() {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        for line in text.lines() {
            let Some(signature) = line.trim().strip_prefix("pub fn ") else {
                continue;
            };
            let (name, _) = signature.split_once('<').unwrap();
            // The uncertain forms take `Measured` or arrays; the plain function carries the rows.
            if name.ends_with("_u") || name.ends_with("_propagate") {
                continue;
            }
            let (_, args) = signature.rsplit_once(">(").unwrap();
            let (args, _) = args.split_once(')').unwrap();
            let args = args
                .split(',')
                .filter_map(|arg| {
                    let (name, ty) = arg.trim().split_once(": ")?;
                    (ty == "T" && name != "re_max").then(|| name.to_owned())
                })
                .collect();
            result.insert(name.to_owned(), args);
        }
    }
    result
}

// Given each typed spec argument, when nonfinite, then its exact named error survives.
fn nonfinite_payload<T: Float>(function: &str, args: &[T], names: &[String]) {
    assert_eq!(args.len(), names.len(), "{function}");
    let mut args = args.to_vec();
    for (index, name) in names.iter().enumerate() {
        let saved = args[index];
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            args[index] = T::from_f64(bad);
            let Err(Error::InvalidInput {
                name: actual,
                reason,
            }) = call(function, &args)
            else {
                panic!("{function} {name}: expected InvalidInput");
            };
            let expected = match name.as_str() {
                "sphericity" | "crosswise_sphericity" | "circularity"
                    if function.ends_with("drag_coefficient") =>
                {
                    "must be finite, greater than 0 and at most 1"
                }
                "diameter_ratio" => "must be finite and greater than 0",
                _ => "must be finite",
            };
            assert_eq!((actual, reason), (name.as_str(), expected), "{function}");
        }
        args[index] = saved;
    }
}

fn range_reason(field: &str, lower: bool) -> &'static str {
    match (field, lower) {
        ("voidage", _) => "outside the stated range of the KTA correlation",
        (_, true) => "below the lower end of the stated range of the correlation",
        (_, false) => "above the upper end of the stated range of the correlation",
    }
}

// Given typed range endpoints, when adjacent inputs run, then exact named errors survive.
#[test]
fn endpoint_neighbors() {
    macro_rules! run {
        ($ty:ty) => {{
            let mut cases = Vec::new();
            for (tag, top) in [
                ("stokes", 1.0),
                ("oseen", 5.0),
                ("schiller_naumann", 1000.0),
                ("clift_gauvin", 3e5),
                ("haider_levenspiel", 2.6e5),
                ("morrison", 1e6),
                ("cheng", 2e5),
                ("khan_richardson", 1e5),
                ("swamee_ojha", 1.5e5),
                ("rouse", 2e5),
                ("almedeij", 1e6),
                ("ceylan", 1e6),
                ("engelund_hansen", 2e5),
                ("graf", 2e5),
                ("mikhailov_freire", 118300.0),
                ("haider_levenspiel_shape", 2.6e5),
                ("ganser", 1e5),
                ("holzer_sommerfeld", 3e5),
                ("tran_cong", 1500.0),
                ("hadamard_rybczynski", 1.0),
            ] {
                cases.push((format!("{tag}_drag_coefficient"), 0, top, false, "re"));
            }
            for (name, at, index, lower, field) in [
                ("ceylan_drag_coefficient", 0.1, 0, true, "re"),
                (
                    "haider_levenspiel_shape_drag_coefficient",
                    0.026,
                    1,
                    true,
                    "sphericity",
                ),
                ("ganser_drag_coefficient", 0.1, 1, true, "sphericity"),
                ("kta_pressure_gradient", 0.36, 1, true, "voidage"),
                ("kta_pressure_gradient", 0.42, 1, false, "voidage"),
            ] {
                cases.push((name.to_owned(), index, at, lower, field));
            }
            for (name, index, endpoint, lower, field) in cases {
                let at = <$ty>::from_f64(endpoint);
                let mut args = [1.0, 1.0, 1.0, 1.0, 1.0];
                if field == "voidage" {
                    args[2] = 10.0;
                }
                for bits in [at.to_bits() - 1, at.to_bits(), at.to_bits() + 1] {
                    args[index] = <$ty>::from_bits(bits);
                    let result = call(&name, &args);
                    if (lower && bits < at.to_bits()) || (!lower && bits > at.to_bits()) {
                        let reason = range_reason(field, lower);
                        assert_eq!(
                            result,
                            Err(Error::OutOfRange {
                                name: field,
                                reason
                            }),
                            "{name}"
                        );
                    } else {
                        assert!(result.unwrap().is_finite(), "{name}");
                    }
                }
            }
        }};
    }
    run!(f64);
    run!(f32);
}

// Given each Richardson-Zaki switch, when either typed neighbor is evaluated,
// then the independently evaluated spec branch (including equality) determines n.
#[test]
fn regime_neighbors() {
    macro_rules! run {
        ($ty:ty) => {{
            for switch in [0.2, 1.0, 200.0, 500.0] {
                let at = <$ty>::from_f64(switch);
                for re in [
                    <$ty>::from_bits(at.to_bits() - 1),
                    at,
                    <$ty>::from_bits(at.to_bits() + 1),
                ] {
                    let r = f64::from(re);
                    // Branch thresholds are rounded to the public input type by contract.
                    let expected = if re < <$ty>::from_f64(0.2) {
                        4.65 + 19.5 * 0.125
                    } else if re < 1.0 {
                        (4.35 + 17.5 * 0.125) * libm::pow(r, -0.03)
                    } else if re < 200.0 {
                        (4.45 + 18.0 * 0.125) * libm::pow(r, -0.1)
                    } else if re < 500.0 {
                        4.45 * libm::pow(r, -0.1)
                    } else {
                        2.39
                    };
                    let got = hindered::richardson_zaki_exponent(re, 0.125).unwrap();
                    assert!(
                        (f64::from(got) - expected).abs()
                            <= 16.0 * f64::from(<$ty>::EPSILON) * expected
                    );
                }
            }
        }};
    }
    run!(f64);
    run!(f32);
}

// Given D45's published-coefficient policy, when f32 drag is evaluated,
// then the f64 empirical formula is rounded only at the public result.
#[test]
fn empirical_f32_rounds_once() {
    for re in [0.1371_f32, 0.731, 10.0, 100.0, 999.0] {
        let r = f64::from(re);
        let expected = f32::from_f64(24.0 / r * (1.0 + 0.15 * libm::pow(r, 0.687)));
        let actual = drag_basic::schiller_naumann_drag_coefficient(re).unwrap();
        assert_eq!(actual.to_bits(), expected.to_bits(), "Re={re}");
    }
}

// Given D3.19's physical-admissibility criterion, when the accepted fit is used,
// then its output is a usable bed voidage for both public precisions.
#[test]
fn inertial_voidage_is_physically_admissible() {
    fn check<T: Float>() {
        for p in [0.0715, 0.1, 0.2, 0.5, 1.0] {
            let e = fluidization::wen_yu_voidage_inertial(T::from_f64(p)).unwrap();
            assert!(e > T::ZERO && e < T::ONE, "p={p}");
        }
        for p in [0.01, 0.07] {
            assert!(matches!(
                fluidization::wen_yu_voidage_inertial(T::from_f64(p)),
                Err(Error::OutOfRange {
                    name: "sphericity",
                    ..
                })
            ));
        }
    }
    check::<f32>();
    check::<f64>();
}

// Given fresh bed inputs for both types, when the generated table is replayed, then every bed
// function keeps independent route X evidence and the crate agrees with it within the spec bound.
#[test]
fn bed_rows_keep_independent_x() {
    fn check<T: Float>(precision: &str) {
        let mut per_function = std::collections::BTreeMap::new();
        for line in include_str!("sverif/generated/fresh_points.tsv")
            .lines()
            .skip(2)
        {
            let f: Vec<_> = line.split('\t').collect();
            let bed = ["wen_yu_voidage", "fluidized_bed", "bed_height"]
                .iter()
                .any(|p| f[1].starts_with(p));
            if f[0] != precision || !bed {
                continue;
            }
            let x = common::opt(f[11]).unwrap_or_else(|| panic!("no X evidence: {line}"));
            let a: Vec<_> = f[2..8]
                .iter()
                .filter_map(|v| common::opt(v).map(T::from_f64))
                .collect();
            let y = call(f[1], &a).unwrap().to_f64();
            let bound = common::num(f[10]) * common::eps::<T>() * common::num(f[9]);
            assert!(
                common::within((y - x).abs(), bound + (x - common::num(f[8])).abs()),
                "{line}: {y:e}"
            );
            *per_function.entry(f[1].to_owned()).or_insert(0) += 1;
        }
        assert_eq!(per_function.len(), 4);
        assert!(per_function.values().all(|n| *n >= 6));
    }
    check::<f64>("f64");
    check::<f32>("f32");
}

// Given each present DragLaw, when a root Re is chosen first and the physical inputs are derived
// from it, then the crate recovers that root: force balance Cd Re^2 = 4/3 Ar and the
// reconstruction v = Re mu / (rho_f d) both hold within the inverse bounds, for both types.
fn laws<T: Float>() -> Vec<(&'static str, DragLaw<T>)> {
    let p = T::from_f64(0.731);
    vec![
        ("stokes", DragLaw::Stokes),
        ("oseen", DragLaw::Oseen),
        ("schiller_naumann", DragLaw::SchillerNaumann),
        ("clift_gauvin", DragLaw::CliftGauvin),
        ("haider_levenspiel", DragLaw::HaiderLevenspiel),
        ("morrison", DragLaw::Morrison),
        ("cheng", DragLaw::Cheng),
        ("khan_richardson", DragLaw::KhanRichardson),
        ("swamee_ojha", DragLaw::SwameeOjha),
        ("rouse", DragLaw::Rouse),
        ("engelund_hansen", DragLaw::EngelundHansen),
        ("graf", DragLaw::Graf),
        ("mikhailov_freire", DragLaw::MikhailovFreire),
        ("almedeij", DragLaw::Almedeij),
        (
            "holzer_sommerfeld",
            DragLaw::HolzerSommerfeld {
                sphericity: p,
                crosswise_sphericity: T::from_f64(0.671),
            },
        ),
        (
            "tran_cong",
            DragLaw::TranCong {
                diameter_ratio: T::from_f64(1.371),
                circularity: p,
            },
        ),
        (
            "haider_levenspiel_shape",
            DragLaw::HaiderLevenspielShape { sphericity: p },
        ),
        ("ganser", DragLaw::Ganser { sphericity: p }),
    ]
}
// True when Cd(Re) Re^2 strictly increases on a fine log grid of (0, re_max], so the root is unique.
fn unique_root<T: Float>(law: DragLaw<T>) -> bool {
    let top = law.re_max().to_f64();
    let mut last = 0.0;
    (0..4000).all(|i| {
        let re = top * libm::pow(10.0, -9.0 + 9.0 * f64::from(i) / 3999.0);
        let h = law::drag_coefficient(law, T::from_f64(re))
            .unwrap()
            .to_f64()
            * re
            * re;
        let up = h > last;
        last = h;
        up
    })
}
fn check<T: Float>(tol: f64) {
    let (rho_p, rho_f, mu, g) = (2650.0, 1000.0, 0.001, 9.81);
    for (name, law) in laws::<T>() {
        for fraction in [0.0371, 0.371, 0.731] {
            let re = fraction * law.re_max().to_f64();
            // Known root: h = Cd(Re) Re^2 fixes the diameter through 4/3 Ar = h.
            let cd = law::drag_coefficient(law, T::from_f64(re))
                .unwrap()
                .to_f64();
            let h = cd * re * re;
            let d = libm::cbrt(h * 3.0 * mu * mu / (4.0 * g * rho_f * (rho_p - rho_f)));
            let v = law::settling_velocity(
                law,
                T::from_f64(d),
                T::from_f64(rho_p),
                T::from_f64(rho_f),
                T::from_f64(mu),
                T::from_f64(g),
            )
            .unwrap()
            .to_f64();
            // Velocity reconstruction against the chosen root, using the rounded inputs.
            let d_t = T::from_f64(d).to_f64();
            let back = v * rho_f * d_t / mu;
            // Where Cd Re^2 is not monotone (drag crisis) several roots exist; the force
            // balance below then proves the returned root and this check is skipped.
            if unique_root(law) {
                assert!(
                    (back - re).abs() <= tol * re,
                    "{name} Re {re:e}: reconstructed {back:e}"
                );
            }
            // Force balance at the returned root with the rounded inputs.
            let ar43 = 4.0 / 3.0 * g * d_t * d_t * d_t * rho_f * (rho_p - rho_f) / (mu * mu);
            let cd_back = law::drag_coefficient(law, T::from_f64(back))
                .unwrap()
                .to_f64();
            assert!(
                (cd_back * back * back - ar43).abs() <= 8.0 * tol * ar43,
                "{name} Re {re:e}: balance {:e} vs {ar43:e}",
                cd_back * back * back
            );
        }
    }
}
#[test]
fn every_law_inverse_roots_and_velocities() {
    check::<f64>(1e-9);
    check::<f32>(2e-3);
}

// Argument bases for the edge matrix: (function, valid arguments, domain of each argument).
// The domain comes from the spec text: P positive, N non-negative, F any finite.
const MATRIX: [(&str, [f64; 5], &str); 4] = [
    (
        "stokes_relaxation_time",
        [1e-4, 2650.0, 1e-3, 0.0, 0.0],
        "PPP",
    ),
    (
        "stokes_terminal_velocity",
        [1e-4, 2650.0, 1000.0, 1e-3, 9.81],
        "PPPPP",
    ),
    (
        "stokes_transient_velocity",
        [0.5, 1.0, 0.1, -0.2, 0.0],
        "NPFF",
    ),
    (
        "stokes_transient_distance",
        [0.5, 1.0, 0.1, -0.2, 0.0],
        "NPFF",
    ),
];

// Given one argument set to an extreme, when the function runs, then the spec domain decides.
fn check_extreme<T: Float>(
    function: &str,
    base: &[f64],
    names: &[String],
    at: usize,
    kind: char,
    value: T,
) {
    let mut args: Vec<T> = base[..names.len()]
        .iter()
        .map(|v| T::from_f64(*v))
        .collect();
    args[at] = value;
    let v = value.to_f64();
    let invalid = match kind {
        'P' | 'R' => v <= 0.0,
        'N' => v < 0.0,
        'U' => v <= 0.0 || v > 1.0,
        'O' => v <= 0.0 || v >= 1.0,
        'H' => v < 0.0 || v >= 1.0,
        _ => false,
    };
    let result = call(function, &args);
    let label = format!("{function} {} = {v:e}", names[at]);
    if invalid {
        assert!(
            matches!(result, Err(Error::InvalidInput { name, .. }) if name == names[at]),
            "{label}: {result:?}"
        );
    } else {
        match result {
            Ok(y) => assert!(y.is_finite(), "{label}"),
            // R marks a relational argument: a pair rule may name it or its partner.
            Err(Error::InvalidInput { name, .. })
                if kind == 'R' && names.iter().any(|n| n == name) => {}
            // The terminal spec passes errors of the drag closure through: Stokes names re.
            Err(Error::InvalidInput { name: "re", .. })
                if matches!(
                    function,
                    "terminal_reynolds_number" | "terminal_velocity" | "settling_velocity"
                ) => {}
            Err(Error::InvalidInput { .. }) => panic!("{label}: {result:?}"),
            Err(Error::OutOfRange { name, .. }) => {
                // The terminal spec names its internal Archimedes number ar for a root above re_max.
                let derived =
                    name == "ar" && matches!(function, "terminal_velocity" | "settling_velocity");
                assert!(
                    derived || names.iter().any(|n| n == name),
                    "{label}: {result:?}"
                );
            }
            Err(_) => {}
        }
    }
}

// Given each scalar argument and both types, when negative finite values, signed zeros, the
// smallest subnormal, MIN_POSITIVE and MAX run, then the spec domain decides the named error.
#[test]
fn finite_extreme_matrix() {
    macro_rules! run {
        ($ty:ty) => {{
            let parameters = parameters();
            let values = [
                -1.0,
                -<$ty>::MIN_POSITIVE,
                -<$ty>::MAX,
                -0.0,
                0.0,
                <$ty>::from_bits(1),
                <$ty>::MIN_POSITIVE,
                <$ty>::MAX,
            ];
            for (function, base, domain) in MATRIX {
                let names = &parameters[function];
                assert_eq!(names.len(), domain.len(), "{function}");
                for (index, kind) in domain.chars().enumerate() {
                    for value in values {
                        check_extreme(function, &base, names, index, kind, value);
                    }
                }
            }
        }};
    }
    run!(f64);
    run!(f32);
}

// Given two invalid arguments at once, when each pair runs, then the first in argument order is named.
#[test]
fn invalid_pair_precedence() {
    macro_rules! run {
        ($ty:ty) => {{
            let parameters = parameters();
            for (function, base, _) in MATRIX {
                let names = &parameters[function];
                for i in 0..names.len() {
                    for j in i + 1..names.len() {
                        for (vi, vj) in [(f64::NAN, f64::NAN), (f64::INFINITY, f64::NEG_INFINITY)] {
                            let mut args: Vec<$ty> = base[..names.len()]
                                .iter()
                                .map(|v| <$ty>::from_f64(*v))
                                .collect();
                            args[i] = <$ty>::from_f64(vi);
                            args[j] = <$ty>::from_f64(vj);
                            let result = call(function, &args);
                            assert!(
                                matches!(result, Err(Error::InvalidInput { name, .. })
                                    if name == names[i]),
                                "{function} {} before {}: {result:?}",
                                names[i],
                                names[j]
                            );
                        }
                    }
                }
            }
        }};
    }
    run!(f64);
    run!(f32);
}

// Given the Stokes Reynolds limit, when gravity is scaled just below and above the limit in
// both types, then the independently computed Reynolds number decides the outcome.
#[test]
fn terminal_boundary_neighbors() {
    macro_rules! run {
        ($ty:ty) => {{
            let eps = f64::from(<$ty>::EPSILON);
            let (d, rp, rf, mu) = (1e-4_f64, 2650.0, 1000.0, 1e-3);
            // v = g d^2 (rp - rf) / (18 mu) and Re = rf v d / mu; solve Re = 1 for g.
            let g_edge = 18.0 * mu * mu / (rf * d * d * d * (rp - rf));
            for scale in [-64.0, 64.0] {
                let g = <$ty>::from_f64(g_edge * (1.0 + scale * eps));
                let a = [d, rp, rf, mu].map(<$ty>::from_f64);
                let a64 = a.map(f64::from);
                let v = f64::from(g) * a64[0] * a64[0] * (a64[1] - a64[2]) / (18.0 * a64[3]);
                let re = a64[2] * v * a64[0] / a64[3];
                let got = terminal::stokes_terminal_velocity(a[0], a[1], a[2], a[3], g);
                if scale > 0.0 {
                    assert!(re > 1.0, "{re}");
                    assert!(
                        matches!(
                            got,
                            Err(Error::OutOfRange {
                                name: "diameter",
                                ..
                            })
                        ),
                        "{got:?}"
                    );
                } else {
                    assert!(re < 1.0, "{re}");
                    let y = f64::from(got.unwrap());
                    assert!((y - v).abs() <= 16.0 * eps * v);
                }
            }
        }};
    }
    run!(f64);
    run!(f32);
}

// Given the transient series/closed-form switch at time/tau = 1/2, when both typed neighbors run,
// then both functions match an independent f64 closed form.
#[test]
fn transient_branch_neighbors() {
    macro_rules! run {
        ($ty:ty) => {{
            let eps = f64::from(<$ty>::EPSILON);
            let at = <$ty>::from_f64(0.5);
            for time in [
                <$ty>::from_bits(at.to_bits() - 1),
                at,
                <$ty>::from_bits(at.to_bits() + 1),
            ] {
                let (t, tau, v0, vt) = (f64::from(time), 1.0, 0.75, -0.25);
                let p = -libm::expm1(-t / tau);
                let velocity = v0 * (1.0 - p) + vt * p;
                let distance = vt * t + (v0 - vt) * tau * p;
                let a = [time, 1.0, 0.75, -0.25];
                let got_v = transient::stokes_transient_velocity(a[0], a[1], a[2], a[3]).unwrap();
                let got_d = transient::stokes_transient_distance(a[0], a[1], a[2], a[3]).unwrap();
                assert!((f64::from(got_v) - velocity).abs() <= 16.0 * eps, "{t}");
                assert!((f64::from(got_d) - distance).abs() <= 16.0 * eps, "{t}");
            }
        }};
    }
    run!(f64);
    run!(f32);
}

// Given the KTA and Kozeny-Carman Reynolds limits, when velocity is scaled just across each limit
// in both types, then the independently computed Re' decides OutOfRange.
#[test]
fn packed_bed_derived_neighbors() {
    macro_rules! run {
        ($ty:ty) => {{
            let eps = f64::from(<$ty>::EPSILON);
            // Unit diameter, density and viscosity: Re' = v / (1 - voidage).
            let voidage = 0.4_f64;
            for (function, limit, lower) in [
                ("kta_pressure_gradient", 1.0, true),
                ("kta_pressure_gradient", 1e5, false),
                ("kozeny_carman_pressure_gradient", 10.0, false),
            ] {
                for scale in [-64.0, 64.0] {
                    let e = <$ty>::from_f64(voidage);
                    let v = <$ty>::from_f64(limit * (1.0 - f64::from(e)) * (1.0 + scale * eps));
                    let re = f64::from(v) / (1.0 - f64::from(e));
                    let one = <$ty>::from_f64(1.0);
                    let got = call(function, &[one, e, v, one, one]);
                    let outside = if lower { re < limit } else { re > limit };
                    if outside {
                        assert!(
                            matches!(
                                got,
                                Err(Error::OutOfRange {
                                    name: "velocity",
                                    ..
                                })
                            ),
                            "{function} {scale}: {got:?}"
                        );
                    } else {
                        assert!(got.unwrap().is_finite(), "{function} {scale}");
                    }
                }
            }
        }};
    }
    run!(f64);
    run!(f32);
}

// Given the upper shape-domain boundary 1, when exact 1 and the typed neighbors run, then
// 1 and below are accepted and the neighbor above is rejected with the exact payload.
#[test]
fn shape_upper_neighbors() {
    macro_rules! run {
        ($ty:ty, $precision:literal) => {{
            let parameters = parameters();
            let mut checked = 0;
            for line in include_str!("sverif/generated/fresh_points.tsv")
                .lines()
                .skip(2)
            {
                let f: Vec<_> = line.split('\t').collect();
                let names = &parameters[f[1]];
                let Some(at) = names.iter().position(|n| {
                    matches!(n.as_str(), "sphericity" | "crosswise_sphericity" | "circularity")
                }) else {
                    continue;
                };
                if f[0] != $precision || !f[1].ends_with("drag_coefficient") {
                    continue;
                }
                let mut args: Vec<$ty> = f[2..8]
                    .iter()
                    .filter_map(|v| common::opt(v).map(<$ty>::from_f64))
                    .collect();
                let one = <$ty>::from_f64(1.0);
                args[at] = <$ty>::from_bits(one.to_bits() - 1);
                let below = call(f[1], &args);
                args[at] = one;
                let exact = call(f[1], &args);
                args[at] = <$ty>::from_bits(one.to_bits() + 1);
                let above = call(f[1], &args);
                assert!(below.is_ok() && exact.is_ok(), "{}", f[1]);
                assert!(
                    matches!(above, Err(Error::InvalidInput { name, reason })
                        if name == names[at]
                            && reason == "must be finite, greater than 0 and at most 1"),
                    "{}: {above:?}",
                    f[1]
                );
                checked += 1;
            }
            assert!(checked >= 1);
        }};
    }
    run!(f64, "f64");
    run!(f32, "f32");
}

// Domains of the other functions, in spec argument order: P positive, N non-negative, F any
// finite, U in (0, 1], O in (0, 1), H in [0, 1), R positive and tied to a partner argument.
const DOMAINS: [(&str, &str); 58] = [
    ("wen_yu_voidage_inertial", "U"),
    ("wen_yu_voidage_viscous", "U"),
    ("fluidized_bed_pressure_drop", "PORRP"),
    ("bed_height_at_voidage", "POO"),
    ("stokes_drag_coefficient", "P"),
    ("oseen_drag_coefficient", "P"),
    ("schiller_naumann_drag_coefficient", "P"),
    ("clift_gauvin_drag_coefficient", "P"),
    ("haider_levenspiel_drag_coefficient", "P"),
    ("morrison_drag_coefficient", "P"),
    ("almedeij_drag_coefficient", "P"),
    ("ceylan_drag_coefficient", "P"),
    ("holzer_sommerfeld_drag_coefficient", "PUU"),
    ("tran_cong_drag_coefficient", "PPU"),
    ("engelund_hansen_drag_coefficient", "P"),
    ("graf_drag_coefficient", "P"),
    ("mikhailov_freire_drag_coefficient", "P"),
    ("haider_levenspiel_shape_drag_coefficient", "PU"),
    ("ganser_drag_coefficient", "PU"),
    ("cheng_drag_coefficient", "P"),
    ("khan_richardson_drag_coefficient", "P"),
    ("swamee_ojha_drag_coefficient", "P"),
    ("rouse_drag_coefficient", "P"),
    ("hadamard_rybczynski_factor", "N"),
    ("hadamard_rybczynski_drag_coefficient", "PN"),
    ("hadamard_rybczynski_terminal_velocity", "PRRPNP"),
    ("ergun_minimum_fluidization_reynolds", "NOU"),
    ("wen_yu_minimum_fluidization_reynolds", "N"),
    ("chitester_minimum_fluidization_reynolds", "N"),
    ("grace_minimum_fluidization_reynolds", "N"),
    ("richardson_minimum_fluidization_reynolds", "N"),
    ("saxena_vogel_minimum_fluidization_reynolds", "N"),
    ("babu_minimum_fluidization_reynolds", "N"),
    ("thonglimp_minimum_fluidization_reynolds", "N"),
    ("richardson_zaki_exponent", "NH"),
    ("garside_al_dibouni_exponent", "N"),
    ("rowe_exponent", "N"),
    ("hindered_settling_velocity", "FUN"),
    ("expanded_bed_voidage", "NPP"),
    ("particle_reynolds_number", "FPPP"),
    ("packed_bed_reynolds_number", "FPPPO"),
    ("archimedes_number", "PRRPP"),
    ("ergun_pressure_gradient", "PONPP"),
    ("kta_pressure_gradient", "PONPP"),
    ("kozeny_carman_pressure_gradient", "PONPP"),
    ("ergun_superficial_velocity", "PONPP"),
    ("dimensionless_diameter", "PRRPP"),
    ("dimensionless_velocity", "FRRPP"),
    ("stokes_number", "FPPPP"),
    ("ferguson_church_dimensionless_velocity", "NPP"),
    ("francis_wall_factor", "H"),
    ("haberman_sayre_wall_factor", "H"),
    ("munroe_wall_factor", "H"),
    ("di_felice_wall_factor", "NH"),
    ("terminal_reynolds_number", "N"),
    ("terminal_velocity", "PRRPP"),
    ("drag_coefficient", "P"),
    ("settling_velocity", "PRRPP"),
];

// The first f64 fresh point of a function: a valid base for its edge probes.
fn fresh_base(function: &str) -> Vec<f64> {
    include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(2)
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .find(|f| f[0] == "f64" && f[1] == function)
        .map_or_else(
            || panic!("no fresh point for {function}"),
            |f| f[2..8].iter().filter_map(|v| common::opt(v)).collect(),
        )
}

// A finite value outside the domain of the kind, if the kind has one.
fn finite_invalid(kind: char) -> Option<f64> {
    (kind != 'F').then_some(-1.0)
}

// Given each of the other 58 functions and every scalar argument in both types, when negative
// finite values, signed zeros, the smallest subnormal, MIN_POSITIVE and MAX run, then the result
// is finite or the error names the argument as the spec domain decides.
#[test]
fn finite_extreme_matrix_remaining() {
    macro_rules! run {
        ($ty:ty) => {{
            let parameters = parameters();
            let values = [
                -1.0,
                -<$ty>::MIN_POSITIVE,
                -<$ty>::MAX,
                -0.0,
                0.0,
                <$ty>::from_bits(1),
                <$ty>::MIN_POSITIVE,
                <$ty>::MAX,
            ];
            let mut all: std::collections::BTreeSet<&str> = DOMAINS.iter().map(|d| d.0).collect();
            all.extend(MATRIX.iter().map(|m| m.0));
            assert_eq!(all.len(), parameters.len());
            for (function, domain) in DOMAINS {
                let names = &parameters[function];
                assert_eq!(names.len(), domain.len(), "{function}");
                let base = fresh_base(function);
                for (index, kind) in domain.chars().enumerate() {
                    for value in values {
                        check_extreme(function, &base, names, index, kind, value);
                    }
                }
            }
        }};
    }
    run!(f64);
    run!(f32);
}

// Given two invalid arguments at once in each of the other 58 functions, when each pair runs in
// both types, then the first invalid argument in spec order is named.
#[test]
fn invalid_pair_precedence_remaining() {
    macro_rules! run {
        ($ty:ty) => {{
            let parameters = parameters();
            for (function, domain) in DOMAINS {
                let names = &parameters[function];
                let kinds: Vec<char> = domain.chars().collect();
                let base = fresh_base(function);
                for i in 0..names.len() {
                    for j in i + 1..names.len() {
                        let mut pairs = vec![
                            (f64::NAN, f64::NAN),
                            (f64::INFINITY, f64::NEG_INFINITY),
                            (f64::NEG_INFINITY, f64::NAN),
                        ];
                        if let Some(bad) = finite_invalid(kinds[i]) {
                            pairs.push((bad, f64::NAN));
                            if let Some(bad_j) = finite_invalid(kinds[j]) {
                                pairs.push((bad, bad_j));
                            }
                        }
                        for (vi, vj) in pairs {
                            let mut args: Vec<$ty> =
                                base.iter().map(|v| <$ty>::from_f64(*v)).collect();
                            args[i] = <$ty>::from_f64(vi);
                            args[j] = <$ty>::from_f64(vj);
                            let result = call(function, &args);
                            assert!(
                                matches!(result, Err(Error::InvalidInput { name, .. })
                                    if name == names[i]),
                                "{function} {} = {vi} before {} = {vj}: {result:?}",
                                names[i],
                                names[j]
                            );
                        }
                    }
                }
            }
        }};
    }
    run!(f64);
    run!(f32);
}

// Signed zeros of a shape argument give the exact InvalidInput payload.
fn shape_zero<T: Float>(function: &str, args: &mut [T], at: usize, name: &str) {
    for zero in [-0.0, 0.0] {
        args[at] = T::from_f64(zero);
        let got = call(function, args);
        let Err(Error::InvalidInput {
            name: actual,
            reason,
        }) = got
        else {
            panic!("{function} {name} = {zero}: {got:?}");
        };
        assert_eq!(actual, name, "{function}");
        if name == "diameter_ratio" {
            assert_eq!(reason, "must be finite and greater than 0");
        } else if function.ends_with("drag_coefficient") {
            assert_eq!(reason, "must be finite, greater than 0 and at most 1");
        }
    }
}

// A positive neighbor of 0 is in the domain: a finite value, NoValue, or OutOfRange of the
// argument when the correlation states a range floor above 0.
fn shape_above<T: Float>(function: &str, args: &mut [T], at: usize, name: &str, above: T) {
    // The inertial voidage case is in inertial_voidage_tiny_sphericity_out_of_range.
    let floor = match function {
        "haider_levenspiel_shape_drag_coefficient" => 0.026,
        "ganser_drag_coefficient" => 0.1,
        _ => 0.0,
    };
    args[at] = above;
    let got = call(function, args);
    match got {
        Ok(y) if floor == 0.0 => assert!(y.is_finite(), "{function} {name}"),
        Err(Error::NoValue { .. }) if floor == 0.0 || function == "wen_yu_voidage_inertial" => {}
        Err(Error::OutOfRange { name: actual, .. })
            if floor > 0.0 || function == "wen_yu_voidage_inertial" =>
        {
            assert_eq!(actual, name, "{function}");
        }
        _ => panic!("{function} {name} = {:e}: {got:?}", above.to_f64()),
    }
}

// Given the lower shape-domain boundary 0, when signed zeros and the typed positive neighbors
// run, then zeros give the exact InvalidInput payload and positive neighbors are in the domain.
fn shape_lower<T: Float>(neighbors: [T; 2]) {
    let parameters = parameters();
    let mut checked = 0;
    for (function, _) in DOMAINS {
        for (at, name) in parameters[function].iter().enumerate() {
            let shape = matches!(
                name.as_str(),
                "sphericity" | "crosswise_sphericity" | "circularity" | "diameter_ratio"
            );
            if !shape {
                continue;
            }
            let mut args: Vec<T> = fresh_base(function).into_iter().map(T::from_f64).collect();
            shape_zero(function, &mut args, at, name);
            for above in neighbors {
                shape_above(function, &mut args, at, name, above);
            }
            checked += 1;
        }
    }
    assert!(checked >= 8);
}

#[test]
fn shape_lower_neighbors() {
    shape_lower([f64::from_bits(1), f64::MIN_POSITIVE]);
    shape_lower([f32::from_bits(1), f32::MIN_POSITIVE]);
}

// Given a sphericity far below about 0.0714, when the inertial voidage fit runs in both types,
// then the documented OutOfRange sphericity is returned (D3: also where the f64 smallest
// subnormal and MIN_POSITIVE overflow the fit).
#[test]
fn inertial_voidage_tiny_sphericity_out_of_range() {
    macro_rules! run {
        ($ty:ty) => {{
            for p in [<$ty>::from_bits(1), <$ty>::MIN_POSITIVE] {
                let got = fluidization::wen_yu_voidage_inertial(p);
                assert!(
                    matches!(
                        got,
                        Err(Error::OutOfRange {
                            name: "sphericity",
                            ..
                        })
                    ),
                    "{p:e}: {got:?}"
                );
            }
        }};
    }
    run!(f64);
    run!(f32);
}

/// The test suites in `tests/` that replay generated rows (D7.3). Each suite is listed with its
/// source, so a new suite with a local replay fails `later_suites_call_common_replay`.
const ROW_SUITES: [(&str, &str); 29] = [
    ("bed_voidage", include_str!("bed_voidage.rs")),
    ("drag_basic", include_str!("drag_basic.rs")),
    ("drag_curve", include_str!("drag_curve.rs")),
    ("drag_more_curve", include_str!("drag_more_curve.rs")),
    ("drag_more_shape", include_str!("drag_more_shape.rs")),
    ("drag_more_simple", include_str!("drag_more_simple.rs")),
    ("drag_shape", include_str!("drag_shape.rs")),
    ("drag_simple", include_str!("drag_simple.rs")),
    ("fluid_sphere", include_str!("fluid_sphere.rs")),
    ("fluidization", include_str!("fluidization.rs")),
    ("fluidization_more", include_str!("fluidization_more.rs")),
    ("hindered", include_str!("hindered.rs")),
    ("law", include_str!("law.rs")),
    ("law_more", include_str!("law_more.rs")),
    ("numbers", include_str!("numbers.rs")),
    ("packed_bed", include_str!("packed_bed.rs")),
    ("replay_guard", include_str!("replay_guard.rs")),
    ("settling_numbers", include_str!("settling_numbers.rs")),
    ("terminal", include_str!("terminal.rs")),
    ("transient", include_str!("transient.rs")),
    ("wall_factor", include_str!("wall_factor.rs")),
    ("x34", include_str!("x34.rs")),
    ("uncertain", include_str!("uncertain.rs")),
    ("fortran_foundation", include_str!("fortran_foundation.rs")),
    (
        "cobol_uncertain_part1",
        include_str!("cobol_uncertain_part1.rs"),
    ),
    (
        "cobol_uncertain_part2",
        include_str!("cobol_uncertain_part2.rs"),
    ),
    (
        "cobol_uncertain_coverage",
        include_str!("cobol_uncertain_coverage.rs"),
    ),
    ("sverif", include_str!("sverif.rs")),
    ("fixtures", include_str!("fixtures.rs")),
];
/// The suites in `ROW_SUITES` that replay rows with their own code and not with
/// `common::replay`: a suite that defines a `replay` function or reads `tests/data/`.
fn local_replay_suites() -> Vec<&'static str> {
    ROW_SUITES
        .iter()
        .filter(|(name, source)| {
            let rows = source.contains("fn replay") || source.contains("include_str!(\"data/");
            *name != "sverif"
                && rows
                && (!source.contains("common::replay")
                    || (*name != "replay_guard"
                        && !source.contains("common::replay_data")
                        && source.contains("include_str!(\"data/")))
        })
        .map(|(name, _)| *name)
        .collect()
}
/// Given the row suites, when the scan runs, then it finds the known local replays and no
/// suite in `tests/` is missing from `ROW_SUITES`.
#[test]
fn row_suite_scan_is_complete() {
    let local = local_replay_suites();
    let known = [
        "bed_voidage",
        "drag_more_curve",
        "drag_more_shape",
        "drag_more_simple",
        "fluid_sphere",
        "fluidization_more",
        "law_more",
        "settling_numbers",
        "uncertain",
        "wall_factor",
        "x34",
    ];
    assert!(local.iter().all(|name| known.contains(name)), "{local:?}");
    let names: Vec<_> = ROW_SUITES.iter().map(|(name, _)| *name).collect();
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests");
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "rs") {
            let stem = path.file_stem().unwrap().to_str().unwrap().to_owned();
            let source = std::fs::read_to_string(&path).unwrap();
            let rows = source.contains("fn replay") || source.contains("data/");
            assert!(!rows || names.contains(&stem.as_str()), "unlisted: {stem}");
        }
    }
}
/// D7.3: given each later suite, when it replays rows, then it calls `common::replay`.
/// Supplemental schemas delegate their numerical O replay to `common::replay_value`;
/// their independent X/P checks and error decoders stay in the schema adapters.
#[test]
fn later_suites_call_common_replay() {
    let local = local_replay_suites();
    assert!(local.is_empty(), "local replay in: {local:?}");
}
/// D7.3: given each binding suite, when it replays rows, then it reads the shared generated
/// rows (the binding equivalent of `common::replay`): the fixtures and, where stated in the
/// report, the fresh independent points.
#[test]
fn binding_suites_use_shared_replay() {
    let fixtures = "tests/fixtures/values.tsv";
    let fresh = "tests/sverif/generated/fresh_points.tsv";
    let suites: [(&str, &str, &[&str]); 6] = [
        (
            "capi replay",
            include_str!("../capi/tests/replay.rs"),
            &[fixtures, fresh],
        ),
        (
            "cgo",
            include_str!("../go/cgo/fluidparticlescgo_test.go"),
            &["testdata/fixtures/values", fresh],
        ),
        (
            "pure go",
            include_str!("../go/fluidparticles_test.go"),
            &["values.tsv", "values_f32.tsv"],
        ),
        (
            "ctypes",
            include_str!("../python/tests/test_replay.py"),
            &[fresh],
        ),
        (
            "wasm replay",
            include_str!("../wasm/tests/replay.mjs"),
            &[fresh],
        ),
        (
            "wasm fixtures",
            include_str!("../wasm/examples/fixture_results.rs"),
            &[fixtures],
        ),
    ];
    for (name, source, markers) in suites {
        for marker in markers {
            assert!(source.contains(marker), "{name} does not read {marker}");
        }
    }
}

// Given Reynolds limits that are exact in binary, when each runs at the limit in both types, then
// the limit itself is admissible (D3.6, D3.7).
#[test]
fn packed_bed_exact_limits() {
    macro_rules! run {
        ($ty:ty) => {{
            for (function, voidage, velocity) in [
                ("kta_pressure_gradient", 0.375, 0.625),
                ("kta_pressure_gradient", 0.375, 62500.0),
                ("kozeny_carman_pressure_gradient", 0.5, 5.0),
            ] {
                let a: [$ty; 5] = [1.0, voidage, velocity, 1.0, 1.0];
                let got = call(function, &a);
                assert!(got.is_ok(), "{function} {velocity}: {got:?}");
            }
        }};
    }
    run!(f64);
    run!(f32);
}

// Given the closure Cd = 24/Re, so that Re = Ar/18, when the root is zero, at re_max and above it,
// or re_max is invalid, then the documented value or error follows in both types (D3.8).
#[test]
fn terminal_root_endpoints() {
    macro_rules! run {
        ($ty:ty) => {{
            let solve = |ar: $ty, top: $ty| {
                terminal::terminal_reynolds_number(ar, top, |re: $ty| Ok(24.0 / re))
            };
            assert_eq!(solve(0.0, 1.0), Ok(0.0));
            let root = solve(18.0, 1.0).unwrap();
            assert!((root - 1.0).abs() <= 4.0 * <$ty>::EPSILON, "{root}");
            let above = solve(36.0, 1.0);
            assert!(
                matches!(above, Err(Error::OutOfRange { name: "ar", .. })),
                "{above:?}"
            );
            let bad = solve(18.0, 0.0);
            assert!(
                matches!(bad, Err(Error::InvalidInput { name: "re_max", .. })),
                "{bad:?}"
            );
        }};
    }
    run!(f64);
    run!(f32);
}

// Given the hindered relations at their ends, when voidage is 1, n is 0 or velocity is 0 or the
// terminal velocity, then the forward and inverse domains differ as the spec says (D3.15).
#[test]
fn hindered_endpoints() {
    macro_rules! run {
        ($ty:ty) => {{
            let forward = hindered::hindered_settling_velocity::<$ty>;
            let inverse = hindered::expanded_bed_voidage::<$ty>;
            assert_eq!(forward(-2.0, 1.0, 3.0), Ok(-2.0));
            assert_eq!(forward(2.0, 0.5, 0.0), Ok(2.0));
            assert_eq!(inverse(0.0, 2.0, 3.0), Ok(0.0));
            assert_eq!(inverse(2.0, 2.0, 3.0), Ok(1.0));
            let flat = inverse(1.0, 2.0, 0.0);
            assert!(
                matches!(flat, Err(Error::InvalidInput { name: "n", .. })),
                "{flat:?}"
            );
            let carried = inverse(3.0, 2.0, 3.0);
            assert!(matches!(carried, Err(Error::NoValue { .. })), "{carried:?}");
        }};
    }
    run!(f64);
    run!(f32);
}

/// Given independently generated edge inputs, when both types run, then O values or
/// representability errors agree within the fixed bound, without fitting it to the crate.
#[test]
fn edge_oracle_values() {
    fn run<T: Float>(precision: &str) {
        let mut count = 0;
        for line in include_str!("sverif/generated/edge_points.tsv")
            .lines()
            .skip(2)
        {
            let f: Vec<_> = line.split('\t').collect();
            if f[0] != precision {
                continue;
            }
            let a: Vec<_> = f[2..8]
                .iter()
                .filter_map(|v| common::opt(v).map(T::from_f64))
                .collect();
            let got = call::<T>(f[1], &a);
            if f[8] == "NoValue" {
                assert!(matches!(got, Err(Error::NoValue { .. })), "{line}: {got:?}");
            } else {
                let oracle = common::num(f[9]);
                // Four elementary products/sums may each round in the subnormal range;
                // the absolute allowance covers their half-ulp rounding there.
                let subnormal = T::MIN_POSITIVE.to_f64() * common::eps::<T>();
                let bound =
                    common::num(f[10]) * common::eps::<T>() * oracle.abs() + 2.0 * subnormal;
                let actual = got.unwrap().to_f64();
                assert!(
                    (actual - oracle).abs() <= bound,
                    "{line}: {actual:e}, bound {bound:e}"
                );
            }
            count += 1;
        }
        assert_eq!(count, 39);
    }
    run::<f64>("f64");
    run::<f32>("f32");
}

/// Given the upper shape bound, when the typed neighbor above one is passed, then
/// the error identifies `crosswise_sphericity` in both precisions.
#[test]
fn crosswise_upper_neighbor() {
    for got in [
        drag_shape::holzer_sommerfeld_drag_coefficient(
            1.0_f64,
            0.7,
            f64::from_bits(1.0_f64.to_bits() + 1),
        )
        .map(|_| ()),
        drag_shape::holzer_sommerfeld_drag_coefficient(
            1.0_f32,
            0.7,
            f32::from_bits(1.0_f32.to_bits() + 1),
        )
        .map(|_| ()),
    ] {
        assert!(
            matches!(
                got,
                Err(Error::InvalidInput {
                    name: "crosswise_sphericity",
                    ..
                })
            ),
            "{got:?}"
        );
    }
}

/// Given `mu_particle=0`, `d=rho_fluid=mu=1` and density difference=1, the defining
/// relation gives v=Re=g/12. The typed neighbors of g=12 straddle the Re=1 limit.
#[test]
fn fluid_sphere_terminal_boundary_neighbors() {
    macro_rules! check {
        ($ty:ty) => {{
            let at: $ty = 12.0;
            let below = <$ty>::from_bits(at.to_bits() - 1);
            let above = <$ty>::from_bits(at.to_bits() + 1);
            let one: $ty = 1.0;
            let call =
                |g| drag_shape::hadamard_rybczynski_terminal_velocity(one, 2.0, 1.0, 1.0, 0.0, g);
            assert_eq!(call(at), Ok(1.0));
            assert!(call(below).unwrap() <= 1.0);
            assert!(matches!(
                call(above),
                Err(Error::OutOfRange {
                    name: "diameter",
                    ..
                })
            ));
        }};
    }
    check!(f64);
    check!(f32);
}
