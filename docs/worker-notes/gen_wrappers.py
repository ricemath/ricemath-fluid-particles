"""One-off generator of the public _u and _propagate wrappers of part 5 (not part of the crate)."""

SHAPE = [
    ("hadamard_rybczynski_factor", ["viscosity_ratio"], "[2.0_f64]", "Hadamard-Rybczynski viscosity factor"),
    ("hadamard_rybczynski_drag_coefficient", ["re", "viscosity_ratio"], "[0.5_f64, 2.0]", "Hadamard-Rybczynski drag coefficient"),
    ("hadamard_rybczynski_terminal_velocity", ["diameter", "rho_particle", "rho_fluid", "mu", "mu_particle", "g"], "[1e-4_f64, 1000.0, 1.2, 1e-3, 1.8e-5, 9.80665]", "Hadamard-Rybczynski terminal velocity"),
    ("haider_levenspiel_shape_drag_coefficient", ["re", "sphericity"], "[10.0_f64, 0.8]", "Haider-Levenspiel drag coefficient with sphericity"),
    ("ganser_drag_coefficient", ["re", "sphericity"], "[10.0_f64, 0.8]", "Ganser drag coefficient"),
    ("holzer_sommerfeld_drag_coefficient", ["re", "sphericity", "crosswise_sphericity"], "[10.0_f64, 0.8, 0.7]", "Holzer-Sommerfeld drag coefficient"),
    ("tran_cong_drag_coefficient", ["re", "diameter_ratio", "circularity"], "[10.0_f64, 1.0, 0.8]", "Tran-Cong drag coefficient"),
]
TRANSIENT = [
    ("stokes_relaxation_time", ["diameter", "rho_particle", "mu"], "[1e-4_f64, 2650.0, 1e-3]", "Stokes relaxation time"),
    ("stokes_transient_velocity", ["time", "tau", "v0", "v_terminal"], "[0.05_f64, 0.01, -0.5, 0.02]", "Stokes transient velocity"),
    ("stokes_transient_distance", ["time", "tau", "v0", "v_terminal"], "[0.05_f64, 0.01, -0.5, 0.02]", "Stokes transient distance"),
]


def wrappers(module: str, table: list) -> str:
    out = ["", "// Uncertain forms; the formulas are in the private submodule `uncertain_part`.", ""]
    for name, args, example, what in table:
        n = len(args)
        params = ", ".join(f"{a}: Measured<T>" for a in args)
        call = ", ".join(args)
        out.append(f"""/// The {what} with measured inputs: value, std_dev and warning.
///
/// # Usage
///
/// Same arguments as [`{name}`], each as one measured number. The value has the bits of the
/// plain result; the standard deviation is first order, in the unit of the result. A
/// `near_limit` warning names an input whose two-standard-deviation interval leaves its range.
///
/// # Errors
///
/// Wraps the errors of the plain call in `Plain`; a standard deviation that is negative or
/// nonfinite names its input. An output without a single finite slope is unavailable.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::{{{module}::{name}_u, uncertain::Measured}};
/// let [{call}] = {example}.map(|x| Measured::new(x, 0.001 * x).unwrap());
/// let r = {name}_u({call}).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`{name}_propagate`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
pub fn {name}_u<T: Float>({params}) -> Result<Uncertain<T>, UncertainError> {{
    uncertain_part::{name}_u({call})
}}

/// The {what} with the full gradient and optional correlations.
///
/// # Usage
///
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults to
/// the identity and must be symmetric, with unit diagonal and positive semidefinite. The
/// gradient holds the partial derivative of every input, also of an exact one.
///
/// # Errors
///
/// Wraps the errors of the plain call in `Plain`; rejects invalid standard deviations and
/// correlations.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::{module}::{name}_propagate;
/// let v = {example};
/// let p = {name}_propagate(v, v.map(|x| 0.001 * x), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`{name}_u`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
pub fn {name}_propagate<T: Float>(
    values: [T; {n}],
    std_dev: [T; {n}],
    correlation: Option<[[T; {n}]; {n}]>,
) -> Result<Propagated<T, {n}>, UncertainError> {{
    uncertain_part::{name}_propagate(values, std_dev, correlation)
}}
""")
    return "\n".join(out)


for module, table in (("drag_shape", SHAPE), ("transient", TRANSIENT)):
    path = f"src/{module}.rs"
    text = open(path, encoding="utf-8").read()
    # drop the old re-export block
    start = text.index("pub use uncertain_part::{")
    end = text.index("};\n", start) + 3
    text = text[:start] + "use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};\n" + text[end:]
    text = text.rstrip("\n") + "\n" + wrappers(module, table)
    open(path, "w", encoding="utf-8").write(text)
