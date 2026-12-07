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
_TABLE_FUNCTIONS = {**FUNCTIONS, **SETTLING_FUNCTIONS, **LAW_FUNCTIONS}
globals().update(_TABLE_FUNCTIONS)
# The table names exist only at import time; __init__.pyi is the static surface.
globals()["__all__"] = [*__all__, *_TABLE_FUNCTIONS]
