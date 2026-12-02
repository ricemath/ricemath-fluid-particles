"""Generate settling-number data from independent mpmath and numpy definitions."""
import argparse
import pathlib
import platform
from importlib import import_module, util

import numpy as np

mp = import_module("mpmath")
scipy = import_module("scipy")
# Load the existing oracle definitions without modifying the isolated import path.
spec = util.spec_from_file_location("formulas", pathlib.Path(__file__).with_name("formulas.py"))
if spec is None or spec.loader is None:
    msg = "cannot load oracle formulas"
    raise ImportError(msg)
formulas = util.module_from_spec(spec)
spec.loader.exec_module(formulas)
NAMES = ["dimensionless_diameter", "dimensionless_velocity", "stokes_number",
         "ferguson_church_dimensionless_velocity"]
PARAMS = [["diameter", "rho_particle", "rho_fluid", "mu", "g"],
          ["velocity", "rho_particle", "rho_fluid", "mu", "g"],
          ["velocity", "diameter", "rho_particle", "mu", "length"],
          ["d_star", "c1", "c2"]]

CASES = []
for index in range(len(NAMES)):
    rows = [[size, rp, rf, mu, 9.81] if index < 2 else [-0.1, size, rp, mu, 0.01]
             for rp, rf, mu in ((2650, 1000, 1e-3), (7800, 1000, 1e-3),
                                (2650, 1.2, 1.8e-5), (7800, 1.2, 1.8e-5))
             for size in (1e-7, 1e-5, 1e-3, 0.1)]
    if index == 3:
        rows = [[ds, 18, c2, 1, 1] for ds in (0, 1e-3, 1, 100, 1e4)
                 for c2 in (0.4, 1, 1.2)]
    base = rows[-1]
    for j in range(len(PARAMS[index])):
        for bad in (np.nan, np.inf, -1, 0):
            row = base.copy()
            row[j] = bad
            rows.append(row)
    if index < 2:
        rows.extend(([0.1, 1000, 1000, 1e-3, 9.81],
                      [1e-20, 2650, 1000, 1e-30, 9.81]))
    CASES.append(rows)


def scaled(dt: type, numerator: list, denominator: list, degree: int) -> np.floating:
    """Float64 product/root mirror, rounded to the target type; no Rust calls."""
    ratio = np.prod(np.asarray(numerator, dtype=np.float64)) / np.prod(
        np.asarray(denominator, dtype=np.float64))
    return dt(ratio ** (1 / degree))


def mirror(index: int, dt: type, a: list) -> np.floating:
    """Target-rounded arithmetic used only to choose the per-row bound."""
    u, b, c, d, e = a
    if index == 0:
        return scaled(dt, [u, u, u, e, c, abs(b - c)], [d, d], 3)
    if index == 1:
        return scaled(dt, [abs(u)] * 3 + [c, c], [e, d, abs(b - c)], 3)
    if index == 2:
        return scaled(dt, [c, b, b, abs(u)], [dt(18), d, e], 1)
    if u == 0:
        return dt(0)
    viscous = scaled(dt, [u, u], [b], 1)
    inertial = scaled(dt, [u], [dt(0.75), c], 2)
    if not np.isfinite(viscous) or not np.isfinite(inertial):
        return dt(1) / (scaled(dt, [b], [u, u], 1)
                            + scaled(dt, [dt(0.75), c], [u], 2))
    small, large = min(viscous, inertial), max(viscous, inertial)
    return small / (dt(1) + small / large)


def generate(dt: type) -> str:
    """Round inputs first; compute O/X and a power-of-two bound without Rust."""
    rows = []
    for index, name in enumerate(NAMES):
        extreme = [[1e30, 2650, 1000, 1e-30, 9.81],
                   [1e30, 2650, 1000, 1e-30, 9.81],
                   [1e30, 1e30, 2650, 1e-30, 1e-30], [1e30, 18, 1, 1, 1]][index]
        for raw in (*CASES[index], extreme):
            a = [dt(v) for v in raw]
            error, o, factor, x = "-", "-", "-", "-"
            # Preserve validation order: the first invalid argument supplies the error name.
            signed = {0} if index in (1, 2) else set()
            zero_ok = signed | ({0} if index == 3 else set())
            error = next((param for j, param in enumerate(PARAMS[index])
                          if not np.isfinite(a[j]) or (j not in signed and a[j] < 0)
                          or (j not in zero_ok and a[j] == 0)), "-")
            if error == "-" and index == 1 and a[1] == a[2]:
                error = "NoValue"
            if error == "-":
                u, b, c, d, e = (mp.mpf(float(v)) for v in a)
                U, B, C, D, E = (np.float64(v) for v in a)
                if index == 0:
                    exact = mp.power(formulas.archimedes(u, b, c, d, e), 1 / mp.mpf(3))
                    external = U * np.power(E * C * abs(B - C) / D**2, 1 / 3)
                elif index == 1:
                    exact = abs(u) * mp.power(c**2 / (e * d * abs(b - c)), 1 / mp.mpf(3))
                    external = abs(U) * np.power(C**2 / (E * D * abs(B - C)), 1 / 3)
                elif index == 2:
                    exact = formulas.tau_o(b, c, d) * abs(u) / e
                    external = C * B**2 * abs(U) / (18 * D * E)
                else:
                    exact = u**2 / (b + mp.sqrt(mp.mpf("0.75") * c * u**3))
                    external = U**2 / (B + np.sqrt(0.75 * C * U**3))
                if exact > float(np.finfo(dt).max):
                    error = "NoValue"
                else:
                    x = repr(float(external))
                    assert abs(mp.mpf(x) - exact) <= mp.mpf("1e-6") * abs(exact)
                    measured = mirror(index, dt, a)
                    assert np.isfinite(measured)
                    units = abs(mp.mpf(float(measured)) - exact) / (
                        mp.mpf(float(np.finfo(dt).eps)) * abs(exact)) if exact else 0
                    k = 16
                    while k < 4 * units:
                        k *= 2
                    o, factor = mp.nstr(exact, 64), str(k)
            rows.append("\t".join([name, *(repr(float(v)) for v in a), error, o, factor, x]))
    return "\n".join(rows) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    header = (f"# gen_settling_numbers.py v1; Python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
              f"date {args.date}; precision 60 digits\n"
              "# |y-o| <= k eps |o|; k = power of 2 >= 4x numpy mirror error in eps, >= 16\n"
              "# X: numpy float64 definitions; |x-o| <= 1e-6 |o|; target-rounded inputs\n"
              "# function\ta1\ta2\ta3\ta4\ta5\terror\to\tk\tx\n")
    output = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    with mp.workdps(60), np.errstate(over="ignore", invalid="ignore"):
        for dt, suffix in ((np.float64, ""), (np.float32, "_f32")):
            (output / f"settling_numbers{suffix}.tsv").write_text(
                header + generate(dt), encoding="utf-8")
