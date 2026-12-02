"""Given settling inputs, verify native bindings and callback error handling."""

import pytest
import ricemath_fluid_particles as fp


def test_invalid_law() -> None:
    """Given law 12, when dispatched, then the C error identifies law."""
    with pytest.raises(fp.InvalidInputError) as caught:
        fp.drag_coefficient(12, 1.0, 0.5)
    assert (caught.value.status, caught.value.name) == (257, "law")
