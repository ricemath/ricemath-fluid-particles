HEAD = "use crate::uncertain::{self, Dual, Measured, Propagated, Uncertain, UncertainError, Warning};\n\ntype Core<const N: usize> = Result<(Dual<N>, Option<Warning>), UncertainError>;\n\n"
INF = "f64::INFINITY"
NINF = "f64::NEG_INFINITY"

def wrap(body, xs, sd, low, fl):
    return "Ok((%s, None))" % body

# name, inputs, ranges, dual signature names, dual body, example values, uses_x for ranges
H = []
def add(mod, name, inputs, ranges, sig, body, ex, uses_x=False, nofail=True, extra_expect=""):
    H.append(dict(mod=mod, name=name, inputs=inputs, ranges=ranges, sig=sig, body=body, ex=ex, uses_x=uses_x, nofail=nofail, extra=extra_expect))

SEAM_RZ = '''    let names = ["re", "wall_ratio"];
    uncertain::seams(
        x,
        sd,
        lower,
        names,
        (
            0,
            &[0.2, 1.0, 200.0, 500.0],
            "re: the exponent jumps at a regime seam within two standard deviations",
        ),
        |j, v| {
            let [re, w] = v;
            match j {
                0 => w.k(19.5).plus(4.65),
                1 => w.k(17.5).plus(4.35) * re.powf(-0.03),
                2 => w.k(18.0).plus(4.45) * re.powf(-0.1),
                3 => re.powf(-0.1).k(4.45),
                _ => Dual::cst(2.39),
            }
        },
    )'''
add("hindered", "richardson_zaki_exponent", ["re", "wall_ratio"], ["(0.0, INF)", "(0.0, 1.0)"], "x, sd, lower, _f", SEAM_RZ, [5.0, 0.1], nofail=False)
add("hindered", "garside_al_dibouni_exponent", ["re"], ["(0.0, INF)"], "x, _s, _l, _f",
    "    let [re] = Dual::vars(x);\n    let a = re.powf(0.9).k(0.1);\n    Ok(((a.k(2.7).plus(5.1)) / a.plus(1.0), None))", [10.0])
add("hindered", "rowe_exponent", ["re"], ["(0.0, INF)"], "x, _s, _l, _f",
    "    let [re] = Dual::vars(x);\n    let b = re.powf(0.75);\n    Ok(((b.k(0.41).plus(4.7)) / (b.k(0.175).plus(1.0)), None))", [10.0])
add("hindered", "hindered_settling_velocity", ["v_terminal", "voidage", "n"], ["(NINF, INF)", "(0.0, 1.0)", "(0.0, INF)"], "x, _s, _l, _f",
    "    let [v, e, n] = Dual::vars(x);\n    Ok((v * e.pw(n), None))", [1.0, 0.5, 3.0])
add("hindered", "expanded_bed_voidage", ["velocity", "v_terminal", "n"], ["(0.0, p1)", "(p0, INF)", "(0.0, INF)"], "x, _s, _l, _f",
    "    let [v, vt, n] = Dual::vars(x);\n    Ok(((v / vt).pw(Dual::cst(1.0) / n), None))", [0.2, 1.0, 3.0], uses_x=True)
add("hindered", "francis_wall_factor", ["wall_ratio"], ["(0.0, 1.0)"], "x, _s, _l, _f",
    "    let [w] = Dual::vars(x);\n    let base = (w.k(-1.0).plus(1.0)) / (w.k(-0.475).plus(1.0));\n    let square = base * base;\n    Ok((square * square, None))", [0.1])
add("hindered", "haberman_sayre_wall_factor", ["wall_ratio"], ["(0.0, 1.0)"], "x, _s, _l, _f",
    "    let [w] = Dual::vars(x);\n    let high = w.k(0.72603).plus(-1.7068) * w * w;\n    let middle = high.plus(2.0865) * w * w;\n    let numerator = middle.plus(-2.105) * w;\n    let w5 = w * w * w * w * w;\n    Ok((numerator.plus(1.0) / w5.k(-0.75857).plus(1.0), None))", [0.1])
add("hindered", "munroe_wall_factor", ["wall_ratio"], ["(0.0, 1.0)"], "x, _s, _l, _f",
    "    let [w] = Dual::vars(x);\n    Ok((w.powf(1.5).k(-1.0).plus(1.0), None))", [0.1])
add("hindered", "di_felice_wall_factor", ["re", "wall_ratio"], ["(0.0, INF)", "(0.0, 1.0)"], "x, _s, _l, _f",
    "    let [re, w] = Dual::vars(x);\n    let exponent = re.k(0.085).plus(3.3) / re.k(0.1).plus(1.0);\n    let base = w.k(-1.0).plus(1.0) / w.k(-0.33).plus(1.0);\n    Ok((base.pw(exponent), None))", [5.0, 0.1])

add("non_newtonian", "power_law_particle_reynolds_number", ["velocity", "diameter", "rho_fluid", "consistency", "flow_index"],
    ["(NINF, INF)", "(0.0, INF)", "(0.0, INF)", "(0.0, INF)", "(0.0, INF)"], "x, sd, _l, full",
    '''    let [v, d, rho, k, n] = Dual::vars(x);
    let [sv, ..] = sd;
    let p = n.k(-1.0).plus(2.0);
    if p.v <= 1.0 && ((sv > 0.0 && v.v.abs() <= 2.0 * sv) || (v.v == 0.0 && full)) {
        return Err(uncertain::unavailable(
            "velocity: |velocity|^(2 - flow_index) has no single slope near zero",
        ));
    }
    Ok((rho / k * v.abs().pw(p) * d.pw(n), None))''', [0.1, 0.01, 1000.0, 10.0, 0.8], nofail=False)
add("non_newtonian", "power_law_drag_coefficient_amu", ["re", "flow_index"], ["(0.0, 1.0)", "(0.1, 1.0)"], "x, _s, _l, _f",
    "    let [re, n] = Dual::vars(x);\n    Ok((correction_dual(n, Factor::Amu).k(24.0) / re, None))", [0.1, 0.8])
add("non_newtonian", "power_law_drag_coefficient_kmy", ["re", "flow_index"], ["(0.0, 1.0)", "(0.1, 1.0)"], "x, _s, _l, _f",
    "    let [re, n] = Dual::vars(x);\n    Ok((correction_dual(n, Factor::Kmy).k(24.0) / re, None))", [0.1, 0.8])
add("non_newtonian", "power_law_terminal_velocity_amu", ["diameter", "rho_particle", "rho_fluid", "consistency", "flow_index", "g"],
    ["(0.0, INF)", "(p2, INF)", "(0.0, p1)", "(0.0, INF)", "(0.1, 1.0)", "(0.0, INF)"], "x, _s, _l, _f",
    '''    let [d, rp, rf, k, n, g] = Dual::vars(x);
    let c = correction_dual(n, Factor::Amu);
    let base = g * (rp - rf) / k * d.pw(n.plus(1.0)) / c.k(18.0);
    Ok((base.pw(Dual::cst(1.0) / n), None))''', [0.001, 2500.0, 1000.0, 10.0, 0.8, 9.81], uses_x=True)


def title(name):
    return name.replace("_", " ")

def gen(f):
    n = len(f["inputs"]); name = f["name"]; ins = f["inputs"]
    arr = lambda t: "[%s; %d]" % (t, n)
    args = ", ".join("%s: Measured<T>" % i for i in ins)
    ex = f["ex"]
    fmt = lambda v: repr(float(v))
    exm = ", ".join("m(%s)" % fmt(v) for v in ex)
    exv = ", ".join(fmt(v) for v in ex)
    exs = ", ".join(fmt(v * 0.01) for v in ex)
    mod = f["mod"]
    out = []
    out.append("""/// The %(t)s with measured inputs, in the order of [`%(n)s`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{%(m)s::%(n)s_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = %(n)s_u(%(exm)s).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`%(n)s_propagate`]
pub fn %(n)s_u<T: Float>(
    %(args)s,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [%(ins)s];
    let values = inputs.map(Measured::value);
    let sd = inputs.map(Measured::std_dev);
    Ok(%(n)s_propagation(values, sd, None, false)?.output)
}
""" % dict(t=title(name), n=name, m=mod, exm=exm, args=args, ins=", ".join(ins)))
    out.append("""/// The %(t)s with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults
/// to the identity and must be symmetric, with unit diagonal and positive semidefinite.
/// The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::%(m)s::%(n)s_propagate;
/// let p = %(n)s_propagate([%(exv)s], [%(exs)s], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`%(n)s_u`]
pub fn %(n)s_propagate<T: Float>(
    values: [T; %(N)d],
    std_dev: [T; %(N)d],
    correlation: Option<[[T; %(N)d]; %(N)d]>,
) -> Result<Propagated<T, %(N)d>, UncertainError> {
    %(n)s_propagation(values, std_dev, correlation, true)
}

fn %(n)s_propagation<T: Float>(
    values: [T; %(N)d],
    sd: [T; %(N)d],
    correlation: Option<[[T; %(N)d]; %(N)d]>,
    full: bool,
) -> Result<Propagated<T, %(N)d>, UncertainError> {
    let [%(ins)s] = values;
    let value = %(n)s(%(ins)s)?;
    let names = [%(names)s];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
%(bind)s    let (dual, extra) = %(n)s_dual(x, sd.map(Float::to_f64), lower, full)?;
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [%(ranges)s],
        names,
        full,
        x,
    )
}
""" % dict(t=title(name), n=name, m=mod, exv=exv, exs=exs, N=n, ins=", ".join(ins),
           names=", ".join('"%s"' % i for i in ins),
           bind=("    let [%s] = x;\n" % ", ".join("p%d" % i for i in range(n))) if f["uses_x"] else "",
           ranges=", ".join(f["ranges"]).replace("INF", "f64::INFINITY").replace("NINF", "f64::NEG_INFINITY").replace("f64::f64::NEG_INFINITY", "f64::NEG_INFINITY").replace("f64::NEG_f64::INFINITY", "f64::NEG_INFINITY")))
    sig = f["sig"].split(", ")
    types = ["%s: [f64; %d]" % (sig[0], n), "%s: [f64; %d]" % (sig[1], n), "%s: [[f64; %d]; %d]" % (sig[2], n, n), "%s: bool" % sig[3]]
    attrs = ""
    if f["nofail"]:
        attrs += '#[expect(\n    clippy::unnecessary_wraps,\n    reason = "all dual functions share one fallible signature with the guarded ones"\n)]\n'
    out.append("%sfn %s_dual(%s) -> Core<%d> {\n%s\n}\n" % (attrs, name, ", ".join(types), n, f["body"]))
    return "\n".join(out)

for mod in ("hindered", "non_newtonian"):
    p = "src/%s.rs" % mod
    s = open(p).read().rstrip("\n") + "\n\n"
    s += HEAD
    if mod == "non_newtonian":
        s += '''fn correction_dual<const N: usize>(n: Dual<N>, method: Factor) -> Dual<N> {
    let power = Dual::cst(3.0).pw(n.plus(-1.0).k(1.5));
    let tail = n.plus(2.0) * n.k(2.0).plus(1.0);
    match method {
        Factor::Amu => {
            let top = (((n.k(33.0).plus(-63.0) * n).plus(-11.0) * n).plus(97.0) * n).plus(16.0);
            power * top / (n.k(4.0) * n.plus(1.0) * tail)
        }
        Factor::Kmy => power * (n.k(-22.0).plus(29.0) * n).plus(2.0) / (n * tail),
    }
}

'''
    s += "\n".join(gen(f) for f in H if f["mod"] == mod)
    open(p, "w").write(s)
