"""Generate wall-factor references independently of the Rust implementation."""

import argparse
import datetime as dt
from importlib import import_module
from pathlib import Path

import numpy as np

mp = import_module("mpmath")
scipy = import_module("scipy")
NAMES = ["francis", "haberman_sayre", "munroe", "di_felice"]
GRID = [0, 1e-8, *np.linspace(0.01, 0.9, 10), 1 - 2**-20]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    date = str(parser.parse_args().date)
    with mp.workdps(60):
        for single in (False, True):
            dtype: type[np.float32 | np.float64] = np.float32 if single else np.float64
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
                    # Route O uses decimal coefficients and the textbook forms at 60 digits.
                    c = mp.mpf
                    r, w = c(re), c(wall)
                    if name == "francis":
                        expected = ((1 - w) / (1 - c("0.475") * w))**4
                    elif name == "haberman_sayre":
                        expected = ((1 - c("2.105") * w + c("2.0865") * w**3
                                     - c("1.7068") * w**5 + c("0.72603") * w**6)
                                    / (1 - c("0.75857") * w**5))
                    elif name == "munroe":
                        expected = 1 - w**c("1.5")
                    else:
                        exponent = (c("3.3") + c("0.085") * r) / (1 + c("0.1") * r)
                        expected = ((1 - w) / (1 - c("0.33") * w))**exponent
                    factor = 16
                    external = 0.0
                    # Typed Horner mirror sets bounds; float64 direct polynomial is route X.
                    for direct in (False, True):
                        scalar = np.float64 if direct else dtype
                        r, w, one = scalar(re), scalar(wall), scalar(1)
                        if name == "francis":
                            base = (one - w) / (one - scalar("0.475") * w)
                            actual = (base * base) * (base * base)
                        elif name == "haberman_sayre":
                            if direct:
                                numerator = (one - scalar("2.105") * w + scalar("2.0865") * w**3
                                             - scalar("1.7068") * w**5 + scalar("0.72603") * w**6)
                            else:
                                numerator = (((((scalar("0.72603") * w - scalar("1.7068")) * w * w)
                                               + scalar("2.0865")) * w) * w
                                         - scalar("2.105")) * w + one
                            actual = numerator / (one - scalar("0.75857") * w**5) if direct else (
                                numerator / (one - scalar("0.75857") * w * w * w * w * w))
                        elif name == "munroe":
                            actual = one - np.power(w, scalar("1.5"))
                        else:
                            exponent = ((scalar("3.3") + scalar("0.085") * r)
                                        / (one + scalar("0.1") * r))
                            actual = np.power((one - w) / (one - scalar("0.33") * w), exponent)
                        if direct:
                            external = float(actual)
                        else:
                            units = (abs(mp.mpf(float(actual)) - expected)
                                     / (epsilon * abs(expected)))
                            while factor < 4 * units:
                                factor *= 2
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
