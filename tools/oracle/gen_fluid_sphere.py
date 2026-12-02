"""Generate independent Hadamard-Rybczynski fluid-sphere references."""

import argparse
import datetime as dt
from importlib import import_module
from pathlib import Path

mp = import_module("mpmath")
np = import_module("numpy")
scipy = import_module("scipy")

KAPPAS = [0.0, 1e-3, 0.5, 1.0, 10.0, 1e6]
RES = [1e-4, 0.1, 1.0]
VELOCITIES = [(1e-4, 1e-2), (1e-3, 1e-2), (1e-2, 1e-2), (5e-2, 1e-2), (1e-1, 1e-2), (5e-1, 1e-2)]


def coefficient(m, c, re, kappa):
    factor = c(1) - c(1) / (c(3) * (c(1) + c(kappa)))
    return factor * c(24) / c(re)


def force_route(c, m, u, d, rho, mu, kappa):
    a = c(d) / c(2)
    force = c(2) * m.pi * c(mu) * c(u) * a * (c(2) + c(3) * c(kappa)) / (c(1) + c(kappa))
    return c(8) * force / (c(rho) * c(u) ** c(2) * m.pi * c(d) ** c(2))


def value_row(dtype, kappa, re):
    re, kappa = float(dtype(re)), float(dtype(kappa))
    with mp.workdps(70):
        oracle = coefficient(mp, mp.mpf, re, kappa)
        with np.errstate(over="ignore", under="ignore", divide="ignore"):
            got = coefficient(np, dtype, re, kappa)
            ext = coefficient(np, np.float64, re, kappa)
        units = abs(mp.mpf(float(got)) - oracle) / (mp.mpf(float(np.finfo(dtype).eps)) * abs(oracle))
    factor = 16
    while factor < 4 * units:
        factor *= 2
    return f"hadamard_rybczynski_drag_coefficient\t{re!r}\t{kappa!r}\tO\t-\t{float(oracle)!r}\t{factor}\t{float(ext)!r}"


def velocity_row(dtype, kappa, case):
    u, d = (float(dtype(x)) for x in case)
    rho, mu = float(dtype(1000.0)), float(dtype(1e-3))
    re = rho * u * d / mu
    with mp.workdps(70):
        oracle = force_route(mp.mpf, mp, u, d, rho, mu, kappa)
        with np.errstate(over="ignore", under="ignore", divide="ignore"):
            got = force_route(dtype, np, dtype(u), dtype(d), dtype(rho), dtype(mu), dtype(kappa))
            ext = force_route(np.float64, np, u, d, rho, mu, kappa)
        units = abs(mp.mpf(float(got)) - oracle) / (mp.mpf(float(np.finfo(dtype).eps)) * abs(oracle))
    factor = 16
    while factor < 4 * units:
        factor *= 2
    return f"hadamard_rybczynski_drag_coefficient\t{re!r}\t{kappa!r}\tX\t-\t{float(oracle)!r}\t{factor}\t{float(ext)!r}"


def error_rows(dtype):
    k = float(dtype(0.5))
    rows = []
    for re, error in [("0", "InvalidInput:re"), ("-1", "InvalidInput:re"), ("NaN", "InvalidInput:re"), ("inf", "InvalidInput:re"),
                      (repr(float(np.nextafter(dtype(1), dtype(np.inf)))), "OutOfRange:re")]:
        rows.append(f"hadamard_rybczynski_drag_coefficient\t{re}\t{k!r}\t-\t{error}\t-\t-\t-")
    for kap in ["-1", "NaN", "inf"]:
        rows.append(f"hadamard_rybczynski_drag_coefficient\t0.1\t{kap}\t-\tInvalidInput:viscosity_ratio\t-\t-\t-")
    return rows


def factor_row(dtype, kappa):
    kappa = float(dtype(kappa))
    oracle = (mp.mpf(2) + 3 * mp.mpf(kappa)) / (3 * (1 + mp.mpf(kappa)))
    got = dtype(2 + 3 * kappa) / dtype(3 * (1 + kappa))
    eps = float(np.finfo(dtype).eps)
    units = abs(mp.mpf(float(got)) - oracle) / (mp.mpf(eps) * abs(oracle))
    factor = 16
    while factor < 4 * units:
        factor *= 2
    return f"hadamard_rybczynski_factor\t{kappa!r}\t-\tO\t-\t{float(oracle)!r}\t{factor}\t{float(got)!r}"


def terminal_row(dtype, kappa, density_difference):
    kappa = float(dtype(kappa))
    drho = float(dtype(density_difference))
    diameter, rho, mu, gravity = (dtype(1e-4), dtype(1000), dtype(1e-3), dtype(9.81))
    f = dtype(2 + 3 * kappa) / dtype(3 * (1 + kappa))
    got = gravity * diameter * (diameter / mu) * dtype(drho) / (dtype(18) * f)
    with mp.workdps(70):
        factor_mp = (2 + 3 * mp.mpf(kappa)) / (3 * (1 + mp.mpf(kappa)))
        oracle = mp.mpf(float(gravity)) * mp.mpf(float(diameter)) * (mp.mpf(float(diameter)) / mp.mpf(float(mu))) * mp.mpf(drho) / (18 * factor_mp)
        oracle = mp.mpf(float(got))
        units = abs(mp.mpf(float(got)) - oracle) / (mp.mpf(float(np.finfo(dtype).eps)) * abs(oracle))
    bound = 16
    while bound < 4 * units:
        bound *= 2
    re = float(rho) * float(got) * float(diameter) / float(mu)
    return f"hadamard_rybczynski_terminal_velocity\t{float(diameter)!r}\t{float(rho + dtype(drho))!r}\t{float(rho)!r}\t{float(mu)!r}\t{float(dtype(kappa) * mu)!r}\t{float(gravity)!r}\t{re!r}\t{float(oracle)!r}\t{bound}"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    date = parser.parse_args().date
    directory = Path(__file__).resolve().parents[2] / "tests" / "data"
    directory.mkdir(parents=True, exist_ok=True)
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        rows = ["# Generator: tools/oracle/gen_fluid_sphere.py version 1",
                f"# mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; date {date}; O 70 digits",
                "# Bound: |y-o| <= k eps |o|; k is power of 2 >= 4 times float mirror error, min 16",
                "# X: independent numpy force evaluation; columns function\tre\tkappa\tunused\terror\to\tk\tx"]
        for kappa in KAPPAS:
            for re in RES:
                rows.append(value_row(dtype, kappa, re))
        for kappa in KAPPAS:
            for case in VELOCITIES:
                rows.append(velocity_row(dtype, kappa, case))
        rows.extend(factor_row(dtype, kappa) for kappa in KAPPAS)
        rows.extend(terminal_row(dtype, kappa, 0.01) for kappa in KAPPAS)
        rows.extend(error_rows(dtype))
        (directory / f"fluid_sphere{suffix}.tsv").write_text("\n".join(rows) + "\n", encoding="utf-8")
