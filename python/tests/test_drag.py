"""Given valid and invalid inputs, verify scalar results and per-call errors."""

import inspect
import os
import struct
from pathlib import Path

import pytest
import ricemath_fluid_particles as fp
from ricemath_fluid_particles._functions import FUNCTIONS


def test_examples() -> None:
    """Given the C example inputs, when called, then the documented values agree."""
    assert fp.stokes_drag_coefficient(0.5) == 48
    assert format(fp.archimedes_number(1e-4, 2650.0, 1000.0, 1e-3, 9.81), ".15g") == "16.1865"

    with pytest.raises(fp.OutOfRangeError) as caught:
        fp.stokes_drag_coefficient(2.0)
    error = caught.value
    assert (error.status, error.kind, error.position, error.name) == (258, 2, 0, "re")
    assert error.status_name == "out_of_range"
    assert error.reason == "above the upper end of the stated range of the correlation"


# Hex results copied from one run of the native Rust fixture_results example.
BITS = """
4049000000000000 0000000000000000 4247ffff 00000000
4054d55555555556 0000000000000000 42a6aaa9 00000000
3ef0f78bf6997e02 3f9091beaed1e510 3787bc5f 3c848df3
481c363cbf21f28a 4672eec2eb3869af 73977617 55ae9f7c
481c363cbf21f28a 4672eec2eb3869af 73977617 55ae9f7c
481c363cbf21f28a 4672eec2eb3869af 73977617 55ae9f7c
481c363cbf21f28a 4672eec2eb3869af 73977617 55ae9f7c
481c363cbf21f28a 4672eec2eb3869af 73977617 55ae9f7c
481c363cbf21f28a 4672eec2eb3869af 73977617 55ae9f7c
481c363cbf21f28a 4672eec2eb3869af 73977617 55ae9f7c
486cdfb3be6fb0b1 46b189e03cd61c11 758c4f24 56596639
481c363cbf21f28a 4672eec2eb3869af 73977617 55ae9f7c
481c363cbf21f28a 4672eec2eb3869b0 73977617 55ae9f7d
4176e381c9ed8c58 40d77c4a19858da2 4bb71c0e 46bbe250
4176e3733ee44f55 40d7772fa40839b8 4bb71b9a 46bbb97c
""".splitlines()[1:]


def test_core_bits() -> None:
    """Given two native cases per precision, when wrapped, then all 60 bits agree."""
    records = Path(os.environ["RICEMATH_FLUID_PARTICLES_RESULTS"]).read_text().splitlines()
    names = list(FUNCTIONS)[::2]
    for name, bits in zip(names, BITS, strict=True):
        for precision, suffix, fmt, expected in (
            ("f64", "", "d", bits.split()[:2]),
            ("f32", "_f32", "f", bits.split()[2:]),
        ):
            cases = [r.split("\t") for r in records if r.startswith(f"R\t{precision}\t{name}\t")]
            valid = [r for r in cases if r[5] == "0"][:2]
            for row, want in zip(valid, expected, strict=True):
                args = [struct.unpack(">d", bytes.fromhex(a))[0] for a in row[4].split(",")]
                value = getattr(fp, name + suffix)(*args)
                assert struct.pack("<" + fmt, value) == bytes.fromhex(want)[::-1]


@pytest.mark.parametrize("bad", [float("nan"), float("inf"), -1.0])
@pytest.mark.parametrize("name", list(FUNCTIONS))
def test_invalid(name: str, bad: float) -> None:
    """Given invalid arguments, when called, then each error names that argument."""
    params = inspect.signature(getattr(fp, name)).parameters
    for index, parameter in enumerate(params):
        if parameter == "velocity" and bad == -1.0:
            continue  # Signed velocity is valid in the Reynolds number definitions.
        args = [0.5] * len(params)
        args[index] = bad
        with pytest.raises(fp.InvalidInputError) as caught:
            getattr(fp, name)(*args)
        error = caught.value
        assert (error.kind, error.name, error.position) == (1, parameter, index)
        reason = "must be at least 0" if bad == -1.0 else "must be finite"
        assert error.reason == {"sphericity": "must be finite, greater than 0 and at most 1"}.get(
            parameter, reason
        )
