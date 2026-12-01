"""Generate independent Almedeij and Ceylan data; never call the Rust crate."""

import argparse
import math
import platform
from pathlib import Path

import fluids
import mpmath as mp
import numpy as np
import scipy


def oracle(name: str, re: float) -> mp.mpf:
    """Route O: direct published expressions at 70 decimal digits."""
    r, q = mp.mpf(re), mp.mpf
    if name == "ceylan":
        return (
            1
            - q("0.5") * mp.exp(q("0.182"))
            + q("10.11") * r ** (-q(2) / 3) * mp.exp(q("0.952") * r ** (-q(1) / 4))
        )
    p1 = (
        (24 / r) ** 10 + (21 * r ** q("-0.67")) ** 10 + (4 * r ** q("-0.33")) ** 10 + q("0.4") ** 10
    )
    p2 = 1 / ((q("0.148") * r ** q("0.11")) ** -10 + q("0.5") ** -10)
    p3 = (q("1.57e8") * r ** q("-1.625")) ** 10
    p4 = 1 / ((q("6e-17") * r ** q("2.63")) ** -10 + q("0.2") ** -10)
    return (1 / (1 / (p1 + p2) + 1 / p3) + p4) ** q("0.1")


def mirror(name: str, re: float, dtype: type[np.float32] | type[np.float64]) -> np.floating:
    """Float mirror of the scaled method; bound source independent of Rust."""
    q, r = dtype, dtype(re)
    if name == "ceylan":
        return (
            q(1)
            - q(0.5) * np.exp(q(0.182))
            + q(10.11) * r ** (-q(2) / q(3)) * np.exp(q(0.952) * r ** q(-0.25))
        )
    a, b, c, d = q(24) / r, q(21) * r ** q(-0.67), q(4) * r ** q(-0.33), q(0.4)
    m, ten = max(a, b, c, d), q(10)
    p1 = (a / m) ** ten + (b / m) ** ten + (c / m) ** ten + (d / m) ** ten
    e = q(0.148) * r ** q(0.11)
    p2 = (e / m) ** ten / (q(1) + (e / q(0.5)) ** ten)
    s3 = (q(1.57e8) * r ** q(-1.625) / m) ** ten
    g = q(6e-17) * r ** q(2.63)
    p4 = (g / m) ** ten / (q(1) + (g / q(0.2)) ** ten)
    return m * (q(1) / (q(1) / (p1 + p2) + q(1) / s3) + p4) ** q(0.1)


def generate(date: str, dtype: type[np.float32] | type[np.float64]) -> None:
    """Write deterministic rows, including range ends and invalid arguments."""
    lines = [
        f"# gen_drag_more_curve.py v1; date={date}; Python={platform.python_version()}",
        (f"# mpmath={mp.__version__}; numpy={np.__version__}; scipy={scipy.__version__}; "
        f"fluids={fluids.__version__}; precision=70"),
        ("# bound: |y-o| <= k eps |o|; k least power of 2 >= 4x mirror "
        "relative error/eps, >=16; X <=1e-6 |o|"),
        "# function\ta1\terror\to\tk\tx",
    ]
    for name in ("almedeij", "ceylan"):
        values = ["1e-30", "1e-12"] if name == "almedeij" else []
        values += [f"1e{i}" for i in range(-6 if name == "almedeij" else -1, 7)] + [
            "3e5",
            "1000001",
            "0.09",
            "0",
            "-1",
            "nan",
            "inf",
        ]
        for raw in values:
            r = float(dtype(raw))
            error = "InvalidInput:re" if not math.isfinite(r) or r <= 0 else "-"
            if error == "-" and (r > 1e6 or (name == "ceylan" and r < float(dtype(0.1)))):
                error = "OutOfRange:re"
            o, k, x = "-", "-", "-"
            if error == "-":
                ref = oracle(name, r)
                with np.errstate(over="ignore", under="ignore"):
                    mirrored = float(mirror(name, r, dtype))
                units = abs(mp.mpf(mirrored) / ref - 1) / float(np.finfo(dtype).eps)
                k = str(2 ** max(4, math.ceil(mp.log(max(1, 4 * units), 2))))
                o = mp.nstr(ref, 50)
                try:
                    ext = fluids.drag.drag_sphere(r, Method=name.capitalize())
                except (OverflowError, ZeroDivisionError):
                    ext = math.nan
                if math.isfinite(ext):
                    if abs(mp.mpf(ext) / ref - 1) > mp.mpf("1e-6"):
                        raise ValueError(name, raw, "route X disagrees")
                    x = repr(ext)
            lines.append("\t".join([name + "_drag_coefficient", repr(r), error, o, k, x]))
    suffix = "_f32" if dtype == np.float32 else ""
    out = Path(__file__).resolve().parents[2] / "tests" / "data"
    out.mkdir(exist_ok=True)
    (out / f"drag_more_curve{suffix}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 70
    for kind in (np.float64, np.float32):
        generate(args.date, kind)
