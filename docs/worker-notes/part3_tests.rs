
// ---- Part 3: fluidization fits, hindered settling and non-Newtonian functions ----
use ricemath_fluid_particles::hindered::*;
use ricemath_fluid_particles::non_newtonian::*;

macro_rules! replay3 {
    ($($name:ident: $plain:ident, $u:ident, $prop:ident, $idx:tt;)*) => {$(
        #[test]
        fn $name() {
            replay!($plain, $u, $prop, $idx);
        }
    )*};
}

replay3! {
    part3_replay_saxena_vogel: saxena_vogel_minimum_fluidization_reynolds, saxena_vogel_minimum_fluidization_reynolds_u, saxena_vogel_minimum_fluidization_reynolds_propagate, [0];
    part3_replay_babu: babu_minimum_fluidization_reynolds, babu_minimum_fluidization_reynolds_u, babu_minimum_fluidization_reynolds_propagate, [0];
    part3_replay_thonglimp: thonglimp_minimum_fluidization_reynolds, thonglimp_minimum_fluidization_reynolds_u, thonglimp_minimum_fluidization_reynolds_propagate, [0];
    part3_replay_richardson_zaki: richardson_zaki_exponent, richardson_zaki_exponent_u, richardson_zaki_exponent_propagate, [0, 1];
    part3_replay_garside: garside_al_dibouni_exponent, garside_al_dibouni_exponent_u, garside_al_dibouni_exponent_propagate, [0];
    part3_replay_rowe: rowe_exponent, rowe_exponent_u, rowe_exponent_propagate, [0];
    part3_replay_hindered_settling: hindered_settling_velocity, hindered_settling_velocity_u, hindered_settling_velocity_propagate, [0, 1, 2];
    part3_replay_expanded_bed: expanded_bed_voidage, expanded_bed_voidage_u, expanded_bed_voidage_propagate, [0, 1, 2];
    part3_replay_francis: francis_wall_factor, francis_wall_factor_u, francis_wall_factor_propagate, [0];
    part3_replay_haberman: haberman_sayre_wall_factor, haberman_sayre_wall_factor_u, haberman_sayre_wall_factor_propagate, [0];
    part3_replay_munroe: munroe_wall_factor, munroe_wall_factor_u, munroe_wall_factor_propagate, [0];
    part3_replay_di_felice: di_felice_wall_factor, di_felice_wall_factor_u, di_felice_wall_factor_propagate, [0, 1];
    part3_replay_power_law_reynolds: power_law_particle_reynolds_number, power_law_particle_reynolds_number_u, power_law_particle_reynolds_number_propagate, [0, 1, 2, 3, 4];
    part3_replay_drag_amu: power_law_drag_coefficient_amu, power_law_drag_coefficient_amu_u, power_law_drag_coefficient_amu_propagate, [0, 1];
    part3_replay_drag_kmy: power_law_drag_coefficient_kmy, power_law_drag_coefficient_kmy_u, power_law_drag_coefficient_kmy_propagate, [0, 1];
    part3_replay_terminal_amu: power_law_terminal_velocity_amu, power_law_terminal_velocity_amu_u, power_law_terminal_velocity_amu_propagate, [0, 1, 2, 3, 4, 5];
}

fn warned(r: &Result<Uncertain<f64>, UncertainError>) -> Option<&'static str> {
    r.as_ref().unwrap().warning.map(|w| w.input)
}
fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}
fn unavailable(r: &Result<Uncertain<f64>, UncertainError>) -> bool {
    matches!(r, Err(UncertainError::Unavailable(_)))
}

fn mc_std(mean: f64, sd: f64, state: &mut u64, f: impl Fn(f64) -> f64) -> f64 {
    let (mut sum, mut squares) = (0.0, 0.0);
    for _ in 0..30_000 {
        let v = f(mean + sd * normal(state));
        sum += v;
        squares += v * v;
    }
    (squares / 30_000.0 - (sum / 30_000.0).powi(2)).sqrt()
}

#[test]
fn part3_richardson_zaki_corner_has_warning_and_monte_carlo_floor() {
    let mut state = 0x0123_4567_89ab_cdef;
    // At wall_ratio 0 the regimes 200..500 and 0.2..1 meet without a step only at 200.
    let (mean, sd) = (199.8, 0.5);
    let r = richardson_zaki_exponent_u(m(mean, sd), Measured::exact(0.0));
    assert_eq!(warned(&r), Some("re"));
    let mc = mc_std(mean, sd, &mut state, |re| {
        richardson_zaki_exponent(re, 0.0).unwrap()
    });
    assert!(r.unwrap().std_dev >= 0.99 * mc);
    // Linked inputs: the full gradient of one side is used, never a mix.
    let c = [[1.0, 0.7], [0.7, 1.0]];
    let p = richardson_zaki_exponent_propagate([199.8, 0.0], [0.5, 0.001], Some(c)).unwrap();
    assert!(p.output.warning.is_some() && p.output.std_dev > 0.0);
}

#[test]
fn part3_richardson_zaki_jumps_are_unavailable_and_far_points_are_clean() {
    for (re, w) in [(0.2, 0.1), (1.0, 0.1), (500.0, 0.1), (200.0, 0.1)] {
        let r = richardson_zaki_exponent_u(m(re, re * 0.01), m(w, 0.001));
        assert!(unavailable(&r), "re={re}");
        let p = richardson_zaki_exponent_propagate([re, w], [re * 0.01, 0.001], None);
        assert!(matches!(p, Err(UncertainError::Unavailable(_))));
    }
    let far = richardson_zaki_exponent_u(m(50.0, 0.5), m(0.1, 0.001));
    assert_eq!(warned(&far), None);
    // Exact inputs have no seam to cross.
    let exact = richardson_zaki_exponent_u(Measured::exact(1.0), m(0.1, 0.001)).unwrap();
    assert_eq!(exact.warning, None);
    let zero = richardson_zaki_exponent_u(Measured::exact(1.0), Measured::exact(0.1)).unwrap();
    assert_eq!(zero.std_dev.to_bits(), 0);
}

#[test]
fn part3_near_limit_names_each_input_with_a_range() {
    assert_eq!(
        warned(&garside_al_dibouni_exponent_u(m(0.01, 0.01))),
        Some("re")
    );
    assert_eq!(warned(&rowe_exponent_u(m(0.01, 0.01))), Some("re"));
    assert_eq!(
        warned(&francis_wall_factor_u(m(0.99, 0.01))),
        Some("wall_ratio")
    );
    assert_eq!(
        warned(&haberman_sayre_wall_factor_u(m(0.99, 0.01))),
        Some("wall_ratio")
    );
    assert_eq!(
        warned(&munroe_wall_factor_u(m(0.99, 0.01))),
        Some("wall_ratio")
    );
    assert_eq!(
        warned(&di_felice_wall_factor_u(m(5.0, 0.1), m(0.99, 0.01))),
        Some("wall_ratio")
    );
    assert_eq!(
        warned(&hindered_settling_velocity_u(
            m(1.0, 0.01),
            m(0.99, 0.01),
            m(3.0, 0.01)
        )),
        Some("voidage")
    );
    assert_eq!(
        warned(&expanded_bed_voidage_u(
            m(0.99, 0.01),
            m(1.0, 0.0),
            m(3.0, 0.01)
        )),
        Some("velocity")
    );
    assert_eq!(
        warned(&power_law_drag_coefficient_amu_u(m(0.99, 0.01), m(0.8, 0.001))),
        Some("re")
    );
    assert_eq!(
        warned(&power_law_drag_coefficient_kmy_u(m(0.5, 0.001), m(0.11, 0.01))),
        Some("flow_index")
    );
    assert_eq!(
        warned(&power_law_terminal_velocity_amu_u(
            m(0.001, 0.0),
            m(1000.5, 0.5),
            m(1000.0, 0.0),
            m(10.0, 0.0),
            m(0.8, 0.0),
            m(9.81, 0.0)
        )),
        Some("rho_particle")
    );
    // A nominal value outside the range is an error, as in the plain call.
    assert!(matches!(
        garside_al_dibouni_exponent_u(m(-1.0, 0.1)),
        Err(UncertainError::Plain(_))
    ));
    assert!(matches!(
        munroe_wall_factor_u(m(f64::NAN, 0.0)),
        Err(UncertainError::Plain(_))
    ));
    assert!(matches!(
        munroe_wall_factor_u(Measured::new(0.5, -1.0).unwrap_or(Measured::exact(0.5))),
        Ok(_)
    ));
}

#[test]
fn part3_no_slope_points() {
    // A power at 0 has an infinite slope: unavailable for an uncertain input and for the
    // full gradient, but the plain value with std_dev 0 when the input is exact.
    assert!(unavailable(&garside_al_dibouni_exponent_u(m(0.0, 0.1))));
    assert!(garside_al_dibouni_exponent_propagate([0.0], [0.0], None).is_err());
    let exact = garside_al_dibouni_exponent_u(Measured::exact(0.0)).unwrap();
    assert_eq!(exact.std_dev.to_bits(), 0);
    assert_eq!(
        exact.value.to_bits(),
        garside_al_dibouni_exponent(0.0).unwrap().to_bits()
    );
    // |velocity|^(2 - n) with n = 1 is |velocity|: no single slope within 2 sd of 0.
    let near_zero = power_law_particle_reynolds_number_u(
        m(0.001, 0.001),
        m(0.01, 0.0),
        m(1000.0, 0.0),
        m(10.0, 0.0),
        m(1.0, 0.0),
    );
    assert!(unavailable(&near_zero));
    // With n < 1 the slope is 0 at 0, a single value.
    let smooth = power_law_particle_reynolds_number_u(
        m(0.0, 0.001),
        m(0.01, 0.0),
        m(1000.0, 0.0),
        m(10.0, 0.0),
        m(0.8, 0.0),
    )
    .unwrap();
    assert_eq!(smooth.std_dev.to_bits(), 0);
    // Expanded bed at velocity 0 with n > 1: infinite slope, unavailable.
    assert!(unavailable(&expanded_bed_voidage_u(
        m(0.0, 0.01),
        m(1.0, 0.0),
        m(3.0, 0.0)
    )));
    assert!(
        expanded_bed_voidage_u(Measured::exact(0.0), m(1.0, 0.01), m(3.0, 0.0)).is_ok()
    );
}

#[test]
fn part3_fixed_seed_monte_carlo_with_correlated_inputs() {
    let mut state = 0x5eed_0003_1234_5678;
    for (mean, sd) in [(5.0, 0.05), (20.0, 0.2)] {
        let r = di_felice_wall_factor_u(m(mean, sd), Measured::exact(0.1)).unwrap();
        let mc = mc_std(mean, sd, &mut state, |re| {
            di_felice_wall_factor(re, 0.1).unwrap()
        });
        close(r.std_dev, mc, 0.02);
    }
    let r = garside_al_dibouni_exponent_u(m(10.0, 0.1)).unwrap();
    let mc = mc_std(10.0, 0.1, &mut state, |re| {
        garside_al_dibouni_exponent(re).unwrap()
    });
    close(r.std_dev, mc, 0.02);
    let r = power_law_drag_coefficient_amu_u(m(0.1, 0.001), Measured::exact(0.8)).unwrap();
    let mc = mc_std(0.1, 0.001, &mut state, |re| {
        power_law_drag_coefficient_amu(re, 0.8).unwrap()
    });
    close(r.std_dev, mc, 0.02);
    // Correlated voidage and exponent: sd of v * e^n.
    let c = [[1.0, 0.0, 0.0], [0.0, 1.0, -0.6], [0.0, -0.6, 1.0]];
    let p = hindered_settling_velocity_propagate([1.0, 0.5, 3.0], [0.0, 0.01, 0.05], Some(c))
        .unwrap();
    let (mut sum, mut squares) = (0.0, 0.0);
    for _ in 0..30_000 {
        let (z1, z2) = (normal(&mut state), normal(&mut state));
        let v = hindered_settling_velocity(
            1.0,
            0.5 + 0.01 * z1,
            3.0 + 0.05 * (-0.6 * z1 + 0.8 * z2),
        )
        .unwrap();
        sum += v;
        squares += v * v;
    }
    let mc = (squares / 30_000.0 - (sum / 30_000.0).powi(2)).sqrt();
    close(p.output.std_dev, mc, 0.03);
}
