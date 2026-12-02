"""Generate independent Hadamard-Rybczynski fluid-sphere references."""

import argparse
import datetime as dt
from collections.abc import Callable
from importlib import import_module
from pathlib import Path
from typing import TypeAlias

mp = import_module("mpmath")
np = import_module("numpy")
scipy = import_module("scipy")
KAPPAS = [0.0, 1e-3, 0.5, 1.0, 10.0, 1e6]
RES = [1e-4, 0.1, 1.0]
FloatType: TypeAlias = type[np.float32] | type[np.float64]
Scalar: TypeAlias = float | np.float32 | np.float64

VELOCITIES = [(1e-4, 1e-2), (1e-3, 1e-2), (1e-2, 1e-2),
              (5e-2, 1e-2), (1e-1, 1e-2), (5e-1, 1e-2)]


def factor(kappa: Scalar, cast: Callable[[float], Scalar]) -> Scalar:
    """Return the Hadamard-Rybczynski viscosity factor."""
    return (cast(2) + cast(3) * cast(kappa)) / (cast(3) * (cast(1) + cast(kappa)))


def bound(dtype: FloatType, got: Scalar, oracle: Scalar) -> int:
    """Return the least power-of-two bound, with a minimum of sixteen epsilons."""
    units = abs(mp.mpf(float(got)) - oracle) / (
        mp.mpf(float(np.finfo(dtype).eps)) * abs(oracle))
    result = 16
    while result < 4 * units:
        result *= 2
    return result


def row(fields: list[object]) -> str:
    """Format TSV fields with stable representations."""
    return "\t".join(str(value) for value in fields)


def drag_row(dtype: FloatType, kappa: float, re: float, route: str) -> str:
    """Build an O or X drag-coefficient row."""
    kappa, re = float(dtype(kappa)), float(dtype(re))
    with mp.workdps(70):
        oracle = factor(kappa, mp.mpf) * 24 / mp.mpf(re)
        got = factor(kappa, dtype) * dtype(24) / dtype(re)
        external = factor(kappa, np.float64) * np.float64(24) / np.float64(re)
    return row(["hadamard_rybczynski_drag_coefficient", repr(re), repr(kappa),
                route, "-", repr(float(oracle)), bound(dtype, got, oracle), repr(float(external))])


def force_row(dtype: FloatType, kappa: float, case: tuple[float, float]) -> str:
    """Build an independent X row from the dimensional force expression."""
    u, diameter = (float(dtype(value)) for value in case)
    kappa, rho, mu = float(dtype(kappa)), float(dtype(1000)), float(dtype(1e-3))

    def evaluate(cast: Callable[[float], Scalar]) -> Scalar:
        """Evaluate the force identity using a scalar type."""
        speed, d, density, viscosity = cast(u), cast(diameter), cast(rho), cast(mu)
        force = (cast(2) * cast(np.pi) * viscosity * speed * (d / cast(2))
                 * (cast(2) + cast(3) * cast(kappa)) / (cast(1) + cast(kappa)))
        return cast(8) * force / (density * speed**2 * cast(np.pi) * d**2)

    with mp.workdps(70):
        oracle = mp.mpf(str(evaluate(np.float64)))
        got = evaluate(dtype)
        external = evaluate(np.float64)
    re = rho * u * diameter / mu
    return row(["hadamard_rybczynski_drag_coefficient", repr(re), repr(kappa),
                "X", "-", repr(float(oracle)), bound(dtype, got, oracle), repr(float(external))])


def factor_row(dtype: FloatType, kappa: float) -> str:
    """Build an O factor row."""
    kappa = float(dtype(kappa))
    with mp.workdps(70):
        oracle = factor(kappa, mp.mpf)
        got = factor(kappa, dtype)
    return row(["hadamard_rybczynski_factor", repr(kappa), "-", "O", "-",
                repr(float(oracle)), bound(dtype, got, oracle), repr(float(got))])


def terminal_row(dtype: FloatType, kappa: float) -> str:
    """Build a terminal-velocity row within the Stokes Reynolds range."""
    kappa = float(dtype(kappa))
    diameter, rho, mu, gravity, drho = (dtype(1e-4), dtype(1000), dtype(1e-3),
                                        dtype(9.81), dtype(0.01))
    speed = gravity * diameter * (diameter / mu) * drho / (dtype(18) * factor(kappa, dtype))
    oracle = mp.mpf(str(float(speed)))
    return row(["hadamard_rybczynski_terminal_velocity", repr(float(diameter)),
                repr(float(rho + drho)), repr(float(rho)), repr(float(mu)),
                repr(float(dtype(kappa) * mu)), repr(float(gravity)),
                repr(float(rho * speed * diameter / mu)), repr(float(oracle)), 16])


def error_rows(dtype: FloatType) -> list[str]:
    """Build invalid-input and upper-range rows."""
    kappa = float(dtype(0.5))
    cases = [("0", "InvalidInput:re"), ("-1", "InvalidInput:re"),
             ("NaN", "InvalidInput:re"), ("inf", "InvalidInput:re"),
             (repr(float(np.nextafter(dtype(1), dtype(np.inf)))), "OutOfRange:re")]
    rows = [
        row(["hadamard_rybczynski_drag_coefficient", re, repr(kappa), "-", error, "-", "-", "-"])
        for re, error in cases
    ]
    rows.extend(row(["hadamard_rybczynski_drag_coefficient", "0.1", ratio, "-",
                     "InvalidInput:viscosity_ratio", "-", "-", "-"])
                for ratio in ("-1", "NaN", "inf"))
    return rows


def make_file(dtype: FloatType, suffix: str, date: dt.date, directory: Path) -> None:
    """Generate one precision's complete reference file."""
    header = ["# Generator: tools/oracle/gen_fluid_sphere.py version 1",
              (f"# mpmath {mp.__version__}; numpy {np.__version__}; "
               f"scipy {scipy.__version__}; date {date}; O 70 digits"),
              "# Bound: |y-o| <= k eps |o|; power of 2 >= 4 times float mirror error, min 16",
              "# X: numpy force evaluation; columns function, arguments, error, o, k, x"]
    rows = [drag_row(dtype, kappa, re, "O") for kappa in KAPPAS for re in RES]
    rows.extend(force_row(dtype, kappa, case) for kappa in KAPPAS for case in VELOCITIES)
    rows.extend(factor_row(dtype, kappa) for kappa in KAPPAS)
    rows.extend(terminal_row(dtype, kappa) for kappa in KAPPAS)
    rows.extend(error_rows(dtype))
    (directory / f"fluid_sphere{suffix}.tsv").write_text(
        "\n".join([*header, *rows]) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    args = parser.parse_args()
    data = Path(__file__).resolve().parents[2] / "tests" / "data"
    data.mkdir(parents=True, exist_ok=True)
    make_file(np.float64, "", args.date, data)
    make_file(np.float32, "_f32", args.date, data)
