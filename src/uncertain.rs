//! First-order uncertainty propagation, with optional input correlations.
//!
//! Nominal values use the plain API. Derivatives and covariance calculations use f64,
//! including for f32 callers; only the returned uncertainty and gradient are rounded.
use crate::{Error, Float};
use core::fmt;

/// An input and its standard deviation, in the same units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}
impl<T: Float> Measured<T> {
    /// Check a standard deviation; the receiving function checks the nominal value.
    /// # Usage
    /// Pass a finite nonnegative standard deviation in the input's units.
    /// # Errors
    /// Returns `BadStdDev` for negative or nonfinite standard deviation.
    /// # Examples
    /// ```
    /// use ricemath_fluid_particles::uncertain::Measured;
    /// assert!(Measured::new(1.0_f64, 0.1).is_ok());
    /// ```
    /// # See also
    /// [`Self::exact`]
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md`, section `measurednew`.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if !std_dev.is_finite() || std_dev < T::ZERO {
            return Err(UncertainError::BadStdDev { input: "" });
        }
        Ok(Self { value, std_dev })
    }
    /// Construct an exact input.
    /// # Usage
    /// The receiving function still checks the value's range.
    /// # Examples
    /// ```
    /// use ricemath_fluid_particles::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    /// # See also
    /// [`Self::new`]
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md`, section `measuredexact`.
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }
    /// Read the nominal value.
    /// # Usage
    /// Returns the original input without rounding.
    /// # Examples
    /// ```
    /// use ricemath_fluid_particles::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).value(), 2.0);
    /// ```
    /// # See also
    /// [`Self::std_dev`]
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md`, section `measuredvalue`.
    pub fn value(self) -> T {
        self.value
    }
    /// Read the standard deviation.
    /// # Usage
    /// Its unit is the input's unit.
    /// # Examples
    /// ```
    /// use ricemath_fluid_particles::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    /// # See also
    /// [`Self::value`]
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md`, section `measuredstd_dev`.
    pub fn std_dev(self) -> T {
        self.std_dev
    }
}
/// A condition that merits attention without making the result unavailable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The two-standard-deviation interval reaches a limit or corner.
    NearLimit,
}
/// A warning identifying the affected input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The warning category.
    pub kind: WarningKind,
    /// The input name.
    pub input: &'static str,
}
impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "near_limit: {}", self.input)
    }
}
/// A value with a first-order standard deviation and an optional warning.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The unchanged plain value.
    pub value: T,
    /// The propagated standard deviation.
    pub std_dev: T,
    /// A range or corner warning.
    pub warning: Option<Warning>,
}
impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}
/// An output for which no finite, single-valued linear uncertainty exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Explanation naming the affected input.
    pub reason: &'static str,
}
impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}
/// One independently available output of a multi-output calculation.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;
/// Failure of an uncertain call; the plain error type is unchanged.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// An input standard deviation is negative or nonfinite.
    BadStdDev {
        /// Name of the input, or empty for a standalone constructor.
        input: &'static str,
    },
    /// A correlation matrix fails validation.
    BadCorrelation {
        /// Explanation of the invalid matrix.
        reason: &'static str,
    },
    /// There is no finite, single-valued uncertainty.
    Unavailable(Unavailable),
    /// The nominal call failed its existing checks.
    Plain(Error),
}
impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => f.write_str("std_dev is negative, infinite or NaN"),
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => u.fmt(f),
            Self::Plain(e) => e.fmt(f),
        }
    }
}
impl core::error::Error for UncertainError {}
impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}
/// A propagated output and the full gradient in plain-input order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// Value, uncertainty and warning.
    pub output: Uncertain<T>,
    /// Partial derivatives, including those of exact inputs.
    pub gradient: [T; N],
}

pub(crate) fn unavailable(reason: &'static str) -> UncertainError {
    UncertainError::Unavailable(Unavailable { reason })
}
pub(crate) fn near(
    value: f64,
    sd: f64,
    lower: f64,
    upper: f64,
    input: &'static str,
) -> Option<Warning> {
    if sd > 0.0 && (value - 2.0 * sd <= lower || value + 2.0 * sd > upper) {
        Some(Warning {
            kind: WarningKind::NearLimit,
            input,
        })
    } else {
        None
    }
}

// Cholesky with semidefinite pivots; small residuals are bounded by rounding error.
// Exact symmetry and unit diagonal are required before factorization.
pub(crate) fn factor<T: Float, const N: usize>(
    correlation: Option<[[T; N]; N]>,
) -> Result<[[f64; N]; N], UncertainError> {
    let mut lower = [[0.0; N]; N];
    let Some(matrix) = correlation else {
        for (i, row) in lower.iter_mut().enumerate() {
            if let Some(diag) = row.get_mut(i) {
                *diag = 1.0;
            }
        }
        return Ok(lower);
    };
    let bad = || UncertainError::BadCorrelation {
        reason: "must be finite, symmetric, unit diagonal and positive semidefinite",
    };
    for (i, row) in matrix.iter().enumerate() {
        for (j, entry) in row.iter().enumerate() {
            let transpose = matrix
                .get(j)
                .and_then(|r| r.get(i))
                .copied()
                .ok_or_else(bad)?;
            if !entry.is_finite() || *entry != transpose || (i == j && *entry != T::ONE) {
                return Err(bad());
            }
        }
    }
    for (i, row) in matrix.iter().enumerate() {
        let mut current = [0.0; N];
        for (j, entry) in row.iter().enumerate().take(i + 1) {
            let previous = lower.get(j).ok_or_else(bad)?;
            let sum: f64 = current
                .iter()
                .zip(if i == j { &current } else { previous })
                .take(j)
                .map(|(a, b)| a * b)
                .sum();
            let residual = entry.to_f64() - sum;
            let pivot = previous.get(j).copied().ok_or_else(bad)?;
            let v = if i == j {
                if residual < -64.0 * f64::EPSILON {
                    return Err(bad());
                }
                libm::sqrt(residual.max(0.0))
            } else if pivot > 0.0 {
                residual / pivot
            } else {
                if residual.abs() > 64.0 * f64::EPSILON {
                    return Err(bad());
                }
                0.0
            };
            if let Some(slot) = current.get_mut(j) {
                *slot = v;
            }
        }
        if let Some(slot) = lower.get_mut(i) {
            *slot = current;
        }
    }
    Ok(lower)
}

pub(crate) fn finish<T: Float, const N: usize>(
    value: T,
    sd: [T; N],
    gradient: [f64; N],
    lower: [[f64; N]; N],
    warning: Option<Warning>,
    names: [&'static str; N],
) -> Result<Propagated<T, N>, UncertainError> {
    let mut weights = [0.0; N];
    let mut rounded = [T::ZERO; N];
    for ((((s, g), w), out), name) in sd
        .iter()
        .zip(gradient)
        .zip(&mut weights)
        .zip(&mut rounded)
        .zip(names)
    {
        if !s.is_finite() || *s < T::ZERO {
            return Err(UncertainError::BadStdDev { input: name });
        }
        *out = T::from_f64(g);
        if !g.is_finite() || !out.is_finite() {
            return Err(unavailable(name));
        }
        *w = if *s == T::ZERO { 0.0 } else { g * s.to_f64() };
        if !w.is_finite() {
            return Err(unavailable(name));
        }
    }
    let scale = weights.iter().fold(0.0_f64, |a, b| a.max(b.abs()));
    let mut norm = 0.0;
    if scale > 0.0 {
        for j in 0..N {
            let v: f64 = weights
                .iter()
                .zip(&lower)
                .map(|(w, row)| w / scale * row.get(j).copied().unwrap_or(0.0))
                .sum();
            norm = libm::hypot(norm, v);
        }
    }
    let std_dev = T::from_f64(scale * norm);
    if !std_dev.is_finite() {
        return Err(unavailable("propagated std_dev overflows"));
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev,
            warning,
        },
        gradient: rounded,
    })
}

// Pair: logarithm of a positive term and its logarithmic derivative d ln(term)/d ln(Re).
fn log_add(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    let m = a.0.max(b.0);
    let x = libm::exp(a.0 - m);
    let y = libm::exp(b.0 - m);
    (m + libm::log(x + y), (x * a.1 + y * b.1) / (x + y))
}
fn log_harmonic(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    let inv = log_add((-a.0, -a.1), (-b.0, -b.1));
    (-inv.0, -inv.1)
}

// Exact derivatives of the mathematical formulas, independent of the plain implementation.
pub(crate) fn drag_gradient(name: &str, r: f64) -> f64 {
    let stokes = -24.0 / r / r;
    match name {
        "stokes" | "oseen" | "engelund_hansen" => stokes,
        "schiller_naumann" => stokes + 3.6 * (-0.313) * libm::pow(r, -1.313),
        "clift_gauvin" => {
            let q = 5070.0 * libm::pow(r, -0.94);
            stokes
                + 24.0 * 0.152 * (-0.323) * libm::pow(r, -1.323)
                + 0.417 * 0.94 / r * (q / (1.0 + q)) / (1.0 + q)
        }
        "haider_levenspiel" => {
            stokes
                + 24.0 * 0.1806 * (-0.3541) * libm::pow(r, -1.3541)
                + 0.4251 * 6880.95 / (r + 6880.95) / (r + 6880.95)
        }
        "morrison" => {
            let a = r / 5.0;
            let p = libm::pow(a, 1.52);
            let x = r / 263_000.0;
            let q = libm::pow(x, 8.0);
            stokes
                + 2.6 / 5.0 / (1.0 + p) * (1.0 - 1.52 * p / (1.0 + p))
                + 0.411 * libm::pow(x, 0.06) / (1.0 + q) / r * (0.06 - 8.0 * q / (1.0 + q))
                + 0.8 * libm::pow(r, -0.2) / 461_000.0
        }
        "almedeij" => almedeij_gradient(r),
        "ceylan" => {
            let a = 0.952 * libm::pow(r, -0.25);
            let b = 1.30 * libm::pow(r, -0.5);
            10.11 * libm::pow(r, -2.0 / 3.0) * libm::exp(a) / r * (-2.0 / 3.0 - 0.25 * a)
                - 0.03859 * libm::pow(r, -4.0 / 3.0) * libm::exp(b) / r * (-4.0 / 3.0 - 0.5 * b)
                + 0.037e-4 * libm::exp(-0.125e-4 * r) * (1.0 - 0.125e-4 * r)
                - 0.116e-10 * r * libm::exp(-0.444e-5 * r) * (2.0 - 0.444e-5 * r)
        }
        "cheng" => {
            let p = 1.0 + 0.27 * r;
            let y = 0.04 * libm::pow(r, 0.38);
            24.0 / r / r * libm::pow(p, 0.43) * (-1.0 + 0.43 * 0.27 * r / p)
                + 0.47 * libm::exp(-y) * 0.38 * y / r
        }
        "khan_richardson" => {
            let a = 2.49 * libm::pow(r, -0.328);
            let b = 0.34 * libm::pow(r, 0.067);
            3.18 * libm::pow(a + b, 2.18) * (-0.328 * a + 0.067 * b) / r
        }
        "swamee_ojha" => {
            let p = libm::pow(130.0 / r, 0.72) * libm::pow(r / 24.0, 1.6);
            let h = libm::pow(40000.0 / r, 2.0);
            let b = libm::pow(1.0 + h, -0.25);
            let q = b * libm::pow(r / 24.0, 4.0) / (16.0 * libm::pow(1.0 + p, 2.5));
            let lp = 0.88 * p / (1.0 + p);
            let lq = 0.5 * h / (1.0 + h) + 4.0 - 2.5 * lp;
            24.0 / r / r
                * libm::pow(1.0 + p, 0.625)
                * libm::pow(1.0 + q, 0.25)
                * (-1.0 + 0.625 * lp + 0.25 * q / (1.0 + q) * lq)
        }
        "rouse" => stokes - 1.5 / r / libm::sqrt(r),
        "graf" => {
            let s = libm::sqrt(r);
            stokes - 3.65 / s / (1.0 + s) / (1.0 + s)
        }
        "mikhailov_freire" => {
            let a = 1_617_933.0 / 2030.0 + r * (178_861.0 / 1063.0 + 1219.0 / 1084.0 * r);
            let b = 77_531.0 / 422.0 + r * (13_529.0 / 976.0 - r / 71_154.0);
            let da = 178_861.0 / 1063.0 + 2.0 * 1219.0 / 1084.0 * r;
            let db = 13_529.0 / 976.0 - 2.0 * r / 71_154.0;
            3808.0 / 681.0 * a / b / r * (da / a - db / b - 1.0 / r)
        }
        _ => f64::NAN,
    }
}

fn almedeij_gradient(r: f64) -> f64 {
    let lr = libm::log(r);
    let a = (10.0 * (libm::log(24.0) - lr), -10.0);
    let b = (10.0 * (libm::log(21.0) - 0.67 * lr), -6.7);
    let c = (10.0 * (libm::log(4.0) - 0.33 * lr), -3.3);
    let d = (10.0 * libm::log(0.4), 0.0);
    let p1 = log_add(log_add(a, b), log_add(c, d));
    let p2 = log_harmonic(
        (10.0 * (libm::log(0.148) + 0.11 * lr), 1.1),
        (10.0 * libm::log(0.5), 0.0),
    );
    let p3 = (10.0 * (libm::log(1.57e8) - 1.625 * lr), -16.25);
    let p4 = log_harmonic(
        (10.0 * (libm::log(6e-17) + 2.63 * lr), 26.3),
        (10.0 * libm::log(0.2), 0.0),
    );
    let total = log_add(log_harmonic(log_add(p1, p2), p3), p4);
    libm::exp(total.0 / 10.0) / r * (total.1 / 10.0)
}

pub(crate) fn measured_drag<T: Float>(
    value: T,
    re: Measured<T>,
    name: &str,
    min: f64,
    max: f64,
) -> Result<Uncertain<T>, UncertainError> {
    if re.std_dev() == T::ZERO {
        return Ok(Uncertain {
            value,
            std_dev: T::ZERO,
            warning: None,
        });
    }
    let r = re.value().to_f64();
    let sd = re.std_dev().to_f64();
    let warning = near(
        r,
        sd,
        T::from_f64(min).to_f64(),
        T::from_f64(max).to_f64(),
        "re",
    );
    let result = finish(
        0.0_f64,
        [sd],
        [drag_gradient(name, r)],
        [[1.0]],
        warning,
        ["re"],
    )?;
    let std_dev = T::from_f64(result.output.std_dev);
    if !std_dev.is_finite() {
        return Err(unavailable("re std_dev overflows"));
    }
    Ok(Uncertain {
        value,
        std_dev,
        warning,
    })
}

/// Forward-mode derivative pair for exact first derivatives of the plain formulas.
#[derive(Clone, Copy)]
pub(crate) struct Dual<const N: usize> {
    pub v: f64,
    pub d: [f64; N],
}
impl<const N: usize> Dual<N> {
    pub(crate) fn vars(values: [f64; N]) -> [Self; N] {
        let mut out = [Self::cst(0.0); N];
        for (i, (slot, v)) in out.iter_mut().zip(values).enumerate() {
            slot.v = v;
            if let Some(d) = slot.d.get_mut(i) {
                *d = 1.0;
            }
        }
        out
    }
    pub(crate) fn cst(v: f64) -> Self {
        Self { v, d: [0.0; N] }
    }
    fn chain(self, v: f64, slope: f64) -> Self {
        Self {
            v,
            d: self.d.map(|x| x * slope),
        }
    }
    fn zip(self, o: Self, v: f64, sa: f64, sb: f64) -> Self {
        let mut d = [0.0; N];
        for ((slot, a), b) in d.iter_mut().zip(self.d).zip(o.d) {
            *slot = a * sa + b * sb;
        }
        Self { v, d }
    }
    pub(crate) fn powf(self, p: f64) -> Self {
        let v = libm::pow(self.v, p);
        self.chain(v, p * libm::pow(self.v, p - 1.0))
    }
    pub(crate) fn sqrt(self) -> Self {
        let v = libm::sqrt(self.v);
        self.chain(v, 0.5 / v)
    }
    /// Absolute value; the slope at 0 is 0 (callers guard that point).
    pub(crate) fn abs(self) -> Self {
        let s = if self.v > 0.0 {
            1.0
        } else if self.v < 0.0 {
            -1.0
        } else {
            0.0
        };
        self.chain(self.v.abs(), s)
    }
    pub(crate) fn exp(self) -> Self {
        let v = libm::exp(self.v);
        self.chain(v, v)
    }
    /// Natural logarithm (the argument is positive in every caller).
    pub(crate) fn ln(self) -> Self {
        self.chain(libm::log(self.v), 1.0 / self.v)
    }
    pub(crate) fn k(self, c: f64) -> Self {
        self.chain(self.v * c, c)
    }
    pub(crate) fn plus(self, c: f64) -> Self {
        self.chain(self.v + c, 1.0)
    }
}
impl<const N: usize> core::ops::Add for Dual<N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        self.zip(o, self.v + o.v, 1.0, 1.0)
    }
}
impl<const N: usize> core::ops::Sub for Dual<N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        self.zip(o, self.v - o.v, 1.0, -1.0)
    }
}
impl<const N: usize> core::ops::Mul for Dual<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        self.zip(o, self.v * o.v, o.v, self.v)
    }
}
impl<const N: usize> core::ops::Div for Dual<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let q = self.v / o.v;
        self.zip(o, q, 1.0 / o.v, -q / o.v)
    }
}

pub(crate) fn check_sd<T: Float, const N: usize>(
    sd: [T; N],
    names: [&'static str; N],
) -> Result<(), UncertainError> {
    for (s, name) in sd.iter().zip(names) {
        if !s.is_finite() || *s < T::ZERO {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    Ok(())
}

/// Standard deviation of a quantity with the given gradient.
pub(crate) fn std_of<const N: usize>(
    sd: [f64; N],
    gradient: [f64; N],
    lower: [[f64; N]; N],
    names: [&'static str; N],
) -> Result<f64, UncertainError> {
    Ok(finish(0.0_f64, sd, gradient, lower, None, names)?
        .output
        .std_dev)
}

/// Unavailable when a density difference has no single derivative (zero, or within 2 sd of it).
pub(crate) fn guard_difference<const N: usize>(
    x: [f64; N],
    sd: [f64; N],
    lower: [[f64; N]; N],
    names: [&'static str; N],
    (plus, minus): (usize, usize),
    full: bool,
) -> Result<(), UncertainError> {
    let mut g = [0.0; N];
    if let Some(s) = g.get_mut(plus) {
        *s = 1.0;
    }
    if let Some(s) = g.get_mut(minus) {
        *s = -1.0;
    }
    let delta = x.get(plus).copied().unwrap_or(0.0) - x.get(minus).copied().unwrap_or(0.0);
    let dsd = std_of(sd, g, lower, names)?;
    if (delta == 0.0 && (full || dsd > 0.0)) || (dsd > 0.0 && delta.abs() <= 2.0 * dsd) {
        return Err(unavailable(
            "a density difference has no single derivative near zero",
        ));
    }
    Ok(())
}

/// Finish a calculation from a dual result: exact inputs lose their derivative unless `full`.
#[expect(
    clippy::too_many_arguments,
    reason = "stays: about 50 calls in 8 modules pass value, gradient, warnings and ranges together; a parameter struct would change every call site and the shared helper signature"
)]
pub(crate) fn assemble<T: Float, const N: usize>(
    value: T,
    sd: [T; N],
    out: Dual<N>,
    lower: [[f64; N]; N],
    extra: Option<Warning>,
    ranges: [(f64, f64); N],
    names: [&'static str; N],
    full: bool,
    x: [f64; N],
) -> Result<Propagated<T, N>, UncertainError> {
    let mut gradient = out.d;
    if !full {
        for (s, g) in sd.iter().zip(&mut gradient) {
            if *s == T::ZERO {
                *g = 0.0;
            }
        }
    }
    let warning = extra.or_else(|| {
        x.iter()
            .zip(sd)
            .zip(ranges)
            .zip(names)
            .find_map(|(((v, s), (lo, hi)), name)| near(*v, s.to_f64(), lo, hi, name))
    });
    finish(value, sd, gradient, lower, warning, names)
}

impl<const N: usize> Dual<N> {
    /// `self` raised to a derivative-carrying power. A term whose factor has a zero
    /// derivative is skipped, so a constant factor never turns an infinite slope into NaN.
    pub(crate) fn pw(self, e: Self) -> Self {
        let v = libm::pow(self.v, e.v);
        let sa = if e.v == 0.0 {
            0.0
        } else {
            e.v * libm::pow(self.v, e.v - 1.0)
        };
        let sb = if self.v > 0.0 {
            v * libm::log(self.v)
        } else {
            0.0
        };
        let mut d = [0.0; N];
        for ((slot, a), b) in d.iter_mut().zip(self.d).zip(e.d) {
            let x = if a == 0.0 { 0.0 } else { a * sa };
            let y = if b == 0.0 { 0.0 } else { b * sb };
            *slot = x + y;
        }
        Self { v, d }
    }
}

/// Piecewise formula selected by input `k` and the ascending `edges`. Branches whose region
/// meets the two-standard-deviation interval of that input are compared; the step across each
/// seam is calculated at run time. A corner gives the largest standard deviation plus the
/// step, with the gradient of that side scaled to agree; a jump is unavailable.
pub(crate) fn seams<const N: usize>(
    x: [f64; N],
    sd: [f64; N],
    lower: [[f64; N]; N],
    names: [&'static str; N],
    (k, edges, reason): (usize, &[f64], &'static str),
    branch: impl Fn(usize, [Dual<N>; N]) -> Dual<N>,
) -> Result<(Dual<N>, Option<Warning>), UncertainError> {
    let at = x.get(k).copied().unwrap_or(0.0);
    let half = 2.0 * sd.get(k).copied().unwrap_or(0.0);
    let region = |p: f64| edges.iter().filter(|e| **e <= p).count();
    let (first, last) = if half > 0.0 {
        (region(at - half), region(at + half))
    } else {
        (region(at), region(at))
    };
    let vars = Dual::vars(x);
    let nominal = branch(region(at), vars);
    if first == last {
        return Ok((nominal, None));
    }
    let mut step = 0.0_f64;
    for (e, edge) in edges.iter().enumerate().take(last).skip(first) {
        let mut moved = vars;
        if let Some(slot) = moved.get_mut(k) {
            *slot = Dual::cst(*edge);
        }
        step = step.max((branch(e, moved).v - branch(e + 1, moved).v).abs());
    }
    let mut best = (f64::NEG_INFINITY, nominal);
    for j in first..=last {
        let side = branch(j, vars);
        let u = std_of(sd, side.d, lower, names)?;
        if u > best.0 {
            best = (u, side);
        }
    }
    let u = best.0;
    if step > 0.01 * u {
        return Err(unavailable(reason));
    }
    let scale = if u > 0.0 { (u + step) / u } else { 1.0 };
    let out = Dual {
        v: nominal.v,
        d: best.1.d.map(|g| g * scale),
    };
    let warning = Warning {
        kind: WarningKind::NearLimit,
        input: names.get(k).copied().unwrap_or(""),
    };
    Ok((out, Some(warning)))
}

/// Unavailable when `|x[k]|` has no single slope: at 0, or within 2 standard deviations of 0.
pub(crate) fn guard_abs<const N: usize>(
    x: [f64; N],
    sd: [f64; N],
    k: usize,
    full: bool,
    reason: &'static str,
) -> Result<(), UncertainError> {
    let at = x.get(k).copied().unwrap_or(0.0);
    let s = sd.get(k).copied().unwrap_or(0.0);
    if (s > 0.0 && at.abs() <= 2.0 * s) || (at == 0.0 && full) {
        return Err(unavailable(reason));
    }
    Ok(())
}

/// Plain-order dual calculation of one function: `x`, `sd` and the lower factor in, dual and warning out.
pub(crate) type CoreFn<'a, const N: usize> =
    &'a dyn Fn(
        [f64; N],
        [f64; N],
        &[[f64; N]; N],
    ) -> Result<(Dual<N>, Option<Warning>), UncertainError>;

/// Shared driver of every `_u` and `_propagate` of one function.
pub(crate) fn run<T: Float, const N: usize>(
    plain: Result<T, Error>,
    (values, sd, correlation): ([T; N], [T; N], Option<[[T; N]; N]>),
    full: bool,
    names: [&'static str; N],
    ranges: [(f64, f64); N],
    core: CoreFn<'_, N>,
) -> Result<Propagated<T, N>, UncertainError> {
    let value = plain?;
    check_sd(sd, names)?;
    let lower = factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = core(x, sd.map(Float::to_f64), &lower)?;
    assemble(value, sd, dual, lower, extra, ranges, names, full, x)
}
