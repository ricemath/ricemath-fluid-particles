"""Unit-neutral particle numbers and drag coefficients through the C library."""

from ._errors import (
    FluidParticlesError,
    InvalidInputError,
    NoConvergenceError,
    NoValueError,
    OutOfRangeError,
)
from ._functions import FUNCTIONS, SETTLING_FUNCTIONS
from ._laws import LAW_FUNCTIONS, DragLaw, drag_law, drag_law_f32
from ._native import LIB, LibraryNotFoundError

__version__: str = LIB.rm_fluidparticles_version().decode("utf-8")
__all__ = [
    "DragLaw",
    "drag_law",
    "drag_law_f32",
    "FluidParticlesError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoConvergenceError",
    "NoValueError",
    "OutOfRangeError",
    "__version__",
]
for functions in (FUNCTIONS, SETTLING_FUNCTIONS, LAW_FUNCTIONS):
    __all__ += list(functions)
    globals().update(functions)
