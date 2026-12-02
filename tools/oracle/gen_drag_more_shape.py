"""Generate references of the Holzer-Sommerfeld and Tran-Cong drag laws; never imports the crate."""

import argparse
import datetime as dt
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy

Num = mp.mpf | np.floating | float
NumType = type[mp.mpf] | type[np.floating]

SHAPES = [1.0, 0.9, 0.7, 0.5, 0.2]
INVALID = ("NaN", "inf", "0", "-1")
INVALID_UNIT = (*INVALID, "1.5")
GRIDS = {
    "holzer_sommerfeld_drag_coefficient": [1e-6, *(10.0 ** n for n in range(-3, 6)), 3e5],
    "tran_cong_drag_coefficient": [1e-6, *(10.0 ** n for n in range(-3, 4)), 1500.0],
}
RE_MAX = {"holzer_sommerfeld_drag_coefficient": 3e5, "tran_cong_drag_coefficient": 1500.0}


def holzer(re: Num, p: Num, pc: Num, c: NumType = mp.mpf) -> Num:
    """Return the published form of Holzer-Sommerfeld (works in mpmath and numpy float64)."""
    log10 = mp.log10 if c is mp.mpf else np.log10
    return (c(8) / (re * pc ** c(0.5)) + c(16) / (re * p ** c(0.5))
            + c(3) / (re ** c(0.5) * p ** c(0.75))
            + c(0.42) * c(10) ** (c(0.4) * (-log10(p)) ** c(0.2)) / pc)


def tran(re: Num, r: Num, circ: Num, c: NumType = mp.mpf) -> Num:
    """Return the published form of Tran-Cong (works in mpmath and numpy float64)."""
    x = r * re
    root = circ ** c(0.5)
    return (c(24) * r / re * (c(1) + c(0.15) / root * x ** c(0.687))
            + c(0.42) * r * r / (root * (c(1) + c(42500) * x ** c(-1.16))))


def mirror_holzer(re: Num, p: Num, pc: Num) -> Num:
    """Return the Rust operation order in the float type of re."""
    t = type(re)
    shape = t(10) ** (t(0.4) * (-np.log10(p)) ** t(0.2))
    return (t(8) / (re * np.sqrt(pc)) + t(16) / (re * np.sqrt(p))
            + t(3) / (np.sqrt(re) * p ** t(0.75)) + t(0.42) * shape / pc)


def mirror_tran(re: Num, r: Num, circ: Num) -> Num:
    """Return the Rust operation order in the float type of re."""
    t = type(re)
    x = r * re
    root = np.sqrt(circ)
    return (t(24) * r / re * (t(1) + t(0.15) / root * x ** t(0.687))
            + t(0.42) * r * r / (root * (t(1) + t(42500) * x ** t(-1.16))))


LAWS = {
    "holzer_sommerfeld_drag_coefficient": (holzer, mirror_holzer),
    "tran_cong_drag_coefficient": (tran, mirror_tran),
}


def value_row(name: str, re: float, a: float, b: float, dtype: type) -> str:
    """Return one value row: oracle at 60 digits, bound factor from the mirror, and X."""
    plain, mirror = LAWS[name]
    re, a, b = (float(dtype(v)) for v in (re, a, b))
    with mp.workdps(60):
        oracle = plain(mp.mpf(re), mp.mpf(a), mp.mpf(b))
    with np.errstate(over="ignore", under="ignore", divide="ignore"):
        got = mirror(dtype(re), dtype(a), dtype(b))
        external = plain(np.float64(re), np.float64(a), np.float64(b), c=np.float64)
    assert np.isfinite(got), (name, re, a, b)
    assert np.isfinite(external), (name, re, a, b)
    with mp.workdps(60):
        units = (abs(mp.mpf(float(got)) - oracle)
                 / (mp.mpf(float(np.finfo(dtype).eps)) * abs(oracle)))
    factor = 16
    while factor < 4 * units:
        factor *= 2
    return (f"{name}\t{re!r}\t{a!r}\t{b!r}\t-\t{float(oracle)!r}\t{factor}\t{float(external)!r}")


def shape_args(name: str, re_index: int, shape_index: int) -> tuple[float, float]:
    """Return the two shape arguments of one value row."""
    s = SHAPES[shape_index]
    if name.startswith("holzer"):
        return s, SHAPES[(shape_index + re_index) % len(SHAPES)]
    return 1.0 / s ** 0.5, s


def error_rows(name: str, dtype: type) -> list[str]:
    """Return the error rows of one function."""
    names = ["re", "sphericity", "crosswise_sphericity"]
    good = {"re": "10.0", "sphericity": "0.7", "crosswise_sphericity": "0.5"}
    if name.startswith("tran"):
        names = ["re", "diameter_ratio", "circularity"]
        good = {"re": "10.0", "diameter_ratio": "1.2", "circularity": "0.7"}
    above = repr(float(np.nextafter(dtype(RE_MAX[name]), dtype(np.inf))))
    rows = [(dict(good, re=above), "OutOfRange:re")]
    for arg in names:
        bad = INVALID if arg in ("re", "diameter_ratio") else INVALID_UNIT
        rows.extend((dict(good, **{arg: text}), f"InvalidInput:{arg}") for text in bad)
    return [f"{name}\t{'\t'.join(row[n] for n in names)}\t{error}\t-\t-\t-" for row, error in rows]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    versions = (f"# mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__};"
                f" date {parser.parse_args().date}; O 60 digits")
    data = Path(__file__).resolve().parents[2] / "tests" / "data"
    data.mkdir(parents=True, exist_ok=True)
    for kind, suffix in ((np.float64, ""), (np.float32, "_f32")):
        rows = ["# Generator: tools/oracle/gen_drag_more_shape.py version 1",
                versions,
                "# Bound: |y-o| <= k eps |o|",
                "# k: least power of 2 >= 4 times numpy float mirror error, in eps units, min 16",
                "# X: numpy float64 of the published form",
                "# function\tre\ta\tb\terror\to\tk\tx"]
        for law, grid in GRIDS.items():
            for i, re in enumerate(grid):
                rows.extend(value_row(law, re, *shape_args(law, i, j), kind)
                            for j in range(len(SHAPES)))
            rows.extend(error_rows(law, kind))
        (data / f"drag_more_shape{suffix}.tsv").write_text(
            "\n".join(rows) + "\n", encoding="utf-8")
