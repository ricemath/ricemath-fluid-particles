"""Generate target-rounded edge values from the spec relations, without the crate."""

import datetime as dt
import importlib
import platform
import sys
from pathlib import Path
from typing import Protocol, Self, SupportsFloat

import mpmath as mp
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/oracle"))

shape = importlib.import_module("gen_drag_more_shape")


class OracleValue(SupportsFloat, Protocol):
    """Numeric operations required when classifying and serializing an oracle value."""

    def __abs__(self) -> Self:
        """Return the arbitrary-precision magnitude."""
        ...

    def __gt__(self, other: float, /) -> bool:
        """Compare the result with a target-type representability limit."""
        ...


def value(name: str, a: list[float]) -> OracleValue:
    """Evaluate the defining relation at 180 digits, including cancellation cases."""
    v = list(map(mp.mpf, a))
    c = mp.mpf
    r = v[0]
    if name.endswith("drag_coefficient"):
        return drag_value(name, a)
    if name.endswith("minimum_fluidization_reynolds"):
        first, second = {
            "wen_yu": ("33.7", "0.0408"),
            "chitester": ("28.7", "0.0494"),
            "grace": ("27.2", "0.0408"),
        }[name.removesuffix("_minimum_fluidization_reynolds")]
        return mp.sqrt(c(first) ** 2 + c(second) * r) - c(first)
    if name == "ergun_superficial_velocity":
        d, e, grad, rho, mu = v
        aa, bb = (
            c("1.75") * rho * (1 - e) / (e**3 * d),
            150 * mu * (1 - e) ** 2 / (e**3 * d**2),
        )
        return (mp.sqrt(bb**2 + 4 * aa * grad) - bb) / (2 * aa)
    return physical_value(name, v)


def drag_value(name: str, a: list[float]) -> OracleValue:
    """Evaluate small-Re drag at arbitrary precision without stable library rewrites."""
    c = mp.mpf
    r = c(a[0])
    if name in ("holzer_sommerfeld_drag_coefficient", "tran_cong_drag_coefficient"):
        return shape.law(name, (mp, c), a)
    if name == "stokes_drag_coefficient":
        return 24 / r
    if name == "morrison_drag_coefficient":
        x = r / 263000
        return (
            24 / r
            + c("2.6") * (r / 5) / (1 + (r / 5) ** c("1.52"))
            + c("0.411") * x ** c("-7.94") / (1 + x**-8)
            + r ** c("0.8") / 461000
        )
    if name == "swamee_ojha_drag_coefficient":
        return c("0.5") * (
            16 * ((24 / r) ** c("1.6") + (130 / r) ** c("0.72")) ** c("2.5")
            + ((40000 / r) ** 2 + 1) ** c("-0.25")
        ) ** c("0.25")

    raise ValueError(name)


def physical_value(name: str, v: list) -> OracleValue:
    """Evaluate transient, fluid-sphere and settling-number relations."""
    c = mp.mpf
    r = v[0]
    if name.startswith("stokes_transient"):
        time, tau, initial, terminal = v
        if name.endswith("velocity"):
            return terminal + (initial - terminal) * mp.exp(-time / tau)
        return terminal * time + (initial - terminal) * tau * (1 - mp.exp(-time / tau))
    if name == "hadamard_rybczynski_factor":
        return (2 + 3 * r) / (3 * (1 + r))
    if name == "hadamard_rybczynski_terminal_velocity":
        d, rp, rf, mu, mup, gravity = v
        factor = (2 * mu + 3 * mup) / (3 * (mu + mup))
        return gravity * d**2 * abs(rp - rf) / (18 * mu * factor)
    if name == "dimensionless_diameter":
        d, rp, rf, mu, gravity = v
        return (gravity * d**3 * rf * abs(rp - rf) / mu**2) ** (c(1) / 3)
    if name == "dimensionless_velocity":
        speed, rp, rf, mu, gravity = v
        return abs(speed) * (rf**2 / (gravity * mu * abs(rp - rf))) ** (c(1) / 3)
    raise ValueError(name)


def cases(dtype: type) -> list[tuple[str, list[float]]]:
    """Choose small, extreme, branch-neighbor and cancelling cases, independent of outputs."""
    rows = []
    rows.extend(
        (name + "_drag_coefficient", [re])
        for name in ("stokes", "morrison", "swamee_ojha")
        for re in (1.137e-38, 0.9137e-12, 1.1731e-12)
    )
    rows.extend(
        (name + "_minimum_fluidization_reynolds", [ar])
        for name in ("wen_yu", "chitester", "grace")
        for ar in (1.137e-30, 1.1731e-6)
    )
    rows.extend(
        ("ergun_superficial_velocity", [0.00137, 0.391, grad, 1000, 0.001])
        for grad in (1.137e-24, 1.1731e-9)
    )
    rows.extend(
        (name, [x, 1, 0, 1.731])
        for name in ("stokes_transient_velocity", "stokes_transient_distance")
        for x in (
            1.137e-20,
            float(np.nextafter(dtype(0.5), dtype(0))),
            0.5,
            float(np.nextafter(dtype(0.5), dtype(1))),
            1371,
        )
    )
    for shape in (1.137e-12, 0.99997):
        rows.extend(
            (
                ("holzer_sommerfeld_drag_coefficient", [0.371, shape, shape]),
                ("tran_cong_drag_coefficient", [0.371, shape, shape]),
            )
        )
    for contrast in (0, float(np.finfo(dtype).tiny), float(np.finfo(dtype).max)):
        rows.extend(
            (
                ("hadamard_rybczynski_factor", [contrast]),
                (
                    "hadamard_rybczynski_terminal_velocity",
                    [1.137e-5, 2500, 1000, 0.001, contrast, 9.81],
                ),
            )
        )
    rp = float(np.nextafter(dtype(1000), dtype(np.inf)))
    rows.extend(
        (name, [1.137e-5, rp, 1000, 0.001, 9.81])
        for name in ("dimensionless_diameter", "dimensionless_velocity")
    )
    return rows


def main() -> None:
    """Write independently evaluated rows with a fixed 64-epsilon relative bound."""
    rows = [
        (
            f"# tools/sverif/edge_points.py v1; {dt.datetime.now(dt.UTC).date()}; "
            f"Python {platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; scipy {shape.scipy.__version__}; "
            "fluids not used; O 180 digits"
        ),
        "type\tfunction\ta1\ta2\ta3\ta4\ta5\ta6\terror\to\tk",
    ]
    with mp.workdps(180):
        for dtype, label in ((np.float64, "f64"), (np.float32, "f32")):
            for name, raw in cases(dtype):
                a = [float(dtype(v)) for v in raw]
                oracle = value(name, a)
                error = "NoValue" if abs(oracle) > float(np.finfo(dtype).max) else "-"
                rows.append(
                    "\t".join(
                        [
                            label,
                            name,
                            *[format(v, ".17g") for v in a],
                            *["-"] * (6 - len(a)),
                            error,
                            "-" if error != "-" else format(float(oracle), ".17g"),
                            "64",
                        ]
                    )
                )
    (ROOT / "tests/sverif/generated/edge_points.tsv").write_text("\n".join(rows) + "\n")


if __name__ == "__main__":
    main()
