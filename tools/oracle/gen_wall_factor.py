"""Generate wall-factor references independently of the Rust implementation."""

import argparse
import datetime as dt
from importlib import import_module
from pathlib import Path
from typing import Any

import numpy as np

mp = import_module("mpmath")
scipy = import_module("scipy")
NAMES = ["francis", "haberman_sayre", "munroe", "di_felice"]
GRID = [0, 1e-8, *np.linspace(0.01, 0.9, 10), 1 - 2**-20]


def oracle(name: str, re: Any, wall: Any) -> Any:
    """Route O: decimal coefficients and textbook forms at 60 digits."""
    c = mp.mpf
    if name == "francis":
        return ((1 - wall) / (1 - c("0.475") * wall))**4
    if name == "haberman_sayre":
        return ((1 - c("2.105") * wall + c("2.0865") * wall**3
                 - c("1.7068") * wall**5 + c("0.72603") * wall**6)
                / (1 - c("0.75857") * wall**5))
    if name == "munroe":
        return 1 - wall**c("1.5")
    exponent = (c("3.3") + c("0.085") * re) / (1 + c("0.1") * re)
    return ((1 - wall) / (1 - c("0.33") * wall))**exponent


def mirror(name: str, re: np.floating, wall: np.floating, dtype: type,
           *, direct: bool = False) -> np.floating:
    """Typed Horner mirror for bounds; float64 direct polynomial for route X."""
    c = dtype
    one = c(1)
    if name == "francis":
        base = (one - wall) / (one - c("0.475") * wall)
        return (base * base) * (base * base)
    if name == "haberman_sayre":
        if direct:
            return ((one - c("2.105") * wall + c("2.0865") * wall**3
                     - c("1.7068") * wall**5 + c("0.72603") * wall**6)
                    / (one - c("0.75857") * wall**5))
        numerator = (((((c("0.72603") * wall - c("1.7068")) * wall * wall)
                       + c("2.0865")) * wall) * wall - c("2.105")) * wall + one
        return numerator / (one - c("0.75857") * wall * wall * wall * wall * wall)
    if name == "munroe":
        return one - np.power(wall, c("1.5"))
    exponent = (c("3.3") + c("0.085") * re) / (one + c("0.1") * re)
    return np.power((one - wall) / (one - c("0.33") * wall), exponent)


def generate(date: str, *, single: bool) -> None:
    """Write generated values and bounds for inputs rounded to the target type."""
    dtype: type[np.float32] | type[np.float64] = np.float32 if single else np.float64
    epsilon = mp.mpf(float(np.finfo("float32" if single else "float64").eps))
    rows = ["# Generator: tools/oracle/gen_wall_factor.py version 1",
            f"# mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}",
            f"# date {date}; O precision 60 decimal digits; X numpy float64",
            "# Bound: |y-o| <= k eps |o|; X within 1e-9 |o|",
            "# k: power of 2 >= 4 times typed mirror error in eps units, minimum 16",
            "# function\tre\twall_ratio\terror\to\tk\tx"]
    for name in NAMES:
        cases = [(re, wall) for re in ([0, 1, 1e5] if name == "di_felice" else [0])
                 for wall in GRID]
        if name == "di_felice":
            cases += [(re, 0.3) for re in (0.1, 10, 100, 1e3, 1e4)]
        for raw_re, raw_wall in cases:
            re, wall = float(dtype(raw_re)), float(dtype(raw_wall))
            expected = oracle(name, mp.mpf(re), mp.mpf(wall))
            actual = mirror(name, dtype(re), dtype(wall), dtype)
            units = abs(mp.mpf(float(actual)) - expected) / (epsilon * abs(expected))
            factor = 16
            while factor < 4 * units:
                factor *= 2
            external = float(mirror(name, np.float64(re), np.float64(wall), np.float64,
                                    direct=True))
            assert abs(mp.mpf(external) - expected) <= mp.mpf("1e-9") * abs(expected)
            rows.append(f"{name}_wall_factor\t{re!r}\t{wall!r}\t-\t"
                        f"{float(expected)!r}\t{factor}\t{external!r}")
        rows.extend(f"{name}_wall_factor\t0\t{bad}\tInvalidInput:wall_ratio\t-\t-\t-"
                    for bad in ("NaN", "inf", "-0.1", "1"))
        if name == "di_felice":
            rows.extend(f"{name}_wall_factor\t{bad}\t0\tInvalidInput:re\t-\t-\t-"
                        for bad in ("NaN", "inf", "-0.1"))
    suffix = "_f32" if single else ""
    path = Path(__file__).resolve().parents[2] / "tests" / "data"
    (path / f"wall_factor{suffix}.tsv").write_text("\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    date = str(parser.parse_args().date)
    with mp.workdps(60):
        generate(date, single=False)
        generate(date, single=True)
