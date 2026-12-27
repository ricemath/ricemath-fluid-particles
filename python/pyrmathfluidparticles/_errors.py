"""Exceptions retain the status and details of a single native call."""

from ._native import ERROR_DETAIL, LIB


class FluidParticlesError(Exception):
    """A native error with its kind, argument position, field and reason."""

    def __init__(self, status: int, detail: ERROR_DETAIL) -> None:
        """Copy the call's error fields into an independent exception."""
        self.status = status
        self.kind: int = LIB.rm_fluidparticles_error_kind(status)
        self.status_name: str = LIB.rm_fluidparticles_error_kind_name(status).decode("utf-8")
        self.position: int = (status >> 8) - 1
        self.name: str = detail.field.decode("utf-8")
        self.reason: str = detail.reason.decode("utf-8")
        super().__init__(f"{self.status_name}: {self.name}: {self.reason}")


class InvalidInputError(FluidParticlesError, ValueError):
    """An input is outside its domain."""


class OutOfRangeError(FluidParticlesError, ValueError):
    """An input exceeds the correlation range."""


class NoValueError(FluidParticlesError, ArithmeticError):
    """No finite result exists."""


class NoConvergenceError(FluidParticlesError, ArithmeticError):
    """The solver did not converge."""


def check(code: int, detail: ERROR_DETAIL) -> None:
    """Raise the matching exception, or return for success."""
    if code:
        classes = {1: InvalidInputError, 2: OutOfRangeError, 3: NoValueError, 4: NoConvergenceError}
        raise classes.get(LIB.rm_fluidparticles_error_kind(code), FluidParticlesError)(code, detail)


class NearLimitWarning(UserWarning):
    """A valid input has a two-standard-deviation interval that reaches a limit or a corner."""


class BadStdDevError(FluidParticlesError, ValueError):
    """A standard deviation is negative, infinite or NaN; the message names ``std_dev``."""


class BadCorrelationError(FluidParticlesError, ValueError):
    """The correlation matrix handed to the native layer is invalid."""


class UnavailableError(FluidParticlesError, ArithmeticError):
    """No finite, single-valued uncertainty exists for the output."""
