"""Generate references of the Almedeij and Ceylan drag curves; never imports the Rust crate."""

import argparse
import datetime as dt
import importlib
from collections.abc import Callable
from pathlib import Path

import mpmath as mp
import numpy as np

# Loaded by name: fluids is only in the oracle environment (route X).
fluids = importlib.import_module("fluids")
GRID = [1e-30, 1e-12, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 0.1, 1.0, 10.0, 1e2, 1e3, 1e4, 1e5, 1e6, 3e5]


def almedeij(re: float, num: Callable[[str], float]) -> float:
    """Return the plain published form of Almedeij."""
    p1 = ((num("24") / re) ** 10 + (num("21") * re ** num("-0.67")) ** 10
          + (num("4") * re ** num("-0.33")) ** 10 + num("0.4") ** 10)
    p2 = 1 / ((num("0.148") * re ** num("0.11")) ** -10 + num("0.5") ** -10)
    p3 = (num("1.57e8") * re ** num("-1.625")) ** 10
    p4 = 1 / ((num("6e-17") * re ** num("2.63")) ** -10 + num("0.2") ** -10)
    return (1 / (1 / (p1 + p2) + 1 / p3) + p4) ** num("0.1")


def almedeij_mirror(re: float, num: Callable[[str], float]) -> float:
    """Return the scaled form of the Rust code in the float type of num."""
    one, ten = num("1"), num("10")
    a = num("24") / re
    b = num("21") * re ** num("-0.67")
    c = num("4") * re ** num("-0.33")
    d = num("0.4")
    m = max(a, b, c, d)
    p1 = (a / m) ** ten + (b / m) ** ten + (c / m) ** ten + (d / m) ** ten
    scale = m ** ten
    p2 = one / ((num("0.148") * re ** num("0.11")) ** -ten + num("0.5") ** -ten)
    s1 = p1 + p2 / scale
    s3 = (num("1.57e8") * re ** num("-1.625") / m) ** ten
    p4 = one / ((num("6e-17") * re ** num("2.63")) ** -ten + num("0.2") ** -ten)
    return m * (one / (one / s1 + one / s3) + p4 / scale) ** num("0.1")


def ceylan(re: float, num: Callable[[str], float], exp: Callable[[float], float]) -> float:
    """Return the complete correlation of Ceylan, summed from left to right as in Rust."""
    return (num("1") - num("0.5") * exp(num("0.182"))
            + num("10.11") * re ** (num("-2") / num("3"))
            * exp(num("0.952") * re ** num("-0.25"))
            - num("0.03859") * re ** (num("-4") / num("3")) * exp(num("1.30") * re ** num("-0.5"))
            + num("0.037e-4") * re * exp(num("-0.125e-4") * re)
            - num("0.116e-10") * re * re * exp(num("-0.444e-5") * re))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    versions = (f"# mpmath {mp.__version__}; numpy {np.__version__};"
                f" fluids {fluids.__version__}; date {parser.parse_args().date};"
                " O70 digits (checked at 100)")
    data = Path(__file__).resolve().parents[2] / "tests" / "data"
    data.mkdir(parents=True, exist_ok=True)
    for kind, suffix in ((np.float64, ""), (np.float32, "_f32")):
        rows = ["# Generator: tools/oracle/gen_drag_more_curve.py version 1",
                versions,
                "# Bound: |y-o| <= k eps |o|",
                "# k: least power of 2 >= 4 times mirror error in eps units, minimum 16",
                "# X: fluids drag_sphere in float64; '-' on overflow",
                "# function\ta1\terror\to\tk\tx"]
        for method, low in (("Almedeij", 0.0), ("Ceylan", 0.1)):
            function = f"{method.lower()}_drag_coefficient"
            for point in (value for value in GRID if value >= low):
                re = float(kind(point))
                oracles = []
                for digits in (70, 100):
                    with mp.workdps(digits):
                        x = mp.mpf(re)
                        oracles.append(almedeij(x, mp.mpf) if method == "Almedeij"
                                       else ceylan(x, mp.mpf, mp.exp))
                oracle = oracles[0]
                with np.errstate(over="ignore", under="ignore", divide="ignore"):
                    got = (almedeij_mirror(kind(re), kind) if method == "Almedeij"
                           else ceylan(kind(re), kind, np.exp))
                assert np.isfinite(got), (method, re)
                with mp.workdps(100):
                    assert abs(oracle - oracles[1]) <= mp.mpf("1e-60") * abs(oracle)
                    eps = mp.mpf(float(np.finfo(kind).eps))
                    units = abs(mp.mpf(float(got)) - oracle) / (eps * abs(oracle))
                factor = 16
                while factor < 4 * units:
                    factor *= 2
                # X is the value of fluids in float64, or '-' when fluids overflows.
                try:
                    external = float(fluids.drag_sphere(re, Method=method))
                except OverflowError:
                    external = np.inf
                shown = repr(external) if np.isfinite(external) else "-"
                rows.append(f"{function}\t{re!r}\t-\t{float(oracle)!r}\t{factor}\t{shown}")
            bad = [(repr(float(np.nextafter(kind(1e6), kind(np.inf)))), "OutOfRange")]
            if low > 0.0:
                bad.append((repr(float(kind(0.09))), "OutOfRange"))
            bad.extend((text, "InvalidInput") for text in ("0", "-1", "NaN", "inf"))
            rows.extend(f"{function}\t{text}\t{error}:re\t-\t-\t-" for text, error in bad)
        (data / f"drag_more_curve{suffix}.tsv").write_text(
            "\n".join(rows) + "\n", encoding="utf-8")
