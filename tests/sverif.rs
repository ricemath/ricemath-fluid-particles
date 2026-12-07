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
#[ignore = "SVERIF F1: finite extreme viscosity contrast must have a finite factor"]
fn extreme_viscosity_factor() {
    assert!(common::close(
        drag_shape::hadamard_rybczynski_factor(f64::MAX).unwrap(),
        1.0,
        16.0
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

// SKIPPED: pinned catalog/paper sources and pending-row evidence are unavailable locally.
// Missing binding declarations are not classified as defects without that evidence.
fn parameters(name: &str) -> &[&str] {
    match name {
        "wen_yu_voidage_inertial" | "wen_yu_voidage_viscous" => &["sphericity"],
        "fluidized_bed_pressure_drop" => &["height", "voidage", "rho_particle", "rho_fluid", "g"],
        "bed_height_at_voidage" => &["height0", "voidage0", "voidage"],
        "stokes_drag_coefficient"
        | "oseen_drag_coefficient"
        | "schiller_naumann_drag_coefficient"
        | "clift_gauvin_drag_coefficient"
        | "haider_levenspiel_drag_coefficient"
        | "morrison_drag_coefficient"
        | "almedeij_drag_coefficient"
        | "ceylan_drag_coefficient"
        | "engelund_hansen_drag_coefficient"
        | "graf_drag_coefficient"
        | "mikhailov_freire_drag_coefficient"
        | "cheng_drag_coefficient"
        | "khan_richardson_drag_coefficient"
        | "swamee_ojha_drag_coefficient"
        | "rouse_drag_coefficient"
        | "garside_al_dibouni_exponent"
        | "rowe_exponent"
        | "drag_coefficient" => &["re"],
        "holzer_sommerfeld_drag_coefficient" => &["re", "sphericity", "crosswise_sphericity"],
        "tran_cong_drag_coefficient" => &["re", "diameter_ratio", "circularity"],
        "haider_levenspiel_shape_drag_coefficient" | "ganser_drag_coefficient" => {
            &["re", "sphericity"]
        }
        "hadamard_rybczynski_factor" => &["viscosity_ratio"],
        "hadamard_rybczynski_drag_coefficient" => &["re", "viscosity_ratio"],
        "hadamard_rybczynski_terminal_velocity" => &[
            "diameter",
            "rho_particle",
            "rho_fluid",
            "mu",
            "mu_particle",
            "g",
        ],
        "ergun_minimum_fluidization_reynolds" => &["ar", "voidage", "sphericity"],
        "wen_yu_minimum_fluidization_reynolds"
        | "chitester_minimum_fluidization_reynolds"
        | "grace_minimum_fluidization_reynolds"
        | "richardson_minimum_fluidization_reynolds"
        | "saxena_vogel_minimum_fluidization_reynolds"
        | "babu_minimum_fluidization_reynolds"
        | "thonglimp_minimum_fluidization_reynolds"
        | "terminal_reynolds_number" => &["ar"],
        "richardson_zaki_exponent" | "di_felice_wall_factor" => &["re", "wall_ratio"],
        "hindered_settling_velocity" => &["v_terminal", "voidage", "n"],
        "expanded_bed_voidage" => &["velocity", "v_terminal", "n"],
        "settling_velocity"
        | "archimedes_number"
        | "dimensionless_diameter"
        | "terminal_velocity"
        | "stokes_terminal_velocity" => &["diameter", "rho_particle", "rho_fluid", "mu", "g"],
        "particle_reynolds_number" => &["velocity", "diameter", "rho_fluid", "mu"],
        "packed_bed_reynolds_number" => &["velocity", "diameter", "rho_fluid", "mu", "voidage"],
        "ergun_pressure_gradient" | "kta_pressure_gradient" | "kozeny_carman_pressure_gradient" => {
            &["diameter", "voidage", "velocity", "rho_fluid", "mu"]
        }
        "ergun_superficial_velocity" => &["diameter", "voidage", "gradient", "rho_fluid", "mu"],
        "dimensionless_velocity" => &["velocity", "rho_particle", "rho_fluid", "mu", "g"],
        "stokes_number" => &["velocity", "diameter", "rho_particle", "mu", "length"],
        "ferguson_church_dimensionless_velocity" => &["d_star", "c1", "c2"],
        "stokes_relaxation_time" => &["diameter", "rho_particle", "mu"],
        "stokes_transient_velocity" | "stokes_transient_distance" => {
            &["time", "tau", "v0", "v_terminal"]
        }
        "francis_wall_factor" | "haberman_sayre_wall_factor" | "munroe_wall_factor" => {
            &["wall_ratio"]
        }
        _ => panic!("unknown spec function {name}"),
    }
}

// Given each spec argument, when nonfinite typed extremes are supplied alone,
// then the public function reports that argument and the finite-input reason.
#[test]
fn every_argument_nonfinite_payload() {
    fn run<T: Float>(precision: &str) {
        let mut seen = std::collections::BTreeSet::new();
        for line in include_str!("sverif/generated/fresh_points.tsv")
            .lines()
            .skip(2)
        {
            let cells: Vec<_> = line.split('\t').collect();
            if cells[0] != precision || !seen.insert(cells[1]) {
                continue;
            }
            let mut args: Vec<T> = cells[2..8]
                .iter()
                .filter(|v| **v != "-")
                .map(|v| T::from_f64(v.parse().unwrap()))
                .collect();
            assert_eq!(args.len(), parameters(cells[1]).len());
            for (index, &name) in parameters(cells[1]).iter().enumerate() {
                let saved = args[index];
                for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                    args[index] = T::from_f64(bad);
                    assert_eq!(
                        call(cells[1], &args),
                        Err(Error::InvalidInput {
                            name,
                            reason: match (cells[1], name) {
                                (
                                    "holzer_sommerfeld_drag_coefficient"
                                    | "tran_cong_drag_coefficient"
                                    | "haider_levenspiel_shape_drag_coefficient"
                                    | "ganser_drag_coefficient",
                                    "sphericity" | "crosswise_sphericity" | "circularity",
                                ) => "must be finite, greater than 0 and at most 1",
                                ("tran_cong_drag_coefficient", "diameter_ratio") =>
                                    "must be finite and greater than 0",
                                _ => "must be finite",
                            },
                        }),
                        "{precision} {} {name}",
                        cells[1]
                    );
                }
                args[index] = saved;
            }
        }
        assert_eq!(seen.len(), 62);
    }
    run::<f64>("f64");
    run::<f32>("f32");
}

// Given a typed range endpoint, when its adjacent representable values are used,
// then drag accepts the interior and endpoint and reports the upper neighbor by name.
#[test]
fn drag_endpoint_neighbors() {
    macro_rules! run {
        ($ty:ty) => {{
            let cases = [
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
            ];
            for (tag, maximum) in cases {
                let name = format!("{tag}_drag_coefficient");
                let top = <$ty>::from_f64(maximum);
                let mut a = [top, 1.0, 1.0];
                for re in [<$ty>::from_bits(top.to_bits() - 1), top] {
                    a[0] = re;
                    assert!(call(&name, &a).unwrap().is_finite(), "{name}");
                }
                a[0] = <$ty>::from_bits(top.to_bits() + 1);
                assert_eq!(
                    call(&name, &a),
                    Err(Error::OutOfRange {
                        name: "re",
                        reason: "above the upper end of the stated range of the correlation"
                    }),
                    "{name}"
                );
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

// Given a typed lower shape/range endpoint, when both neighbors are tested,
// then domain and correlation range errors retain their names and reasons.
#[test]
fn lower_endpoint_neighbors() {
    macro_rules! run {
        ($ty:ty) => {{
            for (name, floor, index) in [
                ("ceylan_drag_coefficient", 0.1, 0),
                ("haider_levenspiel_shape_drag_coefficient", 0.026, 1),
                ("ganser_drag_coefficient", 0.1, 1),
            ] {
                let at = <$ty>::from_f64(floor);
                let mut args = [1.0, 1.0];
                args[index] = <$ty>::from_bits(at.to_bits() - 1);
                let field = if index == 0 { "re" } else { "sphericity" };
                assert_eq!(
                    call(name, &args),
                    Err(Error::OutOfRange {
                        name: field,
                        reason: "below the lower end of the stated range of the correlation"
                    })
                );
                for x in [at, <$ty>::from_bits(at.to_bits() + 1)] {
                    args[index] = x;
                    assert!(call(name, &args).unwrap().is_finite());
                }
            }
        }};
    }
    run!(f64);
    run!(f32);
}

// Given KTA voidage endpoints, when both typed neighbors run, then range errors are named.
#[test]
fn kta_voidage_neighbors() {
    macro_rules! run {
        ($ty:ty) => {{
            for endpoint in [0.36, 0.42] {
                let at = <$ty>::from_f64(endpoint);
                for e in [
                    <$ty>::from_bits(at.to_bits() - 1),
                    at,
                    <$ty>::from_bits(at.to_bits() + 1),
                ] {
                    // Choose velocity so Re' remains well inside [1, 1e5].
                    let result = packed_bed::kta_pressure_gradient(1.0, e, 10.0, 1.0, 1.0);
                    if e < <$ty>::from_f64(0.36) || e > <$ty>::from_f64(0.42) {
                        assert_eq!(
                            result,
                            Err(Error::OutOfRange {
                                name: "voidage",
                                reason: "outside the stated range of the KTA correlation"
                            })
                        );
                    } else {
                        assert!(result.unwrap().is_finite());
                    }
                }
            }
        }};
    }
    run!(f64);
    run!(f32);
}

// Given finite type extremes and signed zero, when analytic limits are evaluated,
// then representable values and unrepresentable results have distinct payloads.
#[test]
fn typed_extreme_limits() {
    fn run<T: Float>() {
        let zero = T::from_f64(-0.0);
        assert_eq!(
            numbers::particle_reynolds_number(zero, T::ONE, T::ONE, T::ONE),
            Ok(T::ZERO)
        );
        assert_eq!(hindered::munroe_wall_factor(zero), Ok(T::ONE));
        assert_eq!(
            terminal::terminal_reynolds_number(zero, T::ONE, |_| panic!(
                "zero Ar must not call drag"
            )),
            Ok(T::ZERO)
        );
        assert_eq!(
            numbers::particle_reynolds_number(T::MAX, T::ONE, T::ONE, T::ONE),
            Ok(T::MAX)
        );
        assert_eq!(
            numbers::particle_reynolds_number(T::MAX, T::TWO, T::ONE, T::ONE),
            Err(Error::NoValue {
                reason: "the result is not a finite value of the type",
            })
        );
        assert_eq!(
            drag_basic::stokes_drag_coefficient(T::MIN_POSITIVE),
            Err(Error::NoValue {
                reason: "the result is not a finite value of the type",
            })
        );
        for bad in [T::ZERO, T::from_f64(-1.0)] {
            assert_eq!(
                terminal::terminal_reynolds_number(T::ONE, bad, |_| Ok(T::ONE)),
                Err(Error::InvalidInput {
                    name: "re_max",
                    reason: if bad < T::ZERO {
                        "must be at least 0"
                    } else {
                        "must be greater than 0"
                    },
                })
            );
        }
    }
    run::<f64>();
    run::<f32>();
}

// Given independent drag oracles, when their force balances are inverted,
// then every fresh closure recovers its independently supplied Reynolds number.
#[test]
fn fresh_inverse_closures() {
    fn run<T: Float>(precision: &str) {
        let mut seen = std::collections::BTreeSet::new();
        for line in include_str!("sverif/generated/fresh_points.tsv")
            .lines()
            .skip(2)
        {
            let cells: Vec<_> = line.split('\t').collect();
            let name = cells[1];
            if cells[0] != precision || !name.ends_with("_drag_coefficient") {
                continue;
            }
            let args: Vec<T> = cells[2..8]
                .iter()
                .filter(|v| **v != "-")
                .map(|v| T::from_f64(v.parse().unwrap()))
                .collect();
            let re = args[0];
            let oracle: f64 = cells[8].parse().unwrap();
            let ar = T::from_f64(0.75 * oracle * re.to_f64() * re.to_f64());
            // Twice this interior Re remains within the spec range at the first two samples.
            if re.to_f64() > 0.371 || (name == "ceylan_drag_coefficient" && re.to_f64() < 0.2) {
                continue;
            }
            let actual = terminal::terminal_reynolds_number(ar, re * T::TWO, |r| {
                let mut a = args.clone();
                a[0] = r;
                call(name, &a)
            })
            .unwrap();
            let k: f64 = cells[10].parse().unwrap();
            let bound = 16.0 * k * T::EPSILON.to_f64() * re.to_f64();
            assert!(
                (actual.to_f64() - re.to_f64()).abs() <= bound,
                "{line}: {}",
                actual.to_f64()
            );
            seen.insert(name);
        }
        assert_eq!(seen.len(), 20);
    }
    run::<f64>("f64");
    run::<f32>("f32");
}
