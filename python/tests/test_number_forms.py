"""Number forms use one Python name and the forms selected by the library list."""

from fractions import Fraction

import pyrmathfluidparticles as fp
import pytest


def test_exact_fraction() -> None:
    """Given an exact ratio, when Stokes is called, then its result is a Fraction."""
    result = fp.stokes_drag_coefficient(Fraction(1, 2))
    assert isinstance(result, Fraction)
    assert result == 48


def test_unrepresentable_integer() -> None:
    """Given 2**53 + 1, when a rounded form gets it, then it is refused."""
    with pytest.raises(ValueError, match="integer"):
        fp.particle_reynolds_number(2**53 + 1, 1, 1, 1)
