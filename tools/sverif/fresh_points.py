"""Generate fresh target-rounded oracle points without invoking the Rust library."""
import argparse
import datetime as dt
import importlib
import math
import re
import sys
from collections.abc import Callable
from pathlib import Path
from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/oracle"))
def extras( name: str, a: list[float], scalar: Callable, kit: ModuleType, modules: list[ModuleType]
) -> object:
    """Evaluate later spec formulas using existing oracle functions or defining relations."""
    bed, curve, shape, simple, fluid, fits, settling, _wall, _dispatch = modules
    c, m = scalar, kit
    v = list(map(c, a))
    if name.endswith("wall_factor"):
        return wall_value(name, v, c, m, fluid)
    if name in settling.NAMES:
        return settling_value(name, v, c, m, fluid)
    if name.startswith("hadamard"):
        return fluid_value(name, v, c, m, fluid)
    if name.startswith(("wen_yu_voidage", "fluidized_bed", "bed_height")):
        return bed.evaluate(name, a)
    for fit, first, second in fits.FITS:
        if name == fit + "_minimum_fluidization_reynolds":
            return c(second) * v[0] / (m.sqrt(c(first) ** 2 + c(second) * v[0]) + c(first))
    tag = name.removesuffix("_drag_coefficient")
    if tag in simple.METHODS:
        result = simple.oracle(tag, v[0]) if c is bed.mp.mpf else simple.mirror(tag, c, v[0])
    elif tag in curve.CURVES:
        plain, mirror, _ = curve.CURVES[tag]
        result = plain(v[0]) if c is bed.mp.mpf else mirror(v[0])
    else:
        result = shape.law(name, (m, c), a)
    return result
def wall_value(name: str, v: list, c: Callable, _m: ModuleType, _fluid: ModuleType) -> object:
    """Evaluate the independent wall value defining relation."""
    w = v[-1]
    if name.startswith("francis"):
        return ((1 - w) / (1 - c("0.475") * w)) ** 4
    if name.startswith("haberman"):
        return ( 1 - c("2.105") * w + c("2.0865") * w**3 - c("1.7068") * w**5 + c("0.72603") * w**6
        ) / (1 - c("0.75857") * w**5)
    if name.startswith("munroe"):
        return 1 - w ** c("1.5")
    r = v[0]
    return ((1 - w) / (1 - c("0.33") * w)) ** ((c("3.3") + c("0.085") * r) / (1 + c("0.1") * r))
def settling_value(name: str, v: list, c: Callable, m: ModuleType, _fluid: ModuleType) -> object:
    """Evaluate the independent settling value defining relation."""
    u, b, d, *rest = v
    if name == "ferguson_church_dimensionless_velocity":
        return u * u / (b + m.sqrt(c("0.75") * d * u**3))
    e, g = rest
    if name == "dimensionless_diameter":
        return (g * u**3 * d * abs(b - d) / e**2) ** (c(1) / 3)
    if name == "dimensionless_velocity":
        return abs(u) * (d * d / (g * e * abs(b - d))) ** (c(1) / 3)
    return d * b * b * abs(u) / (18 * e * g)
def fluid_value(name: str, v: list, c: Callable, _m: ModuleType, fluid: ModuleType) -> object:
    """Evaluate the independent fluid value defining relation."""
    if name.endswith("factor"):
        return fluid.factor(v[0], c)
    if name.endswith("coefficient"):
        return 24 / v[0] * fluid.factor(v[1], c)
    d, rp, rf, mu, mup, g = v
    return g * d * d * abs(rp - rf) / (18 * mu * fluid.factor(mup / mu, c))
def cases(name: str, params: list[str], defaults: dict, g: ModuleType) -> tuple:
    """Select interior and near-range points using spec endpoints."""
    base = [defaults[p] for p in params]
    if name in ("kta_pressure_gradient", "kozeny_carman_pressure_gradient"):
        base = [0.00137, 0.391, 0.000731, 1000, 0.001]
    if name == "terminal_reynolds_number":
        base = [1.731]
    if name.endswith("wall_factor") and name != "di_felice_wall_factor":
        base = [0.371]
    candidates = [base[0] * v for v in (0.0000371, 0.1371, 0.731, 1.1731, 1.371, 1.731)]
    if name.endswith("drag_coefficient") and len(params) <= 3 and name != "drag_coefficient":
        tag = name.removesuffix("_drag_coefficient")
        top = g.F.RE_MAX.get( tag, { "almedeij": 1e6, "ceylan": 1e6, "engelund_hansen": 2e5,
                "graf": 2e5, "mikhailov_freire": 118300, "holzer_sommerfeld": 3e5,
                "tran_cong": 1500, "hadamard_rybczynski": 1 }[tag] if tag not in g.F.RE_MAX
            else 1 )
        candidates = [ 0.1000371 if tag == "ceylan" else 1.371e-12, 0.371, top * 0.1371,
            top * 0.731, top * 0.999, top * 0.99997 ]
    if params[0] == "sphericity":
        candidates = [0.1371, 0.371, 0.571, 0.731, 0.931, 0.99997]
    if name == "drag_coefficient":
        candidates = [1.371e-12, 0.1371, 0.371, 0.731, 0.999, 0.99997]
    if name == "kta_pressure_gradient":
        candidates = [base[0]*v for v in (0.731, 0.9137, 1.1371, 1.371, 1.571, 1.731)]
    return base, candidates
def evaluate(name: str, a: list[float], dtype: type, g: ModuleType,
             modules: list[ModuleType]) -> tuple:
    """Return the oracle, independent mirror, external value, scale and bound floor."""
    mp, np = g.mp, g.np
    if name in g.FUNCS:
        fn = g.FUNCS[name]
        variant = ( "stokes" if name in ( "drag_coefficient", "settling_velocity",
                "terminal_velocity", "terminal_reynolds_number" ) else "-" )
        am = list(map(mp.mpf, a))
        o = fn.o(variant, *am)
        scale = abs(o) if fn.scale is None else fn.scale(variant, *am)
        mirror = fn.m(dtype, variant, *map(dtype, a))
        x = fn.x(variant, *a) if fn.x else None
        k = fn.k_floor
    else:
        o = extras(name, a, mp.mpf, mp, modules)
        mirror = extras(name, a, dtype, np, modules)
        x = extras(name, a, np.float64, np, modules)
        scale, k = abs(mp.mpf(o)), 16
        if name.startswith(("wen_yu_voidage", "fluidized_bed", "bed_height")):
            scale = max(scale, 1)
            x = bed_x(name, a)  # Independent route X; bed rows keep the spec floor of 16.
    return o, mirror, x, scale, k
def bed_x(name: str, a: list[float]) -> float:
    """Route X of the bed rows: numpy float64 closed forms; scipy brentq for the viscous root."""
    p = a[0]
    if name.endswith("inertial"):
        return float(importlib.import_module("numpy").cbrt(1.75 * 0.0408 / p))
    if name.endswith("viscous"):
        brentq = importlib.import_module("scipy.optimize").brentq
        return float(brentq(lambda e: 150 * (1 - e) * 0.0408 - 2 * 33.7 * p**2 * e**3, 0.0, 2.0,
                            xtol=1e-15, rtol=8.9e-16))
    if name == "fluidized_bed_pressure_drop":
        h, e, rp, rf, g = a
        return float(h * (1 - e) * (rp - rf) * g)
    h, e0, e = a
    return float(h * (1 - e0) / (1 - e))
def fill_bed_x() -> None:
    """Fill only the x column of the bed rows of the committed table (fluids is not needed)."""
    path = ROOT / "tests/sverif/generated/fresh_points.tsv"
    out = []
    for line in path.read_text().splitlines():
        f = line.split("\t")
        if len(f) == 12 and f[1].startswith(("wen_yu_voidage", "fluidized_bed", "bed_height")):
            a = [float(v) for v in f[2:8] if v != "-"]
            x, o, scale = bed_x(f[1], a), float(f[8]), float(f[9])
            f[11] = (format(x, ".17g") if math.isfinite(x) and abs(x - o) <= 1e-6 * scale else "-")
            out.append("\t".join(f))
        else:
            out.append(line)
    path.write_text("\n".join(out) + "\n")
def main() -> None:
    """Write six new input tuples per function and precision, with independent O/X bounds."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path)
    opts = parser.parse_args()
    if opts.upstream_src:
        sys.path.insert(0, str(opts.upstream_src))
    g = importlib.import_module("gen_fixtures")
    names = [ "bed_voidage", "drag_more_curve", "drag_more_shape", "drag_more_simple",
        "fluid_sphere", "fluidization_more", "settling_numbers", "wall_factor", "law_more" ]
    modules = [importlib.import_module("gen_" + n) for n in names]
    mp, np = g.mp, g.np
    specs = {}
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        for name, signature in re.findall(
            r"pub fn (\w+)<[^\n]*>\((.*?)\) -> Result<T, Error>", path.read_text() ):
            specs[name] = [p for p in re.findall(r"(\w+):\s*T\b", signature) if p != "re_max"]
    old = []
    # tests/uncertain.rs replays uncertain_reference.tsv; it holds no plain results.
    plain = [
        q
        for q in (*(ROOT / "tests/fixtures").glob("*.tsv"), *(ROOT / "tests/data").glob("*.tsv"))
        if q.name != "uncertain_reference.tsv"
    ]
    for path in plain:
        old.extend(
            line.split("\t") for line in path.read_text().splitlines() if not line.startswith("#")
        )
    rows = [ (f"# generator: tools/sverif/fresh_points.py {dt.datetime.now(dt.UTC).date()} "
         f"mpmath {mp.__version__} upstream {g.fluids.__version__}"),
        "type\tfunction\ta1\ta2\ta3\ta4\ta5\ta6\to\tscale\tk\tx" ]
    defaults = g.DEFAULTS | { "diameter": 1.37e-5, "velocity": 0.000731, "viscosity_ratio": 0.731,
        "mu_particle": 0.000731, "height": 1.731, "height0": 1.731, "voidage0": 0.371,
        "length": 0.0137, "d_star": 1.731, "c1": 18.0, "c2": 0.731, "crosswise_sphericity": 0.731,
        "circularity": 0.731, "diameter_ratio": 1.371 }
    with mp.workdps(70), np.errstate(all="ignore"):
        for dtype in (np.float64, np.float32):
            def cast(v: float, kind: type = dtype) -> float:
                """Round one input to the current target precision."""
                return float(kind(v))
            g.F.CFG["round"] = cast
            for name, params in specs.items():
                base, candidates = cases(name, params, defaults, g)
                for raw in candidates:
                    a = [cast(raw), *map(cast, base[1:])]
                    texts = [format(v, ".17g") for v in a]
                    # Search every possible argument offset, covering legacy table layouts too.
                    assert not any( r[0] == name and any( len(r[i : i + len(a)]) == len(a) and all(
                                _same(x, y, cast) for x, y in zip(r[i : i + len(a)], a, strict=True)
                            ) for i in (1, 2) ) for r in old )
                    o, mirror, x, scale, k = evaluate(name, a, dtype, g, modules)
                    units = ( abs(mp.mpf(float(mirror)) - o) / (float(np.finfo(dtype).eps) * scale)
                        if scale else 0 )
                    while k < 4 * units:
                        k *= 2
                    external = ( "-" if x is None or not math.isfinite(float(x))
                        or abs(float(x) - float(o)) > 1e-6 * float(scale)
                        else format(float(x), ".17g") )
                    rows.append( "\t".join( [ "f32" if dtype is np.float32 else "f64", name,
                                *texts, *["-"] * (6 - len(a)), format(float(o), ".17g"),
                                format(float(scale), ".17g"), str(k), external ] ) )
    (ROOT / "tests/sverif/generated/fresh_points.tsv").write_text("\n".join(rows) + "\n")
def _same(text: str, value: float, cast: Callable) -> bool:
    """Compare a legacy argument after target rounding without accepting nonnumeric fields."""
    try:
        return cast(float(text)) == value
    except ValueError:
        return False
if __name__ == "__main__":
    # `--fill-bed-x` only fills the route X column of the bed rows of the committed table.
    fill_bed_x() if sys.argv[1:] == ["--fill-bed-x"] else main()
