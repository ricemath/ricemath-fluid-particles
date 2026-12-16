//! X34: non-Newtonian fluids, bubbles and drops, random-bed voidage, Basset force and
//! trajectory, against `tests/data/x34.tsv` (mpmath and scipy, `tools/oracle/gen_x34.py`).

use ricemath_fluid_particles::fluid_particle as fp;
use ricemath_fluid_particles::non_newtonian as nn;
use ricemath_fluid_particles::particle_motion::{
    SphereInFluid, basset_history_force, particle_trajectory_step,
};
use ricemath_fluid_particles::random_bed as rb;
use ricemath_fluid_particles::{Error, Float, schiller_naumann_drag_coefficient};

fn scalar<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    match name {
        "re_pl" => nn::power_law_particle_reynolds_number(a[0], a[1], a[2], a[3], a[4]),
        "cd_amu" => nn::power_law_drag_coefficient_amu(a[0], a[1]),
        "cd_kmy" => nn::power_law_drag_coefficient_kmy(a[0], a[1]),
        "vt_amu" => nn::power_law_terminal_velocity_amu(a[0], a[1], a[2], a[3], a[4], a[5]),
        "vt_kmy" => nn::power_law_terminal_velocity_kmy(a[0], a[1], a[2], a[3], a[4], a[5]),
        "yield" => nn::gravity_yield_number(a[0], a[1], a[2], a[3], a[4]),
        "eotvos" => fp::eotvos_number(a[0], a[1], a[2], a[3], a[4]),
        "morton" => fp::morton_number(a[0], a[1], a[2], a[3], a[4]),
        "mendelson" => fp::mendelson_bubble_velocity(a[0], a[1], a[2], a[3]),
        "davies_taylor" => fp::davies_taylor_bubble_velocity(a[0], a[1]),
        "tom_clean" => fp::bubble_drag_coefficient_tomiyama_clean(a[0], a[1]),
        "tom_dirty" => fp::bubble_drag_coefficient_tomiyama_contaminated(a[0], a[1]),
        "ishii_zuber" => fp::distorted_drag_coefficient_ishii_zuber(a[0]),
        "grace" => fp::grace_terminal_velocity(a[0], a[1], a[2], a[3], a[4], a[5]),
        "jeschar" => rb::random_bed_voidage_jeschar(a[0]),
        "dixon" => rb::random_bed_voidage_dixon(a[0]),
        "basset" => basset_history_force(&a[4..], a[0], a[1], a[2], a[3]),
        _ => panic!("unknown row {name}"),
    }
}

fn close<T: Float>(got: T, want: f64, tolerance: f64, line: &str) {
    let error = (got.to_f64() - want).abs();
    assert!(
        error <= tolerance * want.abs().max(1e-12),
        "{line}: got {got}"
    );
}

fn trajectory<T: Float>(a: &[f64]) -> [T; 4] {
    let v: [T; 8] = core::array::from_fn(|i| T::from_f64(a[i]));
    let steps = 2000_u32;
    let dt = v[7] / T::from_f64(f64::from(steps));
    let sphere = SphereInFluid {
        diameter: v[0],
        rho_particle: v[1],
        rho_fluid: v[2],
        mu: v[3],
        g: v[4],
        fluid_velocity: [v[5], v[6]],
    };
    let mut state = [T::ZERO; 4];
    for _ in 0..steps {
        state = particle_trajectory_step(state, sphere, dt, schiller_naumann_drag_coefficient)
            .unwrap();
    }
    state
}

fn replay<T: Float>(tolerance: f64, path_tolerance: f64) {
    let mut count = 0;
    for line in include_str!("data/x34.tsv").lines() {
        if line.starts_with('#') {
            continue;
        }
        let mut fields = line.split('\t');
        let name = fields.next().unwrap();
        let raw: Vec<f64> = fields
            .next()
            .unwrap()
            .split(',')
            .map(|s| s.parse().unwrap())
            .collect();
        let want: Vec<f64> = fields.map(|s| s.parse().unwrap()).collect();
        if name == "path" {
            for (got, want) in trajectory::<T>(&raw).into_iter().zip(&want) {
                close(got, *want, path_tolerance, line);
            }
        } else {
            let args: Vec<T> = raw.iter().map(|v| T::from_f64(*v)).collect();
            close(scalar(name, &args).unwrap(), want[0], tolerance, line);
        }
        count += 1;
    }
    assert_eq!(count, 85);
}

#[test]
fn replay_f64() {
    replay::<f64>(1e-13, 1e-8);
}

#[test]
fn replay_f32() {
    replay::<f32>(3e-5, 2e-3);
}

#[test]
fn errors_name_the_argument() {
    fn name(result: Result<f64, Error>) -> &'static str {
        match result {
            Err(Error::InvalidInput { name, .. } | Error::OutOfRange { name, .. }) => name,
            other => panic!("expected an input error, got {other:?}"),
        }
    }
    assert_eq!(name(scalar("cd_amu", &[1.5, 0.5])), "re");
    assert_eq!(name(scalar("cd_kmy", &[0.5, 1.5])), "flow_index");
    assert_eq!(name(scalar("cd_amu", &[0.5, 0.05])), "flow_index");
    assert_eq!(
        name(scalar("vt_amu", &[0.1, 2500.0, 1000.0, 1.0, 1.0, 9.81])),
        "diameter"
    );
    assert_eq!(
        name(scalar("vt_kmy", &[0.001, 900.0, 1000.0, 1.0, 0.5, 9.81])),
        "rho_particle"
    );
    assert_eq!(name(scalar("jeschar", &[0.6])), "diameter_ratio");
    assert_eq!(name(scalar("dixon", &[0.0])), "diameter_ratio");
    assert_eq!(name(scalar("tom_clean", &[1.0, -1.0])), "eotvos");
    assert_eq!(
        name(scalar("grace", &[0.05, 1.2, 998.0, 0.001, 0.072, 9.81])),
        "diameter"
    );
    assert_eq!(
        name(scalar("basset", &[0.01, 0.001, 1000.0, 0.001, 1.0])),
        "relative_velocity"
    );
    assert_eq!(
        name(scalar(
            "basset",
            &[0.01, 0.001, 1000.0, 0.001, 1.0, f64::NAN]
        )),
        "relative_velocity"
    );
}

/// Given equal particle and fluid density and no relative motion, when stepped, then at rest.
#[test]
fn neutral_particle_stays_at_rest() {
    let sphere = SphereInFluid {
        diameter: 1e-3_f64,
        rho_particle: 1000.0,
        rho_fluid: 1000.0,
        mu: 1e-3,
        g: 9.81,
        fluid_velocity: [0.0; 2],
    };
    let state = particle_trajectory_step(
        [0.0; 4],
        sphere,
        0.1,
        schiller_naumann_drag_coefficient,
    );
    assert_eq!(state, Ok([0.0; 4]));
}
