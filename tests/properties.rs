//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.
//!
//! Tolerances: an exact algebraic identity gets `1e-12` (a few rounding steps of `f64`, each `1.1e-16`);
//! a numerical inverse gets the stop tolerance of the root finder, `1e-9`.

use ricemath_fluid_particles::{
    BatchError, DragLaw, Error, batch::*, drag_basic::*, drag_coefficient, drag_curve::*,
    drag_shape::*, drag_simple::*, fluid_particle::*, fluidization::*, hindered::*,
    non_newtonian::*, numbers::*, packed_bed::*, particle_motion::*, random_bed::*,
    settling_velocity, terminal::*, transient::*,
};

/// A named function of one number.
type Curve = (&'static str, fn(f64) -> Result<f64, Error>);

const CASES: u32 = 2000;
const EXACT: f64 = 1e-12;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

#[test]
fn numbers_scale_with_velocity_and_diameter() {
    law(
        1,
        [(0.01, 1.0), (1e-4, 1e-2), (900.0, 1100.0), (5e-4, 5e-3)],
        |[v, d, rho, mu]| {
            let re = particle_reynolds_number(v, d, rho, mu).unwrap();
            close(
                "2v",
                particle_reynolds_number(2.0 * v, d, rho, mu).unwrap(),
                2.0 * re,
                EXACT,
            );
            close(
                "2d",
                particle_reynolds_number(v, 2.0 * d, rho, mu).unwrap(),
                2.0 * re,
                EXACT,
            );
            let ar = archimedes_number(d, 2500.0, rho, mu, 9.81).unwrap();
            close(
                "Ar d^3",
                archimedes_number(2.0 * d, 2500.0, rho, mu, 9.81).unwrap(),
                8.0 * ar,
                EXACT,
            );
        },
    );
}

#[test]
fn packed_bed_reynolds_number_is_the_plain_number_divided_by_one_minus_voidage() {
    law(
        2,
        [
            (0.01, 1.0),
            (1e-4, 1e-2),
            (900.0, 1100.0),
            (5e-4, 5e-3),
            (0.3, 0.6),
        ],
        |[v, d, rho, mu, e]| {
            let plain = particle_reynolds_number(v, d, rho, mu).unwrap();
            let packed = packed_bed_reynolds_number(v, d, rho, mu, e).unwrap();
            assert!(packed > 0.0 && packed.is_finite());
            close("plain / (1 - e)", packed, plain / (1.0 - e), EXACT);
            let more = packed_bed_reynolds_number(v, d, rho, mu, e + 0.05).unwrap();
            assert!(
                more > packed,
                "a higher voidage gives a larger packed number"
            );
        },
    );
}

#[test]
fn stokes_terminal_velocity_scales_with_the_square_of_the_diameter_and_matches_the_reynolds_number()
{
    law(
        3,
        [
            (1e-5, 2e-5),
            (1500.0, 3000.0),
            (900.0, 1100.0),
            (2e-3, 5e-3),
        ],
        |[d, rp, rf, mu]| {
            let v = stokes_terminal_velocity(d, rp, rf, mu, 9.81).unwrap();
            close(
                "4v",
                stokes_terminal_velocity(2.0 * d, rp, rf, mu, 9.81).unwrap(),
                4.0 * v,
                EXACT,
            );
            let ar = archimedes_number(d, rp, rf, mu, 9.81).unwrap();
            let re = particle_reynolds_number(v, d, rf, mu).unwrap();
            close("Re = Ar/18", re, ar / 18.0, EXACT);
            let law_v = settling_velocity(DragLaw::Stokes, d, rp, rf, mu, 9.81).unwrap();
            close("law", law_v, v, EXACT);
        },
    );
}

#[test]
fn terminal_velocity_with_the_stokes_drag_is_the_stokes_velocity() {
    law(
        4,
        [
            (1e-5, 2e-5),
            (1500.0, 3000.0),
            (900.0, 1100.0),
            (2e-3, 5e-3),
        ],
        |[d, rp, rf, mu]| {
            let stokes = stokes_terminal_velocity(d, rp, rf, mu, 9.81).unwrap();
            let v = terminal_velocity(d, rp, rf, mu, 9.81, 1.0, stokes_drag_coefficient).unwrap();
            close("v", v, stokes, 1e-9);
            let ar = archimedes_number(d, rp, rf, mu, 9.81).unwrap();
            let re = terminal_reynolds_number(ar, 1.0, stokes_drag_coefficient).unwrap();
            close("Re", re, ar / 18.0, 1e-9);
        },
    );
}

#[test]
fn transient_velocity_starts_at_v0_and_ends_at_the_terminal_velocity() {
    law(
        5,
        [(0.01, 0.1), (-0.5, 0.5), (0.1, 1.0)],
        |[tau, v0, vt]| {
            close(
                "start",
                stokes_transient_velocity(0.0, tau, v0 + 1.0, vt).unwrap(),
                v0 + 1.0,
                EXACT,
            );
            let late = stokes_transient_velocity(100.0 * tau, tau, v0, vt).unwrap();
            close("end", late, vt, 1e-9);
            let d = stokes_transient_distance(0.0, tau, v0, vt).unwrap();
            assert!(d.abs() <= 1e-15, "distance at time 0 is {d:e}");
            let tau_d = stokes_relaxation_time(1e-4 * tau * 100.0, 2500.0, 1e-3).unwrap();
            close(
                "tau d^2",
                stokes_relaxation_time(2e-4 * tau * 100.0, 2500.0, 1e-3).unwrap(),
                4.0 * tau_d,
                EXACT,
            );
        },
    );
}

#[test]
fn stokes_and_oseen_drag_laws_agree_with_their_formulas_and_order() {
    law(6, [(0.001, 0.4)], |[re]| {
        close(
            "Cd Re = 24",
            stokes_drag_coefficient(re).unwrap() * re,
            24.0,
            EXACT,
        );
        assert!(oseen_drag_coefficient(re).unwrap() > stokes_drag_coefficient(re).unwrap());
        let by_law = drag_coefficient(DragLaw::Stokes, re).unwrap();
        assert_eq!(
            by_law.to_bits(),
            stokes_drag_coefficient(re).unwrap().to_bits()
        );
    });
}

#[test]
fn sphere_drag_curves_fall_with_the_reynolds_number() {
    law(7, [(1.0, 500.0)], |[re]| {
        let more = re * 1.1;
        let curves: [Curve; 4] = [
            ("schiller_naumann", schiller_naumann_drag_coefficient),
            ("clift_gauvin", clift_gauvin_drag_coefficient),
            ("morrison", morrison_drag_coefficient),
            ("haider_levenspiel", haider_levenspiel_drag_coefficient),
        ];
        for (name, curve) in curves {
            let (a, b) = (curve(re).unwrap(), curve(more).unwrap());
            assert!(a > 0.0 && b < a, "{name}: Cd({re}) = {a}, Cd({more}) = {b}");
        }
    });
}

#[test]
fn simple_drag_curves_are_positive_and_fall_with_the_reynolds_number() {
    law(8, [(1.0, 500.0)], |[re]| {
        let more = re * 1.1;
        let curves: [Curve; 3] = [
            ("khan_richardson", khan_richardson_drag_coefficient),
            ("swamee_ojha", swamee_ojha_drag_coefficient),
            ("cheng", cheng_drag_coefficient),
        ];
        for (name, curve) in curves {
            let (a, b) = (curve(re).unwrap(), curve(more).unwrap());
            assert!(a > 0.0 && b < a, "{name}: Cd({re}) = {a}, Cd({more}) = {b}");
        }
    });
}

#[test]
fn drag_shape_laws_hold() {
    law(
        9,
        [(1.0, 100.0), (0.5, 1.0), (0.0, 50.0)],
        |[re, phi, k]| {
            let f = hadamard_rybczynski_factor(k).unwrap();
            assert!((2.0 / 3.0 - 1e-15..=1.0 + 1e-15).contains(&f), "factor {f}");
            let more = hadamard_rybczynski_factor(k + 1.0).unwrap();
            assert!(
                more >= f,
                "the factor does not fall with the viscosity ratio"
            );
            assert!(haider_levenspiel_shape_drag_coefficient(re, phi).unwrap() > 0.0);
            assert!(ganser_drag_coefficient(re, phi).unwrap() > 0.0);
        },
    );
}

#[test]
fn bubble_numbers_scale_with_diameter_and_gravity() {
    law(
        10,
        [(1e-3, 1e-2), (0.02, 0.08), (1000.0, 1.2e0), (1e-3, 9.81)],
        |[d, st, rho, mu]| {
            let eo = eotvos_number(d, 1.2, rho, st, 9.81).unwrap();
            close(
                "Eo d^2",
                eotvos_number(2.0 * d, 1.2, rho, st, 9.81).unwrap(),
                4.0 * eo,
                EXACT,
            );
            close(
                "Eo g",
                eotvos_number(d, 1.2, rho, st, 2.0 * 9.81).unwrap(),
                2.0 * eo,
                EXACT,
            );
            let m = morton_number(rho.max(900.0), 1.2, mu, st, 9.81).unwrap();
            close(
                "Mo g",
                morton_number(rho.max(900.0), 1.2, mu, st, 2.0 * 9.81).unwrap(),
                2.0 * m,
                EXACT,
            );
            let v = mendelson_bubble_velocity(d, 1000.0, st, 9.81).unwrap();
            assert!(v > 0.0);
            let dt = davies_taylor_bubble_velocity(d, 9.81).unwrap();
            close(
                "sqrt law",
                davies_taylor_bubble_velocity(4.0 * d, 9.81).unwrap(),
                2.0 * dt,
                1e-9,
            );
        },
    );
}

#[test]
fn fluidized_bed_laws_hold() {
    law(
        11,
        [(0.2, 2.0), (0.38, 0.5), (0.55, 0.8), (2000.0, 3000.0)],
        |[h, e0, e, rp]| {
            let dp = fluidized_bed_pressure_drop(h, e0, rp, 1000.0, 9.81).unwrap();
            close(
                "dp h",
                fluidized_bed_pressure_drop(2.0 * h, e0, rp, 1000.0, 9.81).unwrap(),
                2.0 * dp,
                EXACT,
            );
            let h1 = bed_height_at_voidage(h, e0, e).unwrap();
            close("mass", h1 * (1.0 - e), h * (1.0 - e0), EXACT);
            close(
                "identity",
                bed_height_at_voidage(h, e0, e0).unwrap(),
                h,
                EXACT,
            );
            let back = bed_height_at_voidage(h1, e, e0).unwrap();
            close("round trip", back, h, EXACT);
        },
    );
}

#[test]
fn minimum_fluidization_reynolds_numbers_grow_with_the_archimedes_number() {
    law(12, [(1e3, 1e6)], |[ar]| {
        let more = ar * 1.5;
        let rows: [Curve; 3] = [
            ("wen_yu", wen_yu_minimum_fluidization_reynolds),
            ("chitester", chitester_minimum_fluidization_reynolds),
            ("grace", grace_minimum_fluidization_reynolds),
        ];
        for (name, f) in rows {
            assert!(
                f(ar).unwrap() > 0.0 && f(more).unwrap() > f(ar).unwrap(),
                "{name} at {ar}"
            );
        }
        let e = ergun_minimum_fluidization_reynolds(ar, 0.4, 0.8).unwrap();
        assert!(ergun_minimum_fluidization_reynolds(more, 0.4, 0.8).unwrap() > e);
    });
}

#[test]
fn hindered_settling_and_expanded_voidage_are_inverse_functions() {
    law(
        13,
        [(0.005, 0.05), (0.2, 0.95), (2.4, 4.65)],
        |[vt, e, n]| {
            let v = hindered_settling_velocity(vt, e, n).unwrap();
            let back = expanded_bed_voidage(v, vt, n).unwrap();
            close("voidage", back, e, 1e-9);
            close(
                "v at e = 1",
                hindered_settling_velocity(vt, 1.0, n).unwrap(),
                vt,
                EXACT,
            );
            assert!(v < vt);
        },
    );
}

#[test]
fn wall_factors_stay_between_zero_and_one_and_fall_with_the_wall_ratio() {
    law(14, [(0.01, 0.2)], |[w]| {
        let rows: [fn(f64) -> Result<f64, Error>; 3] = [
            francis_wall_factor,
            haberman_sayre_wall_factor,
            munroe_wall_factor,
        ];
        for f in rows {
            let (a, b) = (f(w).unwrap(), f(w * 1.2).unwrap());
            assert!(0.0 < b && b < a && a <= 1.0 + 1e-12, "{a} {b}");
        }
        assert!(richardson_zaki_exponent(10.0, w).unwrap() > 0.0);
        assert!(garside_al_dibouni_exponent(10.0 * w).unwrap() > 0.0);
        assert!(rowe_exponent(10.0 * w).unwrap() > 0.0);
    });
}

#[test]
fn power_law_numbers_reduce_to_the_newtonian_ones_at_flow_index_one() {
    law(
        15,
        [(0.01, 0.5), (1e-4, 1e-2), (900.0, 1100.0), (1e-3, 1e-1)],
        |[v, d, rho, k]| {
            let pl = power_law_particle_reynolds_number(v, d, rho, k, 1.0).unwrap();
            close(
                "Re",
                pl,
                particle_reynolds_number(v, d, rho, k).unwrap(),
                1e-9,
            );
            let y = gravity_yield_number(1.0, d, 2500.0, rho, 9.81).unwrap();
            close(
                "yield 1/y",
                gravity_yield_number(2.0, d, 2500.0, rho, 9.81).unwrap(),
                2.0 * y,
                EXACT,
            );
        },
    );
}

#[test]
fn ergun_pressure_gradient_and_velocity_are_inverse_functions() {
    law(
        16,
        [
            (5e-4, 5e-3),
            (0.35, 0.5),
            (0.01, 0.5),
            (900.0, 1100.0),
            (5e-4, 5e-3),
        ],
        |[d, e, v, rho, mu]| {
            let g = ergun_pressure_gradient(d, e, v, rho, mu).unwrap();
            let back = ergun_superficial_velocity(d, e, g, rho, mu).unwrap();
            close("round trip", back, v, 1e-9);
            let g2 = ergun_pressure_gradient(d, e, 2.0 * v, rho, mu).unwrap();
            assert!(
                g2 > 2.0 * g && g2 < 4.0 * g,
                "the gradient grows between linear and square"
            );
            assert!(kozeny_carman_pressure_gradient(d, e, v * 1e-3, rho, mu).unwrap() > 0.0);
        },
    );
}

#[test]
fn random_bed_voidage_stays_between_zero_and_one() {
    law(17, [(0.1, 0.4)], |[r]| {
        for v in [
            random_bed_voidage_jeschar(r).unwrap(),
            random_bed_voidage_dixon(r).unwrap(),
        ] {
            assert!(0.0 < v && v < 1.0, "voidage {v}");
        }
    });
}

#[test]
fn a_trajectory_step_in_a_moving_fluid_without_gravity_keeps_the_relative_rest() {
    law(
        18,
        [(-1.0, 1.0), (-1.0, 1.0), (1e-4, 1e-2)],
        |[ux, uy, dt]| {
            let sphere = SphereInFluid {
                diameter: 1e-3,
                rho_particle: 2500.0,
                rho_fluid: 1000.0,
                mu: 1e-3,
                g: 0.0,
                fluid_velocity: [ux, uy],
            };
            let [x, y, vx, vy] =
                particle_trajectory_step([0.0, 0.0, ux, uy], sphere, dt, stokes_drag_coefficient)
                    .unwrap();
            close("x", x, ux * dt, 1e-9);
            close("y", y, uy * dt, 1e-9);
            close("vx", vx, ux, 1e-9);
            close("vy", vy, uy, 1e-9);
        },
    );
}

#[test]
fn batch_results_equal_the_scalar_results_bit_for_bit() {
    law(19, [(0.01, 1.0), (1.0, 100.0)], |[a, b]| {
        let mut out = [Ok(0.0), Ok(0.0)];
        let call: Result<(), BatchError> = stokes_drag_coefficient_batch(&[a, b], &mut out);
        call.unwrap();
        let want = [stokes_drag_coefficient(a), stokes_drag_coefficient(b)];
        assert_eq!(out, want);
    });
}
