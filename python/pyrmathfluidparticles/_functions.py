"""Scalar wrappers generated from the native parameter table."""

import ctypes as ct
from collections.abc import Callable
from inspect import Parameter, Signature

from ._errors import check
from ._native import ERROR_DETAIL, LIB, MISSING_PROTOTYPES, PROTOTYPES, X34_PROTOTYPES
from ._uncertain import dispatch


def _make(name: str, parameters: str, suffix: str) -> Callable[..., float]:
    signature = Signature(
        [
            Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=float)
            for p in parameters.split()
        ],
        return_annotation=float,
    )
    native = getattr(LIB, "rm_fluidparticles_" + name + suffix)
    scalar = ct.c_float if suffix else ct.c_double

    def call(*args: float, **kwargs: float) -> float:
        bound = signature.bind(*args, **kwargs)
        output, detail = scalar(), ERROR_DETAIL()
        try:
            check(native(*bound.arguments.values(), ct.byref(output), ct.byref(detail)), detail)
        except ct.ArgumentError as error:
            return dispatch(
                name, call, f32=bool(suffix), bound=dict(bound.arguments), rejected=error
            )
        return output.value

    call.__name__ = call.__qualname__ = name + suffix
    call.__doc__ = f"Compute {name}{' in f32' if suffix else ' in f64'}."
    call.__dict__["__signature__"] = signature
    return call


FUNCTIONS = {
    name + suffix: _make(name, parameters, suffix)
    for name, parameters in list(PROTOTYPES.items())[:15]
    for suffix in ("", "_f32")
}


SETTLING_FUNCTIONS = {
    name + suffix: _make(name, parameters, suffix)
    for name, parameters in list(PROTOTYPES.items())[15:32]
    for suffix in ("", "_f32")
}


X34_FUNCTIONS = {
    name + suffix: _make(name, parameters, suffix)
    for name, parameters in X34_PROTOTYPES.items()
    for suffix in ("", "_f32")
}


MISSING_FUNCTIONS = {
    name + suffix: _make(name, parameters, suffix)
    for name, parameters in MISSING_PROTOTYPES.items()
    for suffix in ("", "_f32")
}
