//! The uncertain forms of the shape drag functions.
//!
//! Every derivative is exact (forward mode on the formula of the plain function). The value is
//! the plain result. A sphericity of exactly 1 has an infinite slope in the Ganser and
//! Holzer-Sommerfeld shape factors (a power below 1 of zero); it is unavailable there for an
//! input with a standard deviation, and in the `_propagate` forms.

use super::{
    GANSER_RE_MAX, GANSER_SPHERICITY_MIN, HAIDER_LEVENSPIEL_SHAPE_RE_MAX,
    HAIDER_LEVENSPIEL_SHAPE_SPHERICITY_MIN, HOLZER_SOMMERFELD_RE_MAX, TRAN_CONG_RE_MAX,
    ganser_drag_coefficient, haider_levenspiel_shape_drag_coefficient,
    hadamard_rybczynski_drag_coefficient, hadamard_rybczynski_factor,
    hadamard_rybczynski_terminal_velocity, holzer_sommerfeld_drag_coefficient,
    tran_cong_drag_coefficient,
};
use crate::drag_basic::STOKES_RE_MAX;
use crate::float::Float;
use crate::uncertain::{self, Dual, Measured, Propagated, Uncertain, UncertainError, Warning};

type Core<const N: usize> = Result<(Dual<N>, Option<Warning>), UncertainError>;
const NO_UPPER: f64 = f64::INFINITY;
const LN10: f64 = core::f64::consts::LN_10;

macro_rules! shape_pair {
    (
        $u:ident, $prop:ident, $run:ident, $plain:ident, $n:literal, [$($arg:ident),+],
        $ranges:expr, $core:ident, $example:literal
    ) => {
        /// The function of the same name without `_u`, with measured inputs: value, std_dev and warning.
        ///
        /// # Usage
        /// The value has the bits of the plain result. The standard deviation is first order, in the
        /// unit of the result. Arguments follow the plain function, each as one measured number.
        /// A `near_limit` warning names an input whose two-standard-deviation interval leaves its range.
        /// # Errors
        /// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite names its
        /// input. An output without a single finite derivative is unavailable, with the input named.
        /// Precision: derivatives use f64, rounded once for f32 results.
        /// # Examples
        /// ```
        #[doc = concat!("use ricemath_fluid_particles::{drag_shape::", stringify!($u), ", uncertain::Measured};")]
        #[doc = concat!("let [", stringify!($($arg),+), "] = ", $example, ".map(|x| Measured::new(x, 0.001 * x).unwrap());")]
        #[doc = concat!("let r = ", stringify!($u), "(", stringify!($($arg),+), ").unwrap();")]
        /// assert!(r.std_dev > 0.0);
        /// ```
        /// # See also
        #[doc = concat!("[`", stringify!($prop), "`]")]
        pub fn $u<T: Float>($($arg: Measured<T>),+) -> Result<Uncertain<T>, UncertainError> {
            let m = [$($arg),+];
            Ok($run(m.map(Measured::value), m.map(Measured::std_dev), None, false)?.output)
        }

        /// The function of the same name without `_propagate`, with the full gradient and optional correlations.
        ///
        /// # Usage
        /// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults to the
        /// identity and must be symmetric, with unit diagonal and positive semidefinite. The gradient
        /// holds the partial derivative of every input, also of an exact one.
        /// # Errors
        /// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
        /// Precision: derivatives use f64, rounded once for f32 results.
        /// # Examples
        /// ```
        #[doc = concat!("use ricemath_fluid_particles::drag_shape::", stringify!($prop), ";")]
        #[doc = concat!("let v = ", $example, ";")]
        #[doc = concat!("let p = ", stringify!($prop), "(v, v.map(|x| 0.001 * x), None).unwrap();")]
        /// assert!(p.output.std_dev > 0.0);
        /// ```
        /// # See also
        #[doc = concat!("[`", stringify!($u), "`]")]
        pub fn $prop<T: Float>(
            values: [T; $n],
            std_dev: [T; $n],
            correlation: Option<[[T; $n]; $n]>,
        ) -> Result<Propagated<T, $n>, UncertainError> {
            $run(values, std_dev, correlation, true)
        }

        fn $run<T: Float>(
            values: [T; $n],
            sd: [T; $n],
            correlation: Option<[[T; $n]; $n]>,
            full: bool,
        ) -> Result<Propagated<T, $n>, UncertainError> {
            let [$($arg),+] = values;
            uncertain::run(
                $plain($($arg),+),
                (values, sd, correlation),
                full,
                [$(stringify!($arg)),+],
                $ranges,
                &|x, sd, l| $core(x, sd, l, full, [$(stringify!($arg)),+]),
            )
        }
    };
}

// A power below 1 of the shape term at sphericity 1 has an infinite slope.
fn guard_one(x: f64, sd: f64, full: bool) -> Result<(), UncertainError> {
    if x == 1.0 && (full || sd > 0.0) {
        return Err(uncertain::unavailable(
            "sphericity: the slope is infinite at sphericity 1",
        ));
    }
    Ok(())
}

// 10^(a (-log10 p)^e), which is 1 at p = 1.
fn shape_factor(p: Dual<2>, at_one: bool, a: f64, e: f64) -> Dual<2> {
    if at_one {
        return Dual::cst(1.0);
    }
    (p.ln().k(-1.0 / LN10).powf(e).k(a * LN10)).exp()
}

fn factor_core(x: [f64; 1], _sd: [f64; 1], _l: &[[f64; 1]; 1], _f: bool, _n: [&'static str; 1]) -> Core<1> {
    let [k] = Dual::vars(x);
    Ok(((k.plus(2.0 / 3.0)) / k.plus(1.0), None))
}

fn hr_drag_core(x: [f64; 2], _sd: [f64; 2], _l: &[[f64; 2]; 2], _f: bool, _n: [&'static str; 2]) -> Core<2> {
    let [re, k] = Dual::vars(x);
    let f = (k.plus(2.0 / 3.0)) / k.plus(1.0);
    Ok((f * (Dual::cst(24.0) / re), None))
}

fn hr_velocity_core(
    x: [f64; 6],
    sd: [f64; 6],
    l: &[[f64; 6]; 6],
    full: bool,
    names: [&'static str; 6],
) -> Core<6> {
    uncertain::guard_difference(x, sd, *l, names, (1, 2), full)?;
    let [d, rp, rf, mu, mup, g] = Dual::vars(x);
    let kappa = mup / mu;
    if !kappa.v.is_finite() {
        return Err(uncertain::unavailable("mu_particle: the viscosity ratio overflows"));
    }
    let factor = (kappa.plus(2.0 / 3.0)) / kappa.plus(1.0);
    let stokes = g * d * (d / mu) * (rp - rf).abs().k(1.0 / 18.0);
    let v = stokes / factor;
    let re = rf * v * d / mu;
    let spread = uncertain::std_of(sd, re.d, *l, names)?;
    let warning = uncertain::near(re.v, spread, 0.0, STOKES_RE_MAX, "diameter");
    Ok((v, warning))
}

fn hl_core(x: [f64; 2], _sd: [f64; 2], _l: &[[f64; 2]; 2], _f: bool, _n: [&'static str; 2]) -> Core<2> {
    let [re, p] = Dual::vars(x);
    let c = Dual::<2>::cst;
    let a = (c(2.3288) + p * (c(-6.4581) + p * c(2.4486))).exp();
    let b = c(0.0964) + c(0.5565) * p;
    let cc = (c(4.905) + p * (c(-13.8944) + p * (c(18.4222) + p * c(-10.2599)))).exp();
    let d = (c(1.4681) + p * (c(12.2584) + p * (c(-20.7322) + p * c(15.8855)))).exp();
    Ok(((c(24.0) / re) * (c(1.0) + a * re.pw(b)) + cc * re / (re + d), None))
}

fn ganser_core(x: [f64; 2], sd: [f64; 2], _l: &[[f64; 2]; 2], full: bool, _n: [&'static str; 2]) -> Core<2> {
    guard_one(x[1], sd[1], full)?;
    let [re, p] = Dual::vars(x);
    let c = Dual::<2>::cst;
    let w = p.sqrt();
    let k1 = w.k(3.0) / w.plus(2.0);
    let k2 = shape_factor(p, x[1] == 1.0, 1.8148, 0.5743);
    let r = re * k1 * k2;
    let cd = k2 * ((c(24.0) / r) * (c(1.0) + c(0.1118) * r.powf(0.6567)) + c(0.4305) * r / r.plus(3305.0));
    Ok((cd, None))
}

fn holzer_core(x: [f64; 3], sd: [f64; 3], _l: &[[f64; 3]; 3], full: bool, _n: [&'static str; 3]) -> Core<3> {
    guard_one(x[1], sd[1], full)?;
    let [re, p3, pc3] = Dual::vars(x);
    let c = Dual::<3>::cst;
    let shape = if x[1] == 1.0 {
        c(1.0)
    } else {
        p3.ln().k(-1.0 / LN10).powf(0.2).k(0.4 * LN10).exp()
    };
    let cd = c(8.0) / (re * pc3.sqrt())
        + c(16.0) / (re * p3.sqrt())
        + c(3.0) / (re.sqrt() * p3.powf(0.75))
        + c(0.42) * shape / pc3;
    Ok((cd, None))
}

fn tran_cong_core(x: [f64; 3], _sd: [f64; 3], _l: &[[f64; 3]; 3], _f: bool, _n: [&'static str; 3]) -> Core<3> {
    let [re, r, circ] = Dual::vars(x);
    let c = Dual::<3>::cst;
    let xx = r * re;
    let root = circ.sqrt();
    let cd = c(24.0) * r / re * (c(1.0) + c(0.15) / root * xx.powf(0.687))
        + c(0.42) * r * r / (root * (c(1.0) + c(42500.0) * xx.powf(-1.16)));
    Ok((cd, None))
}

shape_pair!(
    hadamard_rybczynski_factor_u, hadamard_rybczynski_factor_propagate, factor_run,
    hadamard_rybczynski_factor, 1, [viscosity_ratio], [(0.0, NO_UPPER)], factor_core, "[2.0_f64]"
);
shape_pair!(
    hadamard_rybczynski_drag_coefficient_u, hadamard_rybczynski_drag_coefficient_propagate,
    hr_drag_run, hadamard_rybczynski_drag_coefficient, 2, [re, viscosity_ratio],
    [(0.0, STOKES_RE_MAX), (0.0, NO_UPPER)], hr_drag_core, "[0.5_f64, 2.0]"
);
shape_pair!(
    hadamard_rybczynski_terminal_velocity_u, hadamard_rybczynski_terminal_velocity_propagate,
    hr_velocity_run, hadamard_rybczynski_terminal_velocity, 6,
    [diameter, rho_particle, rho_fluid, mu, mu_particle, g],
    [(0.0, NO_UPPER), (0.0, NO_UPPER), (0.0, NO_UPPER), (0.0, NO_UPPER), (0.0, NO_UPPER), (0.0, NO_UPPER)],
    hr_velocity_core, "[1e-4_f64, 1000.0, 1.2, 1e-3, 1.8e-5, 9.80665]"
);
shape_pair!(
    haider_levenspiel_shape_drag_coefficient_u, haider_levenspiel_shape_drag_coefficient_propagate,
    hl_run, haider_levenspiel_shape_drag_coefficient, 2, [re, sphericity],
    [(0.0, HAIDER_LEVENSPIEL_SHAPE_RE_MAX), (HAIDER_LEVENSPIEL_SHAPE_SPHERICITY_MIN, 1.0)],
    hl_core, "[10.0_f64, 0.8]"
);
shape_pair!(
    ganser_drag_coefficient_u, ganser_drag_coefficient_propagate, ganser_run,
    ganser_drag_coefficient, 2, [re, sphericity],
    [(0.0, GANSER_RE_MAX), (GANSER_SPHERICITY_MIN, 1.0)], ganser_core, "[10.0_f64, 0.8]"
);
shape_pair!(
    holzer_sommerfeld_drag_coefficient_u, holzer_sommerfeld_drag_coefficient_propagate,
    holzer_run, holzer_sommerfeld_drag_coefficient, 3, [re, sphericity, crosswise_sphericity],
    [(0.0, HOLZER_SOMMERFELD_RE_MAX), (0.0, 1.0), (0.0, 1.0)], holzer_core, "[10.0_f64, 0.8, 0.7]"
);
shape_pair!(
    tran_cong_drag_coefficient_u, tran_cong_drag_coefficient_propagate, tran_cong_run,
    tran_cong_drag_coefficient, 3, [re, diameter_ratio, circularity],
    [(0.0, TRAN_CONG_RE_MAX), (0.0, NO_UPPER), (0.0, 1.0)], tran_cong_core, "[10.0_f64, 1.0, 0.8]"
);
