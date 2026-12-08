"""The pyo3 exception classes are equal to the ctypes classes of _errors.py."""

import pytest
from pyrmathfluidparticles import _errors
from pyrmathfluidparticles._native import ERROR_DETAIL

NAMES = (
    "FluidParticlesError",
    "InvalidInputError",
    "OutOfRangeError",
    "NoValueError",
    "NoConvergenceError",
)
FIELDS = ("status", "kind", "status_name", "position", "name", "reason")
# Each kind 1 to 7, without and with an argument position, and a kind above 7.
STATUSES = (1, 2, 3, 4, 5, 6, 7, 257, 513, 1025, 1282, 2049, 8)


def ctypes_error(status: int, name: str, reason: str) -> _errors.FluidParticlesError:
    """Return the exception that the ctypes layer raises for status, field and reason."""
    detail = ERROR_DETAIL()
    detail.field = name.encode("utf-8")
    detail.reason = reason.encode("utf-8")
    with pytest.raises(_errors.FluidParticlesError) as raised:
        _errors.check(status, detail)
    return raised.value


def test_pyo3_error_classes_equal_ctypes_error_classes(native_pyo3: object) -> None:
    """Each class has the same name, base chain, doc and fields."""
    for name in NAMES:
        ours, theirs = getattr(native_pyo3, name), getattr(_errors, name)
        assert ours.__name__ == theirs.__name__
        assert [c.__name__ for c in ours.__mro__] == [c.__name__ for c in theirs.__mro__]
        assert ours.__doc__ == theirs.__doc__
        assert ours.__module__ == "pyrmathfluidparticles._native_pyo3"
    for status in STATUSES:
        mine = native_pyo3.FluidParticlesError(status, "re", "r")
        theirs = ctypes_error(status, "re", "r")
        for field in FIELDS:
            assert getattr(mine, field) == getattr(theirs, field), (status, field)
        assert set(vars(mine)) == set(vars(theirs))


@pytest.mark.parametrize("status", STATUSES)
def test_each_status_maps_to_the_same_error_class(native_pyo3: object, status: int) -> None:
    """The Rust error for a status raises the ctypes class and message for that status."""
    with pytest.raises(native_pyo3.FluidParticlesError) as raised:
        vars(native_pyo3)["_raise_for_status"](status)  # the test helper of the module
    mine = raised.value
    theirs = ctypes_error(status, mine.name, mine.reason)
    assert type(mine).__name__ == type(theirs).__name__
    assert str(mine) == str(theirs)
    for field in FIELDS:
        assert getattr(mine, field) == getattr(theirs, field), field
    if status & 255 in {1, 2} and status >> 8:
        assert mine.name
    expected_base = {1: ValueError, 2: ValueError, 3: ArithmeticError, 4: ArithmeticError}
    if status & 255 in expected_base:
        assert isinstance(mine, expected_base[status & 255])
