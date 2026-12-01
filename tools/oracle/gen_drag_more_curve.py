"""Generate references of the Almedeij and Ceylan drag curves; never imports the Rust crate."""

import argparse
import datetime as dt
from importlib import import_module
from pathlib import Path

import numpy as np

# The optional oracle dependencies are loaded only when this standalone generator runs.
mp = import_module("mpmath")
fluids = import_module("fluids")

GRID = [1e-30, 1e-12, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 0.1, 1.0, 10.0, 1e2, 1e3, 1e4, 1e5, 1e6, 3e5]
INVALID = ("0", "-1", "NaN", "inf")
RE_MAX = 1e6
CEYLAN_MIN = 0.1


def almedeij(re: object) -> object:
    """Return the plain published form of Almedeij in mpmath."""
    c = mp.mpf
    p1 = ((24 / re) ** 10 + (21 * re ** c("-0.67")) ** 10 + (4 * re ** c("-0.33")) ** 10
          + c("0.4") ** 10)
    p2 = 1 / ((c("0.148") * re ** c("0.11")) ** -10 + c("0.5") ** -10)
    p3 = (c("1.57e8") * re ** c("-1.625")) ** 10
    p4 = 1 / ((c("6e-17") * re ** c("2.63")) ** -10 + c("0.2") ** -10)
    return (1 / (1 / (p1 + p2) + 1 / p3) + p4) ** c("0.1")


def ceylan(re: object) -> object:
    """Return the complete correlation of Ceylan in mpmath."""
    c = mp.mpf
    return (1 - c("0.5") * mp.exp(c("0.182"))
            + c("10.11") * re ** (c(-2) / 3) * mp.exp(c("0.952") * re ** c("-0.25"))
            - c("0.03859") * re ** (c(-4) / 3) * mp.exp(c("1.30") * re ** c("-0.5"))
            + c("0.037e-4") * re * mp.exp(c("-0.125e-4") * re)
            - c("0.116e-10") * re ** 2 * mp.exp(c("-0.444e-5") * re))


def almedeij_mirror(re: np.floating) -> np.floating:
    """Return the scaled form of the Rust code in the float type of re."""
    t = type(re)
    one, ten = t(1), t(10)
    a = t(24) / re
    b = t(21) * re ** t(-0.67)
    c = t(4) * re ** t(-0.33)
    d = t(0.4)
    m = max(a, b, c, d)
    p1 = (a / m) ** ten + (b / m) ** ten + (c / m) ** ten + (d / m) ** ten
    scale = m ** ten
    p2 = one / ((t(0.148) * re ** t(0.11)) ** -ten + t(0.5) ** -ten)
    s1 = p1 + p2 / scale
    s3 = (t(1.57e8) * re ** t(-1.625) / m) ** ten
    p4 = one / ((t(6e-17) * re ** t(2.63)) ** -ten + t(0.2) ** -ten)
    return m * (one / (one / s1 + one / s3) + p4 / scale) ** t(0.1)


def ceylan_mirror(re: np.floating) -> np.floating:
    """Return the sum of the Rust code, term by term, in the float type of re."""
    t = type(re)
    first = t(1) - t(0.5) * np.exp(t(0.182))
    second = t(10.11) * re ** t(-2.0 / 3.0) * np.exp(t(0.952) * re ** t(-0.25))
    third = t(0.03859) * re ** t(-4.0 / 3.0) * np.exp(t(1.30) * re ** t(-0.5))
    fourth = t(0.037e-4) * re * np.exp(t(-0.125e-4) * re)
    fifth = t(0.116e-10) * re * re * np.exp(t(-0.444e-5) * re)
    return (((first + second) - third) + fourth) - fifth


def external(method: str, re: float) -> str:
    """Return the value of fluids in float64, or '-' when it overflows."""
    try:
        got = float(fluids.drag_sphere(re, Method=method))
    except OverflowError:
        return "-"
    return repr(got) if np.isfinite(got) else "-"


def value_row(name: str, raw: float, dtype: type) -> str:
    """Return one value row: oracle at 70 digits, bound factor from the mirror, and X."""
    plain, mirror, method = {
        "almedeij": (almedeij, almedeij_mirror, "Almedeij"),
        "ceylan": (ceylan, ceylan_mirror, "Ceylan"),
    }[name]
    re = float(dtype(raw))
    with mp.workdps(70):
        oracle = plain(mp.mpf(re))
    with mp.workdps(100):
        assert abs(oracle - plain(mp.mpf(re))) <= mp.mpf("1e-60") * abs(oracle)
    with np.errstate(over="ignore", under="ignore", divide="ignore"):
        got = mirror(dtype(re))
    assert np.isfinite(got), (name, re)
    with mp.workdps(70):
        units = (abs(mp.mpf(float(got)) - oracle)
                 / (mp.mpf(float(np.finfo(dtype).eps)) * abs(oracle)))
    factor = 16
    while factor < 4 * units:
        factor *= 2
    return (f"{name}_drag_coefficient\t{re!r}\t-\t{float(oracle)!r}\t{factor}"
            f"\t{external(method, re)}")


def generate(date: str, dtype: type, suffix: str) -> None:
    """Write the data file of one float type."""
    versions = (f"# mpmath {mp.__version__}; numpy {np.__version__};"
                f" fluids {fluids.__version__}; date {date}; O70 digits (checked at 100)")
    header = ["# Generator: tools/oracle/gen_drag_more_curve.py version 1",
              versions,
              "# Bound: |y-o| <= k eps |o|",
              "# k: least power of 2 >= 4 times mirror error in eps units, minimum 16",
              "# X: fluids drag_sphere in float64; '-' on overflow",
              "# function\ta1\terror\to\tk\tx"]
    rows = []
    for name in ("almedeij", "ceylan"):
        function = f"{name}_drag_coefficient"
        low = CEYLAN_MIN if name == "ceylan" else 0.0
        rows.extend(value_row(name, raw, dtype) for raw in GRID if raw >= low)
        above = float(np.nextafter(dtype(RE_MAX), dtype(np.inf)))
        bad = [(repr(above), "OutOfRange")]
        if name == "ceylan":
            bad.append((repr(float(dtype(0.09))), "OutOfRange"))
        bad.extend((raw, "InvalidInput") for raw in INVALID)
        rows.extend(f"{function}\t{raw}\t{error}:re\t-\t-\t-" for raw, error in bad)
    path = Path(__file__).resolve().parents[2] / "tests" / "data"
    path.mkdir(parents=True, exist_ok=True)
    (path / f"drag_more_curve{suffix}.tsv").write_text(
        "\n".join(header + rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    when = str(parser.parse_args().date)
    generate(when, np.float64, "")
    generate(when, np.float32, "_f32")
