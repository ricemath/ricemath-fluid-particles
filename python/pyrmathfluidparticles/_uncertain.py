"""Uncertain inputs: the slow path that runs only after the plain call rejects a nonnumber.

A measured object has ``nominal`` and ``std_dev`` attributes. It may have a method
``covariance(other)``; the correlation matrix is built from it. The package never imports a
measured-number library: the result is built with the caller's own operators as
``value + sum(g[i] * (x[i] - x[i].nominal))``.
"""

import ctypes as ct
import math
import warnings
from collections.abc import Callable
from typing import Any, TypeAlias

from ._errors import (
    BadCorrelationError,
    BadStdDevError,
    NearLimitWarning,
    UnavailableError,
    check,
)
from ._native import ERROR_DETAIL, LIB

Value: TypeAlias = Any  # a caller's measured object or number; no library is imported
_BAD_STD_DEV, _BAD_CORRELATION, _UNAVAILABLE = 8, 9, 10
_PROTOTYPED: set[str] = set()


class _Out(ct.Structure):
    _fields_ = [("value", ct.c_double), ("std_dev", ct.c_double), ("note", ct.c_int32)]


class _OutF32(ct.Structure):
    _fields_ = [("value", ct.c_float), ("std_dev", ct.c_float), ("note", ct.c_int32)]


def is_measured(x: object) -> bool:
    """Return whether x looks like a measured object (checked after the plain path failed)."""
    return not isinstance(x, (int, float)) and hasattr(x, "nominal") and hasattr(x, "std_dev")


def _native(name: str, *, f32: bool) -> Callable[..., int]:
    function = getattr(LIB, f"rm_fluidparticles_{name}_propagate" + ("_f32" if f32 else ""))
    key = function.__name__
    if key not in _PROTOTYPED:
        scalar, out = (ct.c_float, _OutF32) if f32 else (ct.c_double, _Out)
        argtypes = [
            ct.POINTER(scalar),
            ct.POINTER(scalar),
            ct.POINTER(scalar),
            ct.POINTER(out),
            ct.POINTER(scalar),
            ct.POINTER(ERROR_DETAIL),
        ]
        for attribute, declared in (("argtypes", argtypes), ("restype", ct.c_int32)):
            setattr(function, attribute, declared)
        _PROTOTYPED.add(key)
    return function


def _correlation(measured: list[Value]) -> list[float] | None:
    """Build a row-major correlation matrix from covariance, or None for independent inputs."""
    n = len(measured)
    matrix = [[1.0 if i == j else 0.0 for j in range(n)] for i in range(n)]
    used = False
    for i in range(n):
        for j in range(i + 1, n):
            a, b = measured[i], measured[j]
            if a is None or b is None:
                continue
            ua, ub = float(a.std_dev), float(b.std_dev)
            if a is b:
                r = 1.0
            elif hasattr(a, "covariance") and ua > 0 and ub > 0:
                r = float(a.covariance(b)) / (ua * ub)
            else:
                continue
            if r != 0.0:
                matrix[i][j] = matrix[j][i] = r
                used = True
    return [v for row in matrix for v in row] if used else None


def _raise(code: int, detail: Value, name: str, *, output: bool) -> None:
    kind = code & 255
    classes = {
        _BAD_STD_DEV: BadStdDevError,
        _BAD_CORRELATION: BadCorrelationError,
        _UNAVAILABLE: UnavailableError,
    }
    if kind not in classes:
        check(code, detail)
        return
    error = classes[kind](code, detail)
    if output and kind == _UNAVAILABLE:
        error.name = name
        error.args = (f"unavailable: output of {name} has no finite single-valued uncertainty",)
    elif kind == _BAD_STD_DEV:
        error.args = (f"{error.status_name}: std_dev: {error.reason}",)
    raise error


def dispatch(
    name: str,
    plain: Callable[..., float],
    *,
    f32: bool,
    bound: dict[str, Value],
    rejected: BaseException,
) -> Value:
    """Re-raise the plain path's error unless a measured object is present, else propagate."""
    if not any(is_measured(x) for x in bound.values()):
        raise rejected
    return call(name, list(bound), plain, f32=f32, bound=bound)


def call(
    name: str,
    params: list[str],
    plain: Callable[..., float],
    *,
    f32: bool,
    bound: dict[str, Value],
) -> Value:
    """Evaluate the plain function at the nominals and attach the first-order uncertainty."""
    xs = [bound[p] for p in params]
    flags = [is_measured(x) for x in xs]
    nominals = [float(x.nominal) if f else x for x, f in zip(xs, flags, strict=True)]
    value = plain(*nominals)
    scalar = ct.c_float if f32 else ct.c_double
    n = len(xs)
    sds = [float(x.std_dev) if f else 0.0 for x, f in zip(xs, flags, strict=True)]
    correlation = _correlation([x if f else None for x, f in zip(xs, flags, strict=True)])
    function = _native(name, f32=f32)
    values = (scalar * n)(*nominals)
    std_devs = (scalar * n)(*sds)
    matrix = (scalar * (n * n))(*correlation) if correlation else None
    out, gradient, detail = (_OutF32 if f32 else _Out)(), (scalar * n)(), ERROR_DETAIL()
    code = function(values, std_devs, matrix, ct.byref(out), gradient, ct.byref(detail))
    if code:
        _raise(code, detail, name, output=True)
    note = out.note
    if (note & 255) == 2 or math.isnan(out.std_dev):
        reason = f"output of {name} has no finite single-valued uncertainty"
        error = UnavailableError(_UNAVAILABLE, detail)
        error.name, error.args = name, (f"unavailable: {reason}",)
        raise error
    if note & 255 == 1:
        index = (note >> 8) - 1
        label = params[index] if 0 <= index < n else "input"
        warnings.warn(
            NearLimitWarning(f"{label}: the two-standard-deviation interval reaches a limit"),
            stacklevel=4,
        )
    result = value
    for i, (x, f) in enumerate(zip(xs, flags, strict=True)):
        if f:
            result = result + gradient[i] * (x - x.nominal)
    return result
