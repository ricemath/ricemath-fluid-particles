"""Generate references of the Holzer-Sommerfeld and Tran-Cong drag laws; never imports the crate."""

import argparse
import datetime as dt
from collections.abc import Callable
from importlib import import_module
from pathlib import Path
from types import ModuleType

# Loaded by name: the oracle environment holds these packages.
mp = import_module("mpmath")
np = import_module("numpy")
scipy = import_module("scipy")
Scalar = mp.mpf | np.float32 | np.float64
FloatDtype = type[np.float32] | type[np.float64]

SHAPES = [1.0, 0.9, 0.7, 0.5, 0.2]
INVALID = ("NaN", "inf", "0", "-1")
HS, TC = "holzer_sommerfeld_drag_coefficient", "tran_cong_drag_coefficient"
GRIDS = {
    HS: [1e-6, *(10.0 ** n for n in range(-3, 6)), 3e5],
    TC: [1e-6, *(10.0 ** n for n in range(-3, 4)), 1500.0],
}
# name -> (re max, argument names, valid arguments for error rows)
SPEC = {
    HS: (3e5, ("re", "sphericity", "crosswise_sphericity"), ("10.0", "0.7", "0.5")),
    TC: (1500.0, ("re", "diameter_ratio", "circularity"), ("10.0", "1.2", "0.7")),
}


def law(name: str, kit: tuple[ModuleType, Callable[[float], Scalar]],
        args: tuple[float, ...]) -> Scalar:
    """Return the published form in module m (mpmath or numpy) with scalar type c."""
    m, c = kit
    re, a, b = (c(v) for v in args)
    if name == HS:
        return (c(8) / (re * m.sqrt(b)) + c(16) / (re * m.sqrt(a))
                + c(3) / (m.sqrt(re) * a ** c(0.75))
                + c(0.42) * c(10) ** (c(0.4) * (-m.log10(a)) ** c(0.2)) / b)
    x, root = a * re, m.sqrt(b)
    return (c(24) * a / re * (c(1) + c(0.15) / root * x ** c(0.687))
            + c(0.42) * a * a / (root * (c(1) + c(42500) * x ** c(-1.16))))


def value_row(name: str, args: tuple[float, ...], dtype: FloatDtype) -> str:
    """Return one value row: O at 60 digits, bound factor from the float mirror, and X."""
    re, a, b = (float(dtype(v)) for v in args)
    args = (re, a, b)
    with mp.workdps(60):
        oracle = law(name, (mp, mp.mpf), args)
        with np.errstate(over="ignore", under="ignore", divide="ignore"):
            got = law(name, (np, dtype), args)
            external = law(name, (np, np.float64), args)
        assert np.isfinite(got), (name, re, a, b)
        eps = mp.mpf(float(np.finfo(dtype).eps))
        units = abs(mp.mpf(float(got)) - oracle) / (eps * abs(oracle))
    factor = 16
    while factor < 4 * units:
        factor *= 2
    return f"{name}\t{re!r}\t{a!r}\t{b!r}\t-\t{float(oracle)!r}\t{factor}\t{float(external)!r}"


def error_rows(name: str, dtype: FloatDtype) -> list[str]:
    """Return the error rows of one function."""
    re_max, names, good = SPEC[name]
    base = dict(zip(names, good, strict=True))
    cases = [("re", repr(float(np.nextafter(dtype(re_max), dtype(np.inf)))), "OutOfRange")]
    for i, arg in enumerate(names):
        texts = INVALID if (i < 2 and name == TC) or i == 0 else (*INVALID, "1.5")
        cases.extend((arg, text, "InvalidInput") for text in texts)
    rows = [(base | {arg: text}, f"{kind}:{arg}") for arg, text, kind in cases]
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
        for fn, grid in GRIDS.items():
            for i, re in enumerate(grid):
                for j, s in enumerate(SHAPES):
                    args = (s, SHAPES[(j + i) % 5]) if fn == HS else (1.0 / s ** 0.5, s)
                    rows.append(value_row(fn, (re, *args), kind))
            rows.extend(error_rows(fn, kind))
        (data / f"drag_more_shape{suffix}.tsv").write_text(
            "\n".join(rows) + "\n", encoding="utf-8")
