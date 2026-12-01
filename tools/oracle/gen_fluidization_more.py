"""Generate independent minimum-fluidization references; never imports the Rust crate."""

import argparse
import datetime as dt
from importlib import import_module
from pathlib import Path

import numpy as np

# The optional oracle dependency is loaded only when this standalone generator runs.
mp = import_module("mpmath")

FITS = [("richardson", "25.7", "0.0365"), ("saxena_vogel", "25.28", "0.0571"),
        ("babu", "25.25", "0.0651"), ("thonglimp", "31.6", "0.0425")]
GRID = [0, 1e-6, 1e-3, 1, 1e2, 1e4, 1e6, 1e8, 1e10]


def generate(date: str, *, single: bool) -> None:
    """Write O at 70 digits, S at 100, X in float64 and a typed mirror bound."""
    dtype = np.float32 if single else np.float64
    epsilon = float(np.finfo("float32" if single else "float64").eps)
    header = ["# Generator: tools/oracle/gen_fluidization_more.py version 1",
              f"# mpmath {mp.__version__}; numpy {np.__version__}; date {date}; O70/S100 digits",
              "# Bound: |y-o| <= k eps |o|; zero requires exactly zero",
              "# k: least power of 2 >= 4 times mirror error in eps units, minimum 16",
              "# X: numpy float64 textbook root; omitted if farther than 1e-6 |o|",
              "# function\ta1\terror\to\tk\tx"]
    rows = []
    for name, first, second in FITS:
        function = f"{name}_minimum_fluidization_reynolds"
        for raw in GRID:
            ar = float(dtype(raw))
            with mp.workdps(70):
                a, b, arg = mp.mpf(first), mp.mpf(second), mp.mpf(ar)
                oracle = b * arg / (mp.sqrt(a * a + b * arg) + a)
            with mp.workdps(100):
                a, b = mp.mpf(first), mp.mpf(second)
                alternate = mp.sqrt(a * a + b * mp.mpf(ar)) - a
                assert abs(oracle - alternate) <= mp.mpf("1e-60") * abs(oracle)
                a, b, arg = dtype(first), dtype(second), dtype(ar)
                mirror = b * arg / (np.sqrt(a * a + b * arg) + a)
                units = (abs(mp.mpf(float(mirror)) - oracle)
                         / (mp.mpf(epsilon) * abs(oracle))) if oracle else 0
                factor = 16
                while factor < 4 * units:
                    factor *= 2
                external = np.sqrt(float(first) ** 2 + float(second) * ar) - float(first)
                x = (repr(float(external)) if abs(mp.mpf(float(external)) - oracle)
                     <= mp.mpf("1e-6") * abs(oracle) else "-")
            rows.append(f"{function}\t{ar!r}\t-\t{float(oracle)!r}\t{factor}\t{x}")
        rows.extend(f"{function}\t{bad}\tInvalidInput:ar\t-\t-\t-"
                    for bad in ("-1", "NaN", "inf"))
    suffix = "_f32" if single else ""
    path = Path(__file__).resolve().parents[2] / "tests" / "data"
    path.mkdir(parents=True, exist_ok=True)
    (path / f"fluidization_more{suffix}.tsv").write_text(
        "\n".join(header + rows) + "\n", encoding="utf-8")


def main() -> None:
    """Require an explicit ISO date for reproducible generation."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    date = str(parser.parse_args().date)
    generate(date, single=False)
    generate(date, single=True)


if __name__ == "__main__":
    main()
