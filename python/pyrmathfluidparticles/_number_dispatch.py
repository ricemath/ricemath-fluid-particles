"""Select number forms while preserving plain calls through the active backend."""

import ctypes as ct
import inspect
import math
import sys
from collections.abc import Callable
from fractions import Fraction
from functools import wraps
from typing import Any

from ._errors import check
from ._native import ERROR_DETAIL, LIB
from ._number_forms import FORMS


class _Ratio(ct.Structure):
    """The signed numerator and denominator of the C rm_ratio ABI."""

    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


def _checked_float(value: int | Fraction | float) -> float:
    """Refuse integer rounding before a mixed call reaches the plain backend."""
    result = float(value)
    if isinstance(value, int) and result != value:
        msg = "integer is not exactly representable as a float"
        raise ValueError(msg)
    return result


def _ratio(value: int | Fraction) -> _Ratio:
    """Check the ABI bounds before ctypes can silently wrap an integer."""
    value = Fraction(value)
    if not -(2**63) <= value.numerator < 2**63 or not 0 < value.denominator < 2**63:
        msg = "integer numerator or denominator is outside the signed 64-bit ratio range"
        raise ValueError(msg)
    return _Ratio(value.numerator, value.denominator)


def _native_ratio(name: str, values: dict[str, Any]) -> float | Fraction:
    """Run the C ratio form and translate its result and per-call error detail."""
    parameters, _, kind, _ = FORMS[name]
    output_type = _Ratio if kind == "exact" else ct.c_double
    native = getattr(LIB, "rm_fluidparticles_" + name + "_ratio")
    native.argtypes = [ct.c_int32 if p == "law" else _Ratio for p in parameters.split()] + [
        ct.POINTER(output_type),
        ct.POINTER(ERROR_DETAIL),
    ]
    native.restype = ct.c_int32
    output, detail = output_type(), ERROR_DETAIL()
    args = [v if p == "law" else _ratio(v) for p, v in values.items()]
    check(native(*args, ct.byref(output), ct.byref(detail)), detail)
    return Fraction(output.num, output.den) if kind == "exact" else output.value


def _make(name: str, functions: dict[str, Callable[..., Any]]) -> Callable[..., Any]:
    """Create one wrapper from the generated table, with the existing signature."""
    plain = functions[name]
    signature = inspect.signature(plain)
    real_names = [p for p in signature.parameters if p != "law"]
    _, f32, ratio, _ = FORMS[name]

    @wraps(plain)
    def call(*args: Any, **kwargs: Any) -> Any:
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        values = [bound.arguments[p] for p in real_names]
        if any(isinstance(v, bool) for v in bound.arguments.values()):
            msg = "bool is not a real number argument"
            raise TypeError(msg)
        numpy = sys.modules.get("numpy")
        float32 = getattr(numpy, "float32", None)
        if f32 != "-" and float32 is not None and all(isinstance(v, float32) for v in values):
            return functions[name + "_f32"](*bound.args, **bound.kwargs)
        if ratio != "-" and any(isinstance(v, (int, Fraction)) for v in values):
            if all(isinstance(v, (int, Fraction)) for v in values):
                return _native_ratio(name, dict(bound.arguments))
            for p in real_names:
                value = bound.arguments[p]
                if isinstance(value, (int, Fraction)):
                    bound.arguments[p] = _checked_float(value)
        return plain(*bound.args, **bound.kwargs)

    return call


def _install(functions: dict[str, Callable[..., Any]]) -> dict[str, Callable[..., Any]]:
    """Wrap supported plain names; existing explicit f32 names stay available."""
    return functions | {name: _make(name, functions) for name in FORMS if name in functions}
