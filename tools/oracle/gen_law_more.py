"""Generate dispatch references independently of Rust: mpmath O, numpy/scipy X and mirrors."""
import argparse
import datetime as dt
import platform
import sys
from collections.abc import Callable, Sequence
from pathlib import Path

# -I omits this directory; imports below are repository oracle definitions only.
sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_drag_more_curve as curve
import gen_drag_more_shape as shape
import gen_drag_more_simple as simple
from scipy.optimize import brentq

mp, np = shape.mp, shape.np
Scalar, Kind = shape.Scalar, Callable[[float], shape.Scalar]
LAWS = {**{n: end for n, (_, end) in simple.METHODsimple.items()}, "almedeij": 1e6,
        "holzer_sommerfeld": 3e5, "tran_cong": 1500.0}
PARTICLES = [(1e-4, 2650, 1000, 1e-3, 9.80665), (1e-4, 2500, 1.2, 1.8e-5, 9.80665),
             (1e-4, 800, 900, 0.1, 9.80665)]


def cd(name: str, re: Scalar, pair: tuple[float, float], kind: Kind) -> Scalar:
    """Evaluate an existing mathematical definition or its target float mirror."""
    if name in simple.METHODS:
        return simple.oracle(name, re) if kind is mp.mpf else simple.mirror(name, kind, kind(re))
    if name == "almedeij":
        return curve.almedeij(re) if kind is mp.mpf else curve.almedeij_mirror(kind(re))
    return shape.law(f"{name}_drag_coefficient", (mp if kind is mp.mpf else np, kind), (re, *pair))


def velocity(name: str, args: Sequence[float], pair: tuple[float, float], kind: Kind,
             *, external: bool = False) -> Scalar:
    """Solve the force balance: own high-precision bisection or scipy on numpy Cd."""
    d, rp, rf, mu, g = (kind(v) for v in args)
    ar = g * abs(rp - rf) / rf * d * (rf*d/mu) * (rf*d/mu)
    target = (kind(4) / kind(3)) * ar
    lo, hi = kind(0), target / kind(24)
    while cd(name, hi, pair, kind) * hi * hi < target:
        hi *= kind(2)
    if external:
        root = brentq(lambda r: cd(name, r, pair, np.float64) * r*r - target,
                      float(hi) * 1e-12, float(hi), xtol=1e-300, rtol=1e-15)
    else:
        for _ in range(260):
            mid = lo + (hi-lo) * kind(0.5)
            if mid in (lo, hi):
                break
            if cd(name, mid, pair, kind) * mid * mid < target:
                lo = mid
            else:
                hi = mid
        root = lo + (hi-lo) * kind(0.5)
    assert root <= LAWS[name]
    return root * mu / (rf * d)


def row(key: tuple[str, str], pair: tuple[float, float], args: Sequence[float],
        dtype: shape.FloatDtype, error: str = "-") -> str:
    """Create a row with rounded inputs and a mirror-derived power-of-two bound."""
    op, name = key
    a, b, *args = [float(dtype(v)) for v in (*pair, *args)]
    pair = (a, b)
    values = [op, name, repr(a), repr(b), *(repr(v) for v in args),
              *["0"] * (5 - len(args)), error]
    if error != "-":
        return "\t".join([*values, "-", "-", "-"])
    if op == "cd":
        exact = cd(name, mp.mpf(args[0]), pair, mp.mpf)
        measured = cd(name, dtype(args[0]), pair, dtype)
        external = (simple.fluids.drag_sphere(args[0], Method=simple.METHODS[name][0])
                    if name in simple.METHODS else
                    curve.fluids.drag_sphere(args[0], Method="Almedeij")
                    if name == "almedeij" else cd(name, args[0], pair, np.float64))
    else:
        exact = velocity(name, args, pair, mp.mpf)
        measured = velocity(name, args, pair, dtype)
        external = velocity(name, args, pair, np.float64, external=True)
    units = abs(mp.mpf(float(measured)) - exact) / (mp.mpf(float(np.finfo(dtype).eps)) * abs(exact))
    factor = 16
    while factor < 4 * units:
        factor *= 2
    assert abs(mp.mpf(float(external)) / exact - 1) <= mp.mpf("1e-6")
    return "\t".join([*values, mp.nstr(exact, 72), str(factor), repr(float(external))])

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    date = parser.parse_args().date
    header = (f"# gen_law_more.py v1; Python {platform.python_version()}; mpmath {mp.__version__}; "
              f"numpy {np.__version__}; scipy {shape.scipy.__version__}; "
              f"fluids {simple.fluids.__version__}; "
              f"date {date}; precision 70 digits\n"
              "# |y-o| <= k eps |o|; k power of 2 >= 4x mirror error, min 16; X within 1e-6 |o|\n"
              "# op\tlaw\ta\tb\td/re\trp\trf\tmu\tg\terror\to\tk\tx\n")
    with mp.workdps(70), np.errstate(all="ignore"):
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            rows = []
            for name, end in LAWS.items():
                pairs = [(1.0, 1.0), (0.7, 0.5)] if name == "holzer_sommerfeld" else (
                    [(1.0, 1.0), (1.2, 0.7)] if name == "tran_cong" else [(1.0, 1.0)])
                for a, b in pairs:
                    rows.extend(row(("cd", name), (a, b), [re], dtype)
                                for re in (1e-3, 0.1, 1.0, 10.0, 100.0, end))
                rows.extend(row(("v", name), (a, b), p, dtype) for p in PARTICLES)
                above = np.nextafter(dtype(end), dtype(np.inf))
                rows.append(row(("cd", name), (a, b), [above], dtype, "OutOfRange:re"))
                if len(pairs) == 2:
                    names = shape.SPEC[f"{name}_drag_coefficient"][1]
                    rows.append(row(("cd", name), (0, b), [10], dtype, f"InvalidInput:{names[1]}"))
                    bad = f"InvalidInput:{names[2]}"
                    rows.append(row(("cd", name), (a, 1.5), [10], dtype, bad))
            assert len(rows) == 76
            path = Path(__file__).resolve().parents[2] / "tests" / "data"
            (path / f"law_more{suffix}.tsv").write_text(
                header + "\n".join(rows) + "\n", encoding="utf-8")
