//! The uncertain forms of the transient functions.

use super::{stokes_relaxation_time, stokes_transient_distance, stokes_transient_velocity};
use crate::float::Float;
use crate::uncertain::{self, Dual, Measured, Propagated, Uncertain, UncertainError};

const RANGE_POSITIVE: (f64, f64) = (0.0, f64::INFINITY);
const RANGE_ANY: (f64, f64) = (f64::NEG_INFINITY, f64::INFINITY);

pub(super) fn stokes_relaxation_time_u<T: Float>(
    diameter: Measured<T>,
    rho_particle: Measured<T>,
    mu: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [diameter, rho_particle, mu];
    Ok(relaxation_run(
        m.map(Measured::value),
        m.map(Measured::std_dev),
        None,
        false,
    )?
    .output)
}

pub(super) fn stokes_relaxation_time_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    relaxation_run(values, std_dev, correlation, true)
}

fn relaxation_run<T: Float>(
    values: [T; 3],
    sd: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
    full: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [d, rp, mu] = values;
    uncertain::run(
        stokes_relaxation_time(d, rp, mu),
        (values, sd, correlation),
        full,
        ["diameter", "rho_particle", "mu"],
        [RANGE_POSITIVE; 3],
        &|x, _sd, _l| {
            let [d, rp, mu] = Dual::vars(x);
            Ok((rp * d * (d / mu) * Dual::cst(1.0 / 18.0), None))
        },
    )
}

fn transient_dual(x: [f64; 4], distance: bool) -> Dual<4> {
    let [time, tau, v0, vt] = x;
    let xx = time / tau;
    let e = libm::exp(-xx);
    let p = -libm::expm1(-xx);
    let velocity = stokes_transient_velocity(time, tau, v0, vt).unwrap_or(f64::NAN);
    if distance {
        let value = stokes_transient_distance(time, tau, v0, vt).unwrap_or(f64::NAN);
        let dv0 = stokes_transient_distance(time, tau, 1.0, 0.0).unwrap_or(f64::NAN);
        let dvt = stokes_transient_distance(time, tau, 0.0, 1.0).unwrap_or(f64::NAN);
        Dual {
            v: value,
            d: [velocity, (v0 - vt) * (p - xx * e), dv0, dvt],
        }
    } else {
        let slope = (vt - v0) * e;
        Dual {
            v: velocity,
            d: [slope / tau, -slope * xx / tau, e, p],
        }
    }
}

macro_rules! transient_pair {
    ($u:ident, $prop:ident, $run:ident, $plain:ident, $dist:expr, $what:expr) => {
        pub(super) fn $u<T: Float>(
            time: Measured<T>,
            tau: Measured<T>,
            v0: Measured<T>,
            v_terminal: Measured<T>,
        ) -> Result<Uncertain<T>, UncertainError> {
            let m = [time, tau, v0, v_terminal];
            Ok($run(
                m.map(Measured::value),
                m.map(Measured::std_dev),
                None,
                false,
            )?
            .output)
        }

        pub(super) fn $prop<T: Float>(
            values: [T; 4],
            std_dev: [T; 4],
            correlation: Option<[[T; 4]; 4]>,
        ) -> Result<Propagated<T, 4>, UncertainError> {
            $run(values, std_dev, correlation, true)
        }

        fn $run<T: Float>(
            values: [T; 4],
            sd: [T; 4],
            correlation: Option<[[T; 4]; 4]>,
            full: bool,
        ) -> Result<Propagated<T, 4>, UncertainError> {
            let [time, tau, v0, vt] = values;
            uncertain::run(
                $plain(time, tau, v0, vt),
                (values, sd, correlation),
                full,
                ["time", "tau", "v0", "v_terminal"],
                [RANGE_POSITIVE, RANGE_POSITIVE, RANGE_ANY, RANGE_ANY],
                &|x, _sd, _l| Ok((transient_dual(x, $dist), None)),
            )
        }
    };
}

transient_pair!(
    stokes_transient_velocity_u,
    stokes_transient_velocity_propagate,
    transient_velocity_run,
    stokes_transient_velocity,
    false,
    "Stokes transient velocity"
);
transient_pair!(
    stokes_transient_distance_u,
    stokes_transient_distance_propagate,
    transient_distance_run,
    stokes_transient_distance,
    true,
    "Stokes transient distance"
);
