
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
