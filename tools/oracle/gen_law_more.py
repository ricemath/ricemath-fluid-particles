"""Generate dispatch references independently of Rust: mpmath O, numpy/scipy X and mirrors."""
import argparse
import datetime
import platform
import sys
from pathlib import Path

# -I omits this directory; imports below are repository oracle definitions only.
sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_drag_more_curve as C
import gen_drag_more_shape as H
import gen_drag_more_simple as S
from scipy.optimize import brentq

mp, np = H.mp, H.np
LAWS = {**{n: end for n, (_, end) in S.METHODS.items()}, "almedeij": 1e6,
        "holzer_sommerfeld": 3e5, "tran_cong": 1500.0}
PARTICLES = [(1e-4, 2650, 1000, 1e-3, 9.80665), (1e-4, 2500, 1.2, 1.8e-5, 9.80665),
             (1e-4, 800, 900, 0.1, 9.80665)]


def cd(name, re, a, b, kind):
    """Evaluate an existing mathematical definition or its target float mirror."""
    if name in S.METHODS:
        return S.oracle(name, re) if kind is mp.mpf else S.mirror(name, kind, kind(re))
    if name == "almedeij":
        return C.almedeij(re) if kind is mp.mpf else C.almedeij_mirror(kind(re))
    return H.law(f"{name}_drag_coefficient", (mp if kind is mp.mpf else np, kind), (re, a, b))


def velocity(name, args, a, b, kind):
    """Solve the force balance: own high-precision bisection or scipy on numpy Cd."""
    d, rp, rf, mu, g = (kind(v) for v in args)
    target = kind(4) / kind(3) * d**3 * rf * abs(rp - rf) * g / mu**2
    hi = target / kind(24)
    while cd(name, hi, a, b, kind) * hi**2 < target:
        hi *= 2
    if kind is mp.mpf:
        lo = mp.mpf(0)
        for _ in range(260):
            mid = (lo + hi) / 2
            if cd(name, mid, a, b, kind) * mid**2 < target:
                lo = mid
            else:
                hi = mid
        root = (lo + hi) / 2
    else:
        root = brentq(lambda r: cd(name, r, a, b, np.float64) * r*r - target,
                      float(hi) * 1e-12, float(hi), xtol=1e-300, rtol=1e-15)
    assert root <= LAWS[name]
    return root * mu / (rf * d)


def row(op, name, a, b, args, dtype, error="-"):
    """Create a row with rounded inputs and a mirror-derived power-of-two bound."""
    a, b, *args = [float(dtype(v)) for v in (a, b, *args)]
    values = [op, name, repr(a), repr(b), *(repr(v) for v in args),
              *["0"] * (5 - len(args)), error]
    if error != "-":
        return "\t".join([*values, "-", "-", "-"])
    if op == "cd":
        exact = cd(name, mp.mpf(args[0]), a, b, mp.mpf)
        measured = cd(name, dtype(args[0]), a, b, dtype)
        external = (S.fluids.drag_sphere(args[0], Method=S.METHODS[name][0])
                    if name in S.METHODS else C.fluids.drag_sphere(args[0], Method="Almedeij")
                    if name == "almedeij" else cd(name, args[0], a, b, np.float64))
    else:
        exact = velocity(name, args, a, b, mp.mpf)
        # Mirror the bracket and bisection, rounding every operation to the target type.
        measured = terminal_mirror(name, args, a, b, dtype)
        external = velocity(name, args, a, b, np.float64)
    units = abs(mp.mpf(float(measured)) - exact) / (mp.mpf(float(np.finfo(dtype).eps)) * abs(exact))
    factor = 16
    while factor < 4 * units:
        factor *= 2
    assert abs(mp.mpf(float(external)) / exact - 1) <= mp.mpf("1e-6")
    return "\t".join([*values, mp.nstr(exact, 72), str(factor), repr(float(external))])


def terminal_mirror(name, args, a, b, t):
    """Float-only solve, independent of the implementation under test."""
    d, rp, rf, mu, g = map(t, args)
    ar = g * abs(rp - rf) / rf * d * (rf*d/mu) * (rf*d/mu)
    target = t(4/3) * ar
    lo, hi = t(0), target / t(24)
    while cd(name, hi, a, b, t) * hi * hi < target:
        hi *= t(2)
    for _ in range(200):
        mid = lo + (hi-lo) * t(0.5)
        if mid == lo or mid == hi:
            break
        if cd(name, mid, a, b, t) * mid * mid < target:
            lo = mid
        else:
            hi = mid
    return (lo + (hi-lo)*t(0.5)) * mu / (rf*d)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=datetime.date.fromisoformat)
    date = parser.parse_args().date
    header = (f"# gen_law_more.py v1; Python {platform.python_version()}; mpmath {mp.__version__}; "
              f"numpy {np.__version__}; scipy {H.scipy.__version__}; fluids {S.fluids.__version__}; "
              f"date {date}; precision 70 digits\n"
              "# |y-o| <= k eps |o|; k least power of two >= 4x mirror error, min 16; X within 1e-6 |o|\n"
              "# op\tlaw\ta\tb\td/re\trp\trf\tmu\tg\terror\to\tk\tx\n")
    with mp.workdps(70), np.errstate(all="ignore"):
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            rows = []
            for name, end in LAWS.items():
                pairs = [(1.0, 1.0), (0.7, 0.5)] if name == "holzer_sommerfeld" else (
                    [(1.0, 1.0), (1.2, 0.7)] if name == "tran_cong" else [(1.0, 1.0)])
                for a, b in pairs:
                    rows.extend(row("cd", name, a, b, [re], dtype)
                                for re in (1e-3, 0.1, 1.0, 10.0, 100.0, end))
                rows.extend(row("v", name, a, b, p, dtype) for p in PARTICLES)
                above = np.nextafter(dtype(end), dtype(np.inf))
                rows.append(row("cd", name, a, b, [above], dtype, "OutOfRange:re"))
                if len(pairs) == 2:
                    names = H.SPEC[f"{name}_drag_coefficient"][1]
                    rows.append(row("cd", name, 0, b, [10], dtype, f"InvalidInput:{names[1]}"))
                    rows.append(row("cd", name, a, 1.5, [10], dtype, f"InvalidInput:{names[2]}"))
            assert len(rows) == 76
            (Path(__file__).resolve().parents[2] / "tests" / "data" / f"law_more{suffix}.tsv").write_text(
                header + "\n".join(rows) + "\n", encoding="utf-8")
