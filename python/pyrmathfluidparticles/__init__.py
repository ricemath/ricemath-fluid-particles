"""Unit-neutral particle numbers and drag coefficients.

The pyo3 module ``_native_pyo3`` is used when it is present; else the ctypes layer over the C
library. Both give the same names, signatures and exception classes.
"""

try:
    from . import _native_pyo3 as _pyo3
except ImportError:
    _pyo3 = None

if _pyo3 is not None:
    from ._native_pyo3 import (
        BadCorrelationError,
        BadStdDevError,
        DragLaw,
        FluidParticlesError,
        InvalidInputError,
        LibraryNotFoundError,
        NearLimitWarning,
        NoConvergenceError,
        NoValueError,
        OutOfRangeError,
        UnavailableError,
        __version__,
        drag_law,
        drag_law_f32,
    )

    _TABLE_FUNCTIONS = {name: getattr(_pyo3, name) for name in vars(_pyo3)["_FUNCTION_NAMES"]}
else:
    from ._errors import (
        BadCorrelationError,
        BadStdDevError,
        FluidParticlesError,
        InvalidInputError,
        NearLimitWarning,
        NoConvergenceError,
        NoValueError,
        OutOfRangeError,
        UnavailableError,
    )
    from ._functions import (
        FUNCTIONS,
        MISSING_FUNCTIONS,
        SETTLING_FUNCTIONS,
        X34_FUNCTIONS,
    )
    from ._laws import LAW_FUNCTIONS, DragLaw, drag_law, drag_law_f32
    from ._native import LIB, LibraryNotFoundError

    __version__: str = LIB.rm_fluidparticles_version().decode("utf-8")
    _TABLE_FUNCTIONS = (
        FUNCTIONS | SETTLING_FUNCTIONS | LAW_FUNCTIONS | X34_FUNCTIONS | MISSING_FUNCTIONS
    )

from ._forms import wrap as _wrap_forms

_TABLE_FUNCTIONS = _wrap_forms(_TABLE_FUNCTIONS)

__all__ = [
    "BadCorrelationError",
    "BadStdDevError",
    "DragLaw",
    "FluidParticlesError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NearLimitWarning",
    "NoConvergenceError",
    "NoValueError",
    "OutOfRangeError",
    "UnavailableError",
    "__version__",
    "drag_law",
    "drag_law_f32",
]
globals().update(_TABLE_FUNCTIONS)
# The table names exist only at import time; __init__.pyi is the static surface.
globals()["__all__"] = [*__all__, *_TABLE_FUNCTIONS]
