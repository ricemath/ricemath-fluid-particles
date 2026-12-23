//! The uncertain forms of the transient functions.

use super::{stokes_relaxation_time, stokes_transient_distance, stokes_transient_velocity};
use crate::float::Float;
use crate::uncertain::{self, Dual, Measured, Propagated, Uncertain, UncertainError};

const RANGE_POSITIVE: (f64, f64) = (0.0, f64::INFINITY);
const RANGE_ANY: (f64, f64) = (f64::NEG_INFINITY, f64::INFINITY);

/// The Stokes relaxation time with measured inputs: value, std_dev and warning.
///
/// # Usage
/// The value has the bits of the plain result. The standard deviation is first order, in the
/// unit of the result. A `near_limit` warning names an input whose two-standard-deviation
/// interval leaves its range.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite names its input.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{transient::stokes_relaxation_time_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = stokes_relaxation_time_u(m(1e-4), m(2650.0), m(1e-3)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`stokes_relaxation_time_propagate`]
pub fn stokes_relaxation_time_u<T: Float>(
    diameter: Measured<T>,
    rho_particle: Measured<T>,
    mu: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [diameter, rho_particle, mu];
    Ok(relaxation_run(m.map(Measured::value), m.map(Measured::std_dev), None, false)?.output)
}

/// The Stokes relaxation time with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// The correlation matrix defaults to the identity and must be symmetric, with unit diagonal and
/// positive semidefinite. The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::transient::stokes_relaxation_time_propagate;
/// let v: [f64; 3] = [1e-4, 2650.0, 1e-3];
/// let p = stokes_relaxation_time_propagate(v, v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`stokes_relaxation_time_u`]
pub fn stokes_relaxation_time_propagate<T: Float>(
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

/// Value and gradient of the transient velocity or distance in the order time, tau, v0, v_terminal.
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
        #[doc = concat!("The ", $what, " with measured inputs: value, std_dev and warning.")]
        ///
        /// # Usage
        /// The value has the bits of the plain result. The standard deviation is first order, in the
        /// unit of the result. Arguments follow the plain function: time, tau, v0, v_terminal.
        /// A `near_limit` warning names an input whose two-standard-deviation interval leaves its range
        /// (`time` at 0, `tau` at 0).
        /// # Errors
        /// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite names its input.
        /// Precision: derivatives use f64, rounded once for f32 results.
        /// # Examples
        /// ```
        #[doc = concat!("use ricemath_fluid_particles::{transient::", stringify!($u), ", uncertain::Measured};")]
        /// let m = |v: f64| Measured::new(v, 0.001).unwrap();
        #[doc = concat!("let r = ", stringify!($u), "(m(0.05), m(0.01), m(-0.5), m(0.02)).unwrap();")]
        /// assert!(r.std_dev > 0.0);
        /// ```
        /// # See also
        #[doc = concat!("[`", stringify!($prop), "`]")]
        pub fn $u<T: Float>(
            time: Measured<T>,
            tau: Measured<T>,
            v0: Measured<T>,
            v_terminal: Measured<T>,
        ) -> Result<Uncertain<T>, UncertainError> {
            let m = [time, tau, v0, v_terminal];
            Ok($run(m.map(Measured::value), m.map(Measured::std_dev), None, false)?.output)
        }

        #[doc = concat!("The ", $what, " with the full gradient and optional correlations in plain-input order.")]
        ///
        /// # Usage
        /// The correlation matrix defaults to the identity and must be symmetric, with unit diagonal and
        /// positive semidefinite. The gradient holds the partial derivative of every input, also of an exact one.
        /// # Errors
        /// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
        /// Precision: derivatives use f64, rounded once for f32 results.
        /// # Examples
        /// ```
        #[doc = concat!("use ricemath_fluid_particles::transient::", stringify!($prop), ";")]
        #[doc = concat!("let p = ", stringify!($prop), "([0.05_f64, 0.01, -0.5, 0.02], [0.001; 4], None).unwrap();")]
        /// assert!(p.output.std_dev > 0.0);
        /// ```
        /// # See also
        #[doc = concat!("[`", stringify!($u), "`]")]
        pub fn $prop<T: Float>(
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
