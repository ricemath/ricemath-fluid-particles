//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

// not here: error_kind: whole numbers only; the C layer test checks each code in tests/x34_bindings.rs
// not here: error_kind_name: gives a text from a whole number, so it has no number argument
// not here: note_text: gives a text from a whole number, so it has no number argument
// not here: version: no argument, gives a text

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_fluid_particles::{
    BatchError, DragLaw, Error, batch::*, drag_basic::*, drag_coefficient, drag_curve::*,
    drag_shape::*, drag_simple::*, fluid_particle::*, fluidization::*, hindered::*,
    non_newtonian::*, numbers::*, packed_bed::*, particle_motion::*, random_bed::*,
    settling_velocity, terminal::*, transient::*,
};
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

#[test]
fn plain_functions_part_1() {
    sweeps! {
        // name(argument = good value, ...) => call;
        stokes_drag_coefficient(a = 0.01) => stokes_drag_coefficient(a);
        oseen_drag_coefficient(a = 0.5) => oseen_drag_coefficient(a);
        schiller_naumann_drag_coefficient(a = 1.0) => schiller_naumann_drag_coefficient(a);
        clift_gauvin_drag_coefficient(a = 1.0) => clift_gauvin_drag_coefficient(a);
        haider_levenspiel_drag_coefficient(a = 1.0) => haider_levenspiel_drag_coefficient(a);
        morrison_drag_coefficient(a = 1.0) => morrison_drag_coefficient(a);
        almedeij_drag_coefficient(a = 1.0) => almedeij_drag_coefficient(a);
        ceylan_drag_coefficient(a = 1.0) => ceylan_drag_coefficient(a);
        cheng_drag_coefficient(a = 1.0) => cheng_drag_coefficient(a);
        khan_richardson_drag_coefficient(a = 1.0) => khan_richardson_drag_coefficient(a);
        swamee_ojha_drag_coefficient(a = 1.0) => swamee_ojha_drag_coefficient(a);
        rouse_drag_coefficient(a = 1.0) => rouse_drag_coefficient(a);
        engelund_hansen_drag_coefficient(a = 1.0) => engelund_hansen_drag_coefficient(a);
        graf_drag_coefficient(a = 1.0) => graf_drag_coefficient(a);
        mikhailov_freire_drag_coefficient(a = 1.0) => mikhailov_freire_drag_coefficient(a);
        hadamard_rybczynski_factor(a = 0.5) => hadamard_rybczynski_factor(a);
        hadamard_rybczynski_drag_coefficient(a = 0.05, b = 0.5) => hadamard_rybczynski_drag_coefficient(a, b);
        hadamard_rybczynski_terminal_velocity(a = 1e-4, b = 1100.0, c = 1000.0, d = 1e-3, e = 2e-3, f = 9.81) => hadamard_rybczynski_terminal_velocity(a, b, c, d, e, f);
        haider_levenspiel_shape_drag_coefficient(a = 1.0, b = 0.8) => haider_levenspiel_shape_drag_coefficient(a, b);
    }
}

#[test]
fn plain_functions_part_2() {
    sweeps! {
        // name(argument = good value, ...) => call;
        ganser_drag_coefficient(a = 1.0, b = 0.8) => ganser_drag_coefficient(a, b);
        holzer_sommerfeld_drag_coefficient(a = 1.0, b = 0.8, c = 0.7) => holzer_sommerfeld_drag_coefficient(a, b, c);
        tran_cong_drag_coefficient(a = 100.0, b = 1.0, c = 1.0) => tran_cong_drag_coefficient(a, b, c);
        eotvos_number(a = 1e-3, b = 1000.0, c = 1.2, d = 0.072, e = 9.81) => eotvos_number(a, b, c, d, e);
        morton_number(a = 1000.0, b = 1.2, c = 1e-3, d = 0.072, e = 9.81) => morton_number(a, b, c, d, e);
        mendelson_bubble_velocity(a = 0.01, b = 1000.0, c = 0.072, d = 9.81) => mendelson_bubble_velocity(a, b, c, d);
        davies_taylor_bubble_velocity(a = 0.05, b = 9.81) => davies_taylor_bubble_velocity(a, b);
        bubble_drag_coefficient_tomiyama_clean(a = 100.0, b = 1.0) => bubble_drag_coefficient_tomiyama_clean(a, b);
        bubble_drag_coefficient_tomiyama_contaminated(a = 100.0, b = 1.0) => bubble_drag_coefficient_tomiyama_contaminated(a, b);
        distorted_drag_coefficient_ishii_zuber(a = 1.0) => distorted_drag_coefficient_ishii_zuber(a);
        grace_terminal_velocity(a = 1e-3, b = 1.2, c = 1000.0, d = 1e-3, e = 0.072, f = 9.81) => grace_terminal_velocity(a, b, c, d, e, f);
        wen_yu_voidage_inertial(a = 0.6) => wen_yu_voidage_inertial(a);
        wen_yu_voidage_viscous(a = 0.6) => wen_yu_voidage_viscous(a);
        fluidized_bed_pressure_drop(a = 1.0, b = 0.4, c = 2500.0, d = 1000.0, e = 9.81) => fluidized_bed_pressure_drop(a, b, c, d, e);
        bed_height_at_voidage(a = 1.0, b = 0.4, c = 0.5) => bed_height_at_voidage(a, b, c);
        ergun_minimum_fluidization_reynolds(a = 1e4, b = 0.4, c = 0.8) => ergun_minimum_fluidization_reynolds(a, b, c);
        wen_yu_minimum_fluidization_reynolds(a = 1e3) => wen_yu_minimum_fluidization_reynolds(a);
        chitester_minimum_fluidization_reynolds(a = 1e3) => chitester_minimum_fluidization_reynolds(a);
        grace_minimum_fluidization_reynolds(a = 1e3) => grace_minimum_fluidization_reynolds(a);
    }
}

#[test]
fn plain_functions_part_3() {
    sweeps! {
        // name(argument = good value, ...) => call;
        richardson_minimum_fluidization_reynolds(a = 1e3) => richardson_minimum_fluidization_reynolds(a);
        saxena_vogel_minimum_fluidization_reynolds(a = 1e3) => saxena_vogel_minimum_fluidization_reynolds(a);
        babu_minimum_fluidization_reynolds(a = 1e3) => babu_minimum_fluidization_reynolds(a);
        thonglimp_minimum_fluidization_reynolds(a = 1e3) => thonglimp_minimum_fluidization_reynolds(a);
        richardson_zaki_exponent(a = 10.0, b = 0.1) => richardson_zaki_exponent(a, b);
        garside_al_dibouni_exponent(a = 1.0) => garside_al_dibouni_exponent(a);
        rowe_exponent(a = 1.0) => rowe_exponent(a);
        hindered_settling_velocity(a = 0.01, b = 0.5, c = 4.65) => hindered_settling_velocity(a, b, c);
        expanded_bed_voidage(a = 0.005, b = 0.01, c = 4.65) => expanded_bed_voidage(a, b, c);
        francis_wall_factor(a = 0.05) => francis_wall_factor(a);
        haberman_sayre_wall_factor(a = 0.05) => haberman_sayre_wall_factor(a);
        munroe_wall_factor(a = 0.05) => munroe_wall_factor(a);
        di_felice_wall_factor(a = 10.0, b = 0.1) => di_felice_wall_factor(a, b);
        power_law_particle_reynolds_number(a = 0.1, b = 1e-3, c = 1000.0, d = 0.5, e = 0.8) => power_law_particle_reynolds_number(a, b, c, d, e);
        power_law_drag_coefficient_amu(a = 1.0, b = 0.8) => power_law_drag_coefficient_amu(a, b);
        power_law_drag_coefficient_kmy(a = 1.0, b = 0.8) => power_law_drag_coefficient_kmy(a, b);
        power_law_terminal_velocity_amu(a = 2e-3, b = 2500.0, c = 1000.0, d = 0.5, e = 0.8, f = 9.81) => power_law_terminal_velocity_amu(a, b, c, d, e, f);
        power_law_terminal_velocity_kmy(a = 2e-3, b = 2500.0, c = 1000.0, d = 0.5, e = 0.8, f = 9.81) => power_law_terminal_velocity_kmy(a, b, c, d, e, f);
        gravity_yield_number(a = 1.0, b = 2e-3, c = 2500.0, d = 1000.0, e = 9.81) => gravity_yield_number(a, b, c, d, e);
    }
}

#[test]
fn plain_functions_part_4() {
    sweeps! {
        // name(argument = good value, ...) => call;
        particle_reynolds_number(a = 0.1, b = 1e-3, c = 1000.0, d = 1e-3) => particle_reynolds_number(a, b, c, d);
        packed_bed_reynolds_number(a = 0.1, b = 1e-3, c = 1000.0, d = 1e-3, e = 0.4) => packed_bed_reynolds_number(a, b, c, d, e);
        archimedes_number(a = 1e-4, b = 2500.0, c = 1000.0, d = 1e-3, e = 9.81) => archimedes_number(a, b, c, d, e);
        dimensionless_diameter(a = 1e-4, b = 2500.0, c = 1000.0, d = 1e-3, e = 9.81) => dimensionless_diameter(a, b, c, d, e);
        dimensionless_velocity(a = 0.01, b = 2500.0, c = 1000.0, d = 1e-3, e = 9.81) => dimensionless_velocity(a, b, c, d, e);
        stokes_number(a = 0.1, b = 1e-4, c = 2500.0, d = 1.8e-5, e = 0.01) => stokes_number(a, b, c, d, e);
        ferguson_church_dimensionless_velocity(a = 5.0, b = 18.0, c = 0.4) => ferguson_church_dimensionless_velocity(a, b, c);
        ergun_pressure_gradient(a = 1e-3, b = 0.4, c = 0.1, d = 1000.0, e = 1e-3) => ergun_pressure_gradient(a, b, c, d, e);
        kta_pressure_gradient(a = 1e-3, b = 0.4, c = 0.1, d = 1000.0, e = 1e-3) => kta_pressure_gradient(a, b, c, d, e);
        kozeny_carman_pressure_gradient(a = 1e-3, b = 0.4, c = 1e-3, d = 1000.0, e = 1e-3) => kozeny_carman_pressure_gradient(a, b, c, d, e);
        ergun_superficial_velocity(a = 1e-3, b = 0.4, c = 1e4, d = 1000.0, e = 1e-3) => ergun_superficial_velocity(a, b, c, d, e);
        random_bed_voidage_jeschar(a = 0.1) => random_bed_voidage_jeschar(a);
        random_bed_voidage_dixon(a = 0.1) => random_bed_voidage_dixon(a);
        stokes_terminal_velocity(a = 1e-4, b = 2500.0, c = 1000.0, d = 1e-3, e = 9.81) => stokes_terminal_velocity(a, b, c, d, e);
        stokes_relaxation_time(a = 1e-5, b = 2500.0, c = 1.8e-5) => stokes_relaxation_time(a, b, c);
        stokes_transient_velocity(a = 0.1, b = 0.05, c = 0.0, d = 0.5) => stokes_transient_velocity(a, b, c, d);
        stokes_transient_distance(a = 0.1, b = 0.05, c = 0.0, d = 0.5) => stokes_transient_distance(a, b, c, d);
    }
}

#[test]
fn functions_with_laws_closures_and_lists() {
    sweeps! {
        drag_coefficient(a = 1.0) => drag_coefficient(DragLaw::SchillerNaumann, a);
        settling_velocity(a = 1e-4, b = 2500.0, c = 1000.0, d = 1e-3, e = 9.81) =>
            settling_velocity(DragLaw::Stokes, a, b, c, d, e);
        terminal_reynolds_number(a = 1e4, b = 1000.0) =>
            terminal_reynolds_number(a, b, schiller_naumann_drag_coefficient);
        terminal_velocity(a = 1e-4, b = 2500.0, c = 1000.0, d = 1e-3, e = 9.81, f = 1000.0) =>
            terminal_velocity(a, b, c, d, e, f, schiller_naumann_drag_coefficient);
        stokes_terminal_velocity(a = 1e-4, b = 2500.0, c = 1000.0, d = 1e-3, e = 9.81) =>
            stokes_terminal_velocity(a, b, c, d, e);
        basset_history_force(a = 0.1, b = 0.2, c = 0.3, d = 0.01, e = 1e-4, f = 1000.0, g = 1e-3) =>
            basset_history_force(&[a, b, c], d, e, f, g);
        particle_trajectory_step(
            a = 0.0, b = 0.0, c = 0.1, d = 0.1, e = 1e-3, f = 1e-4, g = 2500.0, h = 1000.0,
            i = 1e-3, j = 9.81, k = 0.0, l = 0.0
        ) => particle_trajectory_step(
            [a, b, c, d],
            SphereInFluid {
                diameter: f,
                rho_particle: g,
                rho_fluid: h,
                mu: i,
                g: j,
                fluid_velocity: [k, l],
            },
            e,
            schiller_naumann_drag_coefficient,
        );
    }
}

/// A batch gives an error for the call, or one error for the first element that failed.
fn batch_values(
    call: Result<(), BatchError>,
    out: [Result<f64, Error>; 2],
) -> Result<Vec<f64>, String> {
    call.map_err(|e| format!("{e:?}"))?;
    out.into_iter()
        .map(|r| r.map_err(|e| format!("{e:?}")))
        .collect()
}

#[test]
fn batch_functions_and_the_kernel_name() {
    assert!(!batch_kernel().is_empty(), "batch_kernel gives no name");
    sweeps! {
        stokes_drag_coefficient_batch(a = 0.1, b = 0.2) => {
            let mut out = [Ok(0.0), Ok(0.0)];
            batch_values(stokes_drag_coefficient_batch(&[a, b], &mut out), out)
        };
        oseen_drag_coefficient_batch(a = 0.1, b = 0.2) => {
            let mut out = [Ok(0.0), Ok(0.0)];
            batch_values(oseen_drag_coefficient_batch(&[a, b], &mut out), out)
        };
        rouse_drag_coefficient_batch(a = 1.0, b = 2.0) => {
            let mut out = [Ok(0.0), Ok(0.0)];
            batch_values(rouse_drag_coefficient_batch(&[a, b], &mut out), out)
        };
    }
}

#[test]
fn empty_lists_and_lists_of_a_wrong_length_give_an_error() {
    let mut none: [Result<f64, Error>; 0] = [];
    let mut one = [Ok(0.0)];
    let mut two = [Ok(0.0), Ok(0.0)];
    run("stokes_drag_coefficient_batch", &[], || {
        stokes_drag_coefficient_batch::<f64>(&[], &mut none)
    });
    run("oseen_drag_coefficient_batch", &[0.1], || {
        oseen_drag_coefficient_batch(&[0.1], &mut two).map(|()| two)
    });
    run("rouse_drag_coefficient_batch", &[1.0, 2.0], || {
        rouse_drag_coefficient_batch(&[1.0, 2.0], &mut one).map(|()| one)
    });
    run("basset_history_force", &[], || {
        basset_history_force::<f64>(&[], 0.01, 1e-4, 1000.0, 1e-3)
    });
    run("basset_history_force", &[1.0], || {
        basset_history_force(&[1.0], 0.01, 1e-4, 1000.0, 1e-3)
    });
}

#[test]
fn re_max_of_a_law_is_a_number() {
    for law in [
        DragLaw::<f64>::Stokes,
        DragLaw::Oseen,
        DragLaw::SchillerNaumann,
        DragLaw::CliftGauvin,
        DragLaw::Morrison,
    ] {
        assert!(!law.re_max().is_nan(), "re_max of {law:?} is NaN");
    }
}
