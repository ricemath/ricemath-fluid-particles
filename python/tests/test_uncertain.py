"""Given offline measured doubles, verify uncertain inputs of the Python functions."""

import inspect
import math
import sys
import warnings
from collections.abc import Callable, Iterator
from pathlib import Path
from typing import Any, TypeAlias

import pytest

import pyrmathfluidparticles as fp

Value: TypeAlias = Any  # a measured test double or number
REFERENCE = Path(__file__).resolve().parents[2] / "tests" / "data" / "uncertain_reference.tsv"


def _u(func: Callable[..., Value], *args: Value) -> Value:
    """Call a function with measured arguments; the result is a measured object."""
    return func(*args)


class Lin:
    """A linear measured double: nominal plus coefficients over independent base variables."""

    def __init__(self, nominal: float, terms: dict[object, tuple[float, float]]) -> None:
        """Store the nominal value and the coefficient and deviation of each base variable."""
        self.nominal, self.terms = nominal, terms.copy()

    @classmethod
    def base(cls, nominal: float, std_dev: float, key: object) -> "Lin":
        """Return an independent base variable."""
        return cls(nominal, {key: (1.0, std_dev)})

    @property
    def std_dev(self) -> float:
        """Return the standard deviation from the base-variable terms."""
        return math.sqrt(sum((c * s) ** 2 for c, s in self.terms.values()))

    def covariance(self, other: "Lin") -> float:
        """Return the covariance with another linear double."""
        return sum(
            c * other.terms[k][0] * s * s for k, (c, s) in self.terms.items() if k in other.terms
        )

    def _combine(self, other: "Lin | float", sign: float) -> "Lin":
        terms = self.terms.copy()
        if isinstance(other, Lin):
            for k, (c, s) in other.terms.items():
                terms[k] = (terms.get(k, (0.0, s))[0] + sign * c, s)
            return Lin(self.nominal + sign * other.nominal, terms)
        return Lin(self.nominal + sign * other, terms)

    def __add__(self, other: "Lin | float") -> "Lin":
        """Return the sum."""
        return self._combine(other, 1.0)

    __radd__ = __add__

    def __sub__(self, other: "Lin | float") -> "Lin":
        """Return the difference."""
        return self._combine(other, -1.0)

    def __mul__(self, k: float) -> "Lin":
        """Return the product with a plain number."""
        return Lin(self.nominal * k, {key: (c * k, s) for key, (c, s) in self.terms.items()})

    __rmul__ = __mul__


class Raw:
    """A measured double with an arbitrary, possibly invalid, deviation."""

    def __init__(self, nominal: float, std_dev: float) -> None:
        """Store the nominal value and the deviation unchecked."""
        self.nominal, self.std_dev = nominal, std_dev


def rows() -> Iterator[tuple[str, list[str], list[str], float]]:
    """Yield the reference rows of the functions that exist in the package."""
    for line in REFERENCE.read_text().splitlines():
        if line.startswith("#") or not line.strip():
            continue
        name, values, sds, _, _, out_sd = line.split("\t")
        if name.endswith("_propagate") and hasattr(fp, name.removesuffix("_propagate")):
            yield name.removesuffix("_propagate"), values.split(","), sds.split(","), float(out_sd)


def test_reference_rows() -> None:
    """Given reference rows, when called with doubles, then nominal bits and std_dev agree."""
    count = 0
    for name, values, sds, out_sd in rows():
        args = [
            Lin.base(float(v), float(s), i)
            for i, (v, s) in enumerate(zip(values, sds, strict=True))
        ]
        result = getattr(fp, name)(*args)
        plain = getattr(fp, name)(*[a.nominal for a in args])
        assert result.nominal == plain
        assert result.std_dev == pytest.approx(out_sd, rel=1e-9)
        count += 1
    assert count > 40


def test_mixed_exact_and_plain() -> None:
    """Given a plain number mixed with a double, then exact inputs add no variance."""
    x = Lin.base(0.1, 0.0, "x")
    assert _u(fp.particle_reynolds_number, x, 0.001, 1000.0, 0.001).std_dev == 0.0
    assert _u(fp.stokes_drag_coefficient, Lin.base(0.5, 0.0005, "x")).nominal == 48.0


def test_shared_input_cancels() -> None:
    """Given one input used in two calls, when subtracted, then the deviation is zero."""
    x = Lin.base(0.5, 0.01, "x")
    a, b = _u(fp.stokes_drag_coefficient, x), _u(fp.stokes_drag_coefficient, x)
    assert (a - b).std_dev == 0.0
    assert (a - _u(fp.schiller_naumann_drag_coefficient, x)).std_dev > 0.0


def test_correlated_inputs_use_covariance() -> None:
    """Given the same variable in two positions, then the nominal is the plain result."""
    v = Lin.base(0.1, 0.0001, "v")
    d = v * 0.01
    plain = fp.particle_reynolds_number(0.1, 0.001, 1000.0, 0.001)
    result = _u(fp.particle_reynolds_number, v, d, 1000.0, 0.001)
    assert result.nominal == plain
    independent = _u(
        fp.particle_reynolds_number, v, Lin.base(0.001, 0.000001, "d"), 1000.0, 0.001
    )
    assert result.std_dev != independent.std_dev


@pytest.mark.parametrize("bad", [-1.0, math.inf, math.nan])
def test_bad_std_dev(bad: float) -> None:
    """Given an invalid deviation, then the error names std_dev."""
    with pytest.raises(fp.BadStdDevError, match="std_dev"):
        _u(fp.stokes_drag_coefficient, Raw(0.5, bad))


def test_out_of_range_and_nonnumber() -> None:
    """Given a bad nominal or a non-number, then the plain errors are kept."""
    with pytest.raises(fp.OutOfRangeError):
        _u(fp.stokes_drag_coefficient, Lin.base(5.0, 0.1, "x"))
    nonnumbers: list[Value] = [[0.5], "a"]
    for bad in nonnumbers:
        with pytest.raises(Exception, match=r"."):
            _u(fp.stokes_drag_coefficient, bad)


def test_near_limit_warning() -> None:
    """Given an interval leaving the range, then NearLimitWarning names the input."""
    assert issubclass(fp.NearLimitWarning, UserWarning)
    with pytest.warns(fp.NearLimitWarning, match="re"):
        result = _u(fp.stokes_drag_coefficient, Lin.base(0.99, 0.01, "x"))
    assert math.isfinite(result.std_dev)
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        _u(fp.stokes_drag_coefficient, Lin.base(0.5, 0.001, "x"))


def test_plain_path_unchanged() -> None:
    """Given plain inputs, then signature, result and imports are unchanged."""
    assert str(inspect.signature(fp.stokes_drag_coefficient)) == "(re: float) -> float"
    assert fp.stokes_drag_coefficient(0.5) == 48
    assert "pyrmathuncertain" not in sys.modules


def test_stub_overload_order() -> None:
    """Given the stub, then the plain signature comes first and the overload follows."""
    text = (Path(fp.__file__).parent / "__init__.pyi").read_text()
    plain = (
        "@typing.overload\ndef stokes_drag_coefficient(re: float) -> float: ...\n"
        "@typing.overload\n"
    )
    assert plain + "def stokes_drag_coefficient(re: float | Measured) -> typing.Any: ...\n" in text
