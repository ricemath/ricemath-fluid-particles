"""Drag law selection and callbacks with per-call exception storage."""

import ctypes as ct
import math
from collections.abc import Callable
from enum import IntEnum
from inspect import Parameter, Signature

from ._errors import FluidParticlesError, check
from ._native import (
    ERROR_DETAIL,
    LIB,
    PROTOTYPES,
    rm_fluidparticles_drag_fn,
    rm_fluidparticles_drag_fn_f32,
)

# A drag callback may raise anything, including KeyboardInterrupt. The exception must not
# cross the C frame, so it is stored and raised again after the native call returns.
_ANY_RAISED = BaseException


class DragLaw(IntEnum):
    """Stable law codes of the C header."""

    STOKES = 0
    OSEEN = 1
    SCHILLER_NAUMANN = 2
    CLIFT_GAUVIN = 3
    HAIDER_LEVENSPIEL = 4
    MORRISON = 5
    CHENG = 6
    KHAN_RICHARDSON = 7
    SWAMEE_OJHA = 8
    ROUSE = 9
    HAIDER_LEVENSPIEL_SHAPE = 10
    GANSER = 11


def _make(name: str, suffix: str) -> Callable[..., float]:
    parameters = PROTOTYPES[name].split()
    annotations = {"law": DragLaw | int, "drag": Callable[[float], float]}
    signature = Signature(
        [
            Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=annotations.get(p, float))
            for p in parameters
            if p != "ctx"
        ],
        return_annotation=float,
    )
    scalar = ct.c_float if suffix else ct.c_double
    callback_type = rm_fluidparticles_drag_fn_f32 if suffix else rm_fluidparticles_drag_fn
    native = getattr(LIB, "rm_fluidparticles_" + name + suffix)

    def call(*args: object, **kwargs: object) -> float:
        bound = signature.bind(*args, **kwargs).arguments
        errors: list[BaseException] = []

        def callback(re: float, _ctx: object) -> float:
            if errors:
                return math.nan
            try:
                return float(bound["drag"](re))
            except _ANY_RAISED as error:
                errors.append(error)
                return math.nan

        if "law" in bound and bound["law"] not in (10, 11):
            bound["sphericity"] = math.nan
        values = dict(bound)
        if "drag" in bound:
            values.update(drag=callback_type(callback), ctx=None)
        output, detail = scalar(), ERROR_DETAIL()
        status = native(*(values[p] for p in parameters), ct.byref(output), ct.byref(detail))
        try:
            check(status, detail)
        except FluidParticlesError as error:
            if errors:
                raise errors[0] from error
            raise
        if errors:
            raise errors[0]
        return output.value

    call.__name__ = call.__qualname__ = name + suffix
    call.__doc__ = f"Compute {name}{' in f32' if suffix else ' in f64'}."
    call.__dict__["__signature__"] = signature
    return call


LAW_FUNCTIONS = {
    name + suffix: _make(name, suffix)
    for name in (
        "drag_coefficient",
        "settling_velocity",
        "terminal_reynolds_number",
        "terminal_velocity",
    )
    for suffix in ("", "_f32")
}


globals().update(LAW_FUNCTIONS)


def drag_law(law: DragLaw | int, sphericity: float = math.nan) -> Callable[[float], float]:
    """Return a double-precision drag callback for a built-in law."""
    return lambda re: LAW_FUNCTIONS["drag_coefficient"](law, sphericity, re)


def drag_law_f32(law: DragLaw | int, sphericity: float = math.nan) -> Callable[[float], float]:
    """Return a single-precision drag callback for a built-in law."""
    return lambda re: LAW_FUNCTIONS["drag_coefficient_f32"](law, sphericity, re)
