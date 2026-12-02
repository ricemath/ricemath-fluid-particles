"""Given valid and invalid inputs, verify scalar results and per-call errors."""

import pytest

import ricemath_fluid_particles as fp


def test_examples() -> None:
    """Given the C example inputs, when called, then the documented values agree."""
    assert fp.stokes_drag_coefficient(0.5) == 48
    assert format(fp.archimedes_number(1e-4, 2650.0, 1000.0, 1e-3, 9.81), ".15g") == "16.1865"


def test_range_error() -> None:
    """Given Re 2, when Stokes runs, then its complete C error is preserved."""
    with pytest.raises(fp.OutOfRangeError) as caught:
        fp.stokes_drag_coefficient(2.0)
    error = caught.value
    assert (error.status, error.kind, error.position, error.name) == (258, 2, 0, "re")
    assert error.status_name == "out_of_range"
    assert error.reason == "above the upper end of the stated range of the correlation"
