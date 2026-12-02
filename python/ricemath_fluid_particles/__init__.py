"""Unit-neutral particle numbers and drag coefficients through the C library."""

from ._errors import (
    FluidParticlesError,
    InvalidInputError,
    NoConvergenceError,
    NoValueError,
    OutOfRangeError,
)
from ._functions import FUNCTIONS
from ._native import LIB, LibraryNotFoundError

__version__: str = LIB.rm_fluidparticles_version().decode("utf-8")
__all__ = [
    "FluidParticlesError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoConvergenceError",
    "NoValueError",
    "OutOfRangeError",
    "__version__",
]
__all__ += list(FUNCTIONS)
globals().update(FUNCTIONS)
