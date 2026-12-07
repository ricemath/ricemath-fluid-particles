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
_names = [
    "DragLaw",
    "FluidParticlesError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoConvergenceError",
    "NoValueError",
    "OutOfRangeError",
    "__version__",
    "drag_law",
    "drag_law_f32",
]
for functions in (FUNCTIONS, SETTLING_FUNCTIONS, LAW_FUNCTIONS):
    _names += list(functions)
    globals().update(functions)
# The names come from the native table at import time; __init__.pyi is the static surface.
globals()["__all__"] = _names
