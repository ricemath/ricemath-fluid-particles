"""Generate additional sphere-fit data with independent O, X and float mirror routes."""

import argparse
import pathlib
import platform
from importlib import import_module

import numpy as np

# The optional oracle dependencies are loaded only when this standalone generator runs.
fluids = import_module("fluids")
mp = import_module("mpmath")

METHODS = {"engelund_hansen": ("Engelund_Hansen", 2e5), "graf": ("Graf", 2e5),
           "mikhailov_freire": ("Mikhailov_Freire", 118300.0)}


def oracle(name: str, raw: float) -> object:
    """Route O: the stated mathematical forms at 70 decimal digits."""
    re = mp.mpf(raw)
    if name == "engelund_hansen":
        return 24 / re + mp.mpf("1.5")
    if name == "graf":
        return 24 / re + mp.mpf("7.3") / (1 + mp.sqrt(re)) + mp.mpf("0.25")
    a = mp.mpf(1617933) / 2030 + re * (mp.mpf(178861) / 1063 + re * mp.mpf(1219) / 1084)
    b = mp.mpf(77531) / 422 + re * (mp.mpf(13529) / 976 - re / 71154)
    return (mp.mpf(3808) / 681) * a / b / re


def mirror(name: str, dt: type, re: np.floating) -> np.floating:
    """Round each operation and coefficient to the target type, independently of Rust."""
    if name == "engelund_hansen":
        return dt(24) / re + dt(1.5)
    if name == "graf":
        return dt(24) / re + dt(7.3) / (dt(1) + np.sqrt(re)) + dt(0.25)
    a = dt(1617933 / 2030) + re * (dt(178861 / 1063) + dt(1219 / 1084) * re)
    b = dt(77531 / 422) + re * (dt(13529 / 976) - dt(1 / 71154) * re)
    return dt(3808 / 681) * a / b / re


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    header = (f"# gen_drag_more_simple.py v1; Python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; fluids {fluids.__version__}; "
              f"date {args.date}; precision 70 digits\n"
              "# |y-o| <= k eps |o|; k = least power of 2 >= 4x mirror error in eps, >= 16\n"
              "# x: fluids float64, |x-o| <= 1e-6 |o|; inputs rounded to target type\n"
              "# function\ta1\terror\to\tk\tx\n")
    output = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    output.mkdir(parents=True, exist_ok=True)
    with mp.workdps(70):
        for dt, suffix in ((np.float64, ""), (np.float32, "_f32")):
            result = []
            for name, (method, end) in METHODS.items():
                inputs = [1e-38, 1e-12, *(10.0**i for i in range(-6, 6)), end,
                          np.nextafter(dt(end), dt(np.inf)), 0, -1, np.nan, np.inf]
                for raw in inputs:
                    re = dt(raw)
                    error, o, k, x = "-", "-", "-", "-"
                    if not np.isfinite(re) or re <= 0:
                        error = "InvalidInput"
                    elif re > dt(end):
                        error = "OutOfRange"
                    else:
                        exact = mp.mpf(oracle(name, float(re)))
                        x = repr(float(fluids.drag_sphere(float(re), Method=method)))
                        assert abs(mp.mpf(x) / exact - 1) <= mp.mpf("1e-6")
                        if exact > float(np.finfo(dt).max):
                            error = "NoValue"
                        else:
                            with np.errstate(over="ignore", invalid="ignore"):
                                measured = mirror(name, dt, re)
                            assert np.isfinite(measured)
                            units = abs(mp.mpf(float(measured)) - exact) / (
                                mp.mpf(float(np.finfo(dt).eps)) * abs(exact))
                            factor = 16
                            while factor < 4 * units:
                                factor *= 2
                            o, k = mp.nstr(exact, 72), str(factor)
                    result.append("\t".join(
                        (f"{name}_drag_coefficient", repr(float(re)), error, o, k, x)))
            (output / f"drag_more_simple{suffix}.tsv").write_text(
                header + "\n".join(result) + "\n", encoding="utf-8")
