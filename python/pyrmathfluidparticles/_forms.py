"""One public name for the plain, f32, integer and ratio forms of a function.

The name looks at the types of its real arguments:

* all ``float``: the plain form, called as before (same bits);
* all ``numpy.float32``: the f32 form (numpy is never imported here);
* ``int`` or ``fractions.Fraction`` only: the integer or ratio form of the C library;
* a ``float`` (or ``numpy.float32``) beside an ``int`` or ``Fraction``: the plain form; each
  ``int`` must be held by a float without loss, else ``OverflowError``;
* ``bool`` is refused with ``TypeError``; any other object (for example a measured number) goes to
  the plain form unchanged, which handles it as before.

An exact ratio form gives a ``fractions.Fraction``; the rounded forms give a ``float``.
The table of forms is generated from docs/number-forms.tsv (tools/gen_python_forms.py).
"""

import ctypes as ct
import functools
import inspect
from collections.abc import Callable
from fractions import Fraction
from typing import Any

from ._forms_table import FORMS_TEXT, NO_C_FORM

__all__ = ["FORMS", "NO_C_FORM", "call_ratio", "wrap"]

_EXACT_INT = 2**53  # a float holds each integer up to this size
_INT64 = 2**63


class _Ratio(ct.Structure):
    """The C type ``rm_ratio``: a numerator and a denominator."""

    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


def _parse() -> dict[str, tuple[str, bool, bool, tuple[str, ...]]]:
    table = {}
    for line in FORMS_TEXT.splitlines():
        name, ratio, integer, f32, parameters = line.split()
        table[name] = (
            ratio,
            integer == "i64",
            f32 == "f32",
            tuple(parameters.split(",")),
        )
    return table


FORMS = _parse()
_PROTOTYPED: dict[str, Any] = {}


def _kind(x: object) -> str:
    """Return f (float), s (numpy.float32), i (int), q (Fraction) or o (another object)."""
    kind = type(x)
    if kind is float:
        return "f"
    if kind is bool or (kind.__module__ == "numpy" and kind.__name__ == "bool"):
        raise TypeError("a bool is not a number here; use 0 or 1 or 0.0 or 1.0")
    if kind.__module__ == "numpy" and kind.__name__ == "float32":
        return "s"
    for base, code in ((float, "f"), (bool, "b"), (int, "i"), (Fraction, "q")):
        if isinstance(x, base):
            if code == "b":
                raise TypeError("a bool is not a number here; use 0 or 1 or 0.0 or 1.0")
            return code
    return "o"


def _as_float(x: object, kind: str) -> Any:
    """Return x as a float for the plain form; an int that a float cannot hold is an error."""
    if kind == "i":
        assert isinstance(x, int)
        if abs(x) > _EXACT_INT:
            raise OverflowError(
                f"the integer {x} is not held exactly by a float (limit 2**53)"
            )
        return float(x)
    if kind in ("q", "s"):
        return float(x)  # type: ignore[arg-type]
    return x


def _native(name: str, integer: bool, exact: bool) -> Any:
    from ._native import ERROR_DETAIL, LIB

    suffix = "_i64" if integer else "_ratio"
    key = name + suffix
    if key not in _PROTOTYPED:
        function = getattr(LIB, f"rm_fluidparticles_{key}")
        count = len(FORMS[name][3])
        scalar = ct.c_int64 if integer else _Ratio
        out = _Ratio if exact else ct.c_double
        function.argtypes = [scalar] * count + [
            ct.POINTER(out),
            ct.POINTER(ERROR_DETAIL),
        ]
        function.restype = ct.c_int32
        _PROTOTYPED[key] = function
    return _PROTOTYPED[key]


def _raise(status: int, detail: Any) -> None:
    import pyrmathfluidparticles as package

    classes = {
        1: package.InvalidInputError,
        2: package.OutOfRangeError,
        3: package.NoValueError,
        4: package.NoConvergenceError,
    }
    raise classes.get(status & 255, package.FluidParticlesError)(status, detail)


def call_ratio(
    name: str, pairs: list[tuple[int, int]], *, integer: bool = False
) -> Any:
    """Call the C ratio form (or the integer form) with (numerator, denominator) pairs.

    A denominator of 0 gives the native InvalidInputError; a value outside 64 bits gives
    OverflowError. A rounded form accepts only values that a float holds exactly (up to 2**53).
    """
    from ._native import ERROR_DETAIL

    kind = FORMS[name][0]
    exact = kind == "exact"
    function = _native(name, integer, exact)
    for num, den in pairs:
        if not (-_INT64 <= num < _INT64 and 0 <= den < _INT64):
            raise OverflowError(f"{num}/{den} does not fit in 64 bits")
        if not exact and (abs(num) > _EXACT_INT or den > _EXACT_INT):
            raise OverflowError(
                f"{num}/{den} is not held exactly by a float (limit 2**53)"
            )
    out = _Ratio() if exact else ct.c_double()
    detail = ERROR_DETAIL()
    arguments = [n for n, _ in pairs] if integer else [_Ratio(n, d) for n, d in pairs]
    status = function(*arguments, ct.byref(out), ct.byref(detail))
    if status:
        _raise(status, detail)
    return Fraction(out.num, out.den) if exact else out.value


def wrap(table: dict[str, Callable[..., Any]]) -> dict[str, Callable[..., Any]]:
    """Return the table with each function that has a form replaced by its type-looking name."""
    result = dict(table)
    for name, (_, has_integer, has_f32, _) in FORMS.items():
        plain = table.get(name)
        if plain is None:
            continue
        f32 = table.get(name + "_f32") if has_f32 else None
        result[name] = _make(name, plain, f32, has_integer)
    return result


def _make(
    name: str,
    plain: Callable[..., Any],
    f32: Callable[..., Any] | None,
    has_integer: bool,
) -> Callable[..., Any]:
    signature = inspect.signature(plain)
    ratio_kind = FORMS[name][0]

    @functools.wraps(plain)
    def call(*args: Any, **kwargs: Any) -> Any:
        if kwargs:
            args = signature.bind(*args, **kwargs).args
        for x in args:
            if type(x) is not float:
                break
        else:
            return plain(*args)
        kinds = [_kind(x) for x in args]
        if "o" in kinds or not args:
            return plain(*args)
        if set(kinds) == {"s"} and f32 is not None:
            return f32(*[float(x) for x in args])
        if not ({"f", "s"} & set(kinds)):
            pairs = [
                (x, 1) if k == "i" else (x.numerator, x.denominator)
                for x, k in zip(args, kinds)
            ]
            integer = has_integer and set(kinds) == {"i"}
            if not integer and ratio_kind == "-":
                raise TypeError(f"{name} has no ratio form; use floats")
            return call_ratio(name, pairs, integer=integer)
        return plain(*[_as_float(x, k) for x, k in zip(args, kinds)])

    call.__dict__["__signature__"] = signature
    return call
