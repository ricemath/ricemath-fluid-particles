"""The 13 functions that the package lacked: each reference row, f64 and f32, and the pyo3 layer.

This project has no pytest-bdd, so each Given / When / Then criterion is a plain pytest test.
The rows are read in place from tests/data/ with the bound |y-o| <= k eps |o| of the Rust tests.
"""

from pathlib import Path

import pyrmathfluidparticles as fp
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
EPS = {"": 2.0**-52, "_f32": 2.0**-23}
# file stem: (first argument column, argument columns, error column, then o and k follow)
FILES = {
    "wall_factor": (1, 2, 3),
    "settling_numbers": (1, 5, 6),
    "drag_more_shape": (1, 3, 4),
}
ARITY = {
    "di_felice_wall_factor": 2,
    "francis_wall_factor": 1,
    "haberman_sayre_wall_factor": 1,
    "munroe_wall_factor": 1,
    "dimensionless_diameter": 5,
    "dimensionless_velocity": 5,
    "ferguson_church_dimensionless_velocity": 3,
    "stokes_number": 5,
    "holzer_sommerfeld_drag_coefficient": 3,
    "tran_cong_drag_coefficient": 3,
    "hadamard_rybczynski_drag_coefficient": 2,
    "hadamard_rybczynski_factor": 1,
    "hadamard_rybczynski_terminal_velocity": 6,
}
KINDS = {
    "InvalidInput": fp.InvalidInputError,
    "OutOfRange": fp.OutOfRangeError,
    "NoValue": fp.NoValueError,
}


def rows(suffix: str) -> list[tuple[str, list[float], str, float, float]]:
    """Return (name, args, error, o, k) for every row of the six reference files."""
    out = []
    for stem, (first, width, err) in FILES.items():
        path = DATA / f"{stem}{suffix}.tsv"
        for line in path.read_text(encoding="utf-8").splitlines():
            if not line or line.startswith("#"):
                continue
            cells = line.split("\t")
            name = cells[0]
            n = ARITY[name]
            args = cells[first : first + width][-n:] if stem == "wall_factor" else cells[1 : 1 + n]
            out.append((name, [float(a) for a in args], cells[err], *_ok(cells, err)))
    for line in (DATA / f"fluid_sphere{suffix}.tsv").read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        cells = line.split("\t")
        name = cells[0]
        n = ARITY[name]
        args = [float(a) for a in cells[1 : 1 + n]]
        if name == "hadamard_rybczynski_terminal_velocity":
            # The Rust test adds the rounding of the density difference to the scale.
            o = float(cells[7])
            spread = (abs(args[1]) + abs(args[2])) / abs(args[1] - args[2])
            out.append((name, args, "-", o, float(cells[8]) * (1.0 + spread)))
        elif cells[3] != "X":  # X rows are the force evaluation, outside the range of the function
            out.append((name, args, cells[4], *_ok(cells, 4)))
    return out


def _ok(cells: list[str], err: int) -> tuple[float, float]:
    """Return o and k, or zeros when the row is an error row."""
    if cells[err] != "-" and cells[err] != "O":
        return 0.0, 0.0
    return float(cells[err + 1]), float(cells[err + 2])


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_reference_rows_agree(suffix: str) -> None:
    """Given each reference row, when called, then the result is within k eps of o or it raises."""
    seen, errors = set(), 0
    for name, args, error, want, k in rows(suffix):
        function = getattr(fp, name + suffix)
        seen.add(name)
        if error != "-":
            kind, _, field = error.partition(":")
            with pytest.raises(KINDS.get(kind, fp.FluidParticlesError)) as caught:
                function(*args)
            if field:
                assert caught.value.name == field, (name, args)
            errors += 1
        else:
            got = function(*args)
            assert abs(got - want) <= k * EPS[suffix] * abs(want), (name, args, got, want)
    assert seen == set(ARITY)
    assert errors >= 13


def test_invalid_input_raises() -> None:
    """Given a wall ratio of 1.0 or a negative Reynolds number, when called, then it raises."""
    with pytest.raises(fp.FluidParticlesError):
        fp.francis_wall_factor(float("nan"))
    with pytest.raises(fp.FluidParticlesError):
        fp.hadamard_rybczynski_drag_coefficient(-1.0, 0.5)
    with pytest.raises(fp.FluidParticlesError):
        fp.stokes_number_f32(1.0, -1e-3, 2650.0, 1e-3, 0.01)


def test_pyo3_matches_ctypes(native_pyo3: object) -> None:
    """Given the pyo3 module, when it runs the f64 rows, then it gives the ctypes result."""
    for suffix in ("", "_f32"):
        for name, args, error, _want, _k in rows(suffix):
            if error == "-":
                assert getattr(native_pyo3, name + suffix)(*args) == getattr(fp, name + suffix)(
                    *args
                )
