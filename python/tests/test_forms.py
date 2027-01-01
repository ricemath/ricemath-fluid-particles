"""Given docs/number-forms.tsv, each form of each function is in the package or named on the page.

This project has no pytest-bdd, so each Given / When / Then criterion is a plain pytest test.
"""

import ast
import operator
import re
from fractions import Fraction
from pathlib import Path

import pyrmathfluidparticles as fp
import pytest
from pyrmathfluidparticles import _forms

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text(encoding="utf-8")
PAGE = README.split("## Number types")[1].split("## Accuracy")[0]


OPERATORS = {
    ast.Add: operator.add,
    ast.Sub: operator.sub,
    ast.Mult: operator.mul,
    ast.Div: operator.truediv,
    ast.Pow: operator.pow,
}


def _evaluate(node: ast.expr, names: dict[str, Fraction]) -> Fraction:
    """Evaluate a formula of the list with exact ratios (names, numbers, + - * /)."""
    if isinstance(node, ast.BinOp):
        return OPERATORS[type(node.op)](_evaluate(node.left, names), _evaluate(node.right, names))
    if isinstance(node, ast.Name):
        return names[node.id]
    assert isinstance(node, ast.Constant)
    return Fraction(str(node.value))


def _rows() -> list[dict[str, str]]:
    lines = (ROOT / "docs/number-forms.tsv").read_text(encoding="utf-8").splitlines()
    head = lines[0].split("\t")
    return [dict(zip(head, line.split("\t"), strict=False)) for line in lines[1:] if line]


def _number(text: str) -> Fraction:
    """Return an example number (``a`` or ``a / b``) as an exact ratio."""
    parts = [Fraction(re.sub(r"_f(32|64)$", "", x.strip())) for x in text.split("/")]
    return parts[0] / parts[1] if len(parts) == 2 else parts[0]


def _example(row: dict[str, str]) -> list[Fraction]:
    """Return the numbers of the example column of the list."""
    return [_number(x) for x in row["example"].split(",")]


ROWS = [r for r in _rows() if r["ratio"] != "-" or r["integer"] != "-"]
HAS_C_FORM = [r for r in ROWS if r["function"] in _forms.FORMS and hasattr(fp, r["function"])]


def _plain(name: str, values: list[Fraction]) -> float | Exception:
    try:
        return getattr(fp, name)(*[float(v) for v in values])
    except fp.FluidParticlesError as error:
        return error


def test_coverage_every_form_of_the_list_is_here_or_named_on_the_page() -> None:
    """Given a form in the list, when the coverage runs, then it is here or the page says why."""
    for row in ROWS:
        name = row["function"]
        if name in _forms.FORMS:
            ratio, integer, _, _ = _forms.FORMS[name]
            assert ratio == row["ratio"], name
            assert integer == (row["integer"] == "yes"), name
            if not hasattr(fp, name):  # the plain function is not in this package yet
                assert f"`{name}`" in PAGE, name
                continue
            assert callable(getattr(fp, name)), name
        else:
            assert name in _forms.NO_C_FORM, name
            assert f"`{name}`" in PAGE, name
    for row in _rows():
        if row["f32"] != "-" and hasattr(fp, row["function"]) and row["module"] != "batch":
            assert callable(getattr(fp, row["function"] + "_f32", None)), row["function"]
    for name in _forms.FORMS:
        assert name + "_ratio" not in vars(fp)["__all__"], name
        assert name + "_i64" not in vars(fp)["__all__"], name


@pytest.mark.parametrize("row", HAS_C_FORM, ids=operator.itemgetter("function"))
def test_ratio_form_matches_the_plain_function_or_the_exact_ratio(
    row: dict[str, str],
) -> None:
    """Given the example of the list, when the ratio form runs, then it equals the plain form."""
    name = row["function"]
    values = _example(row)
    expected = _plain(name, values)
    function = getattr(fp, name)
    if isinstance(expected, Exception):
        with pytest.raises(type(expected)):
            function(*values)
        return
    result = function(*values)
    if row["ratio"] == "exact":
        assert isinstance(result, Fraction), name
        assert float(result) == pytest.approx(expected, rel=1e-12), name
        formula = row["formula"].strip()
        if formula:
            names = dict(zip(_forms.FORMS[name][3], values, strict=True))
            assert result == _evaluate(ast.parse(formula, mode="eval").body, names), name
    else:
        assert isinstance(result, float), name
        assert result == expected, name


@pytest.mark.parametrize("row", HAS_C_FORM, ids=operator.itemgetter("function"))
def test_integer_form_matches_the_plain_function(row: dict[str, str]) -> None:
    """Given whole numbers near the example, the integer form equals the plain form."""
    name = row["function"]
    values = [Fraction(max(1, round(x))) for x in _example(row)]
    expected = _plain(name, values)
    function = getattr(fp, name)
    if isinstance(expected, Exception):
        with pytest.raises(type(expected)):
            function(*[int(v) for v in values])
        return
    result = function(*[int(v) for v in values])
    if row["ratio"] == "exact":
        assert isinstance(result, Fraction)
        assert float(result) == pytest.approx(expected, rel=1e-12)
    else:
        assert result == expected


@pytest.mark.parametrize("row", HAS_C_FORM, ids=operator.itemgetter("function"))
def test_f32_form_matches_the_f32_function(row: dict[str, str]) -> None:
    """Given numpy.float32 values, when the name runs, then it equals the _f32 function."""
    np = pytest.importorskip("numpy")
    name = row["function"]
    values = [float(x) for x in _example(row)]
    try:
        expected = getattr(fp, name + "_f32")(*values)
    except fp.FluidParticlesError as error:
        with pytest.raises(type(error)):
            getattr(fp, name)(*[np.float32(v) for v in values])
        return
    assert getattr(fp, name)(*[np.float32(v) for v in values]) == expected


def test_two_to_the_53_plus_one_is_an_error() -> None:
    """Given 2^53 + 1, when a rounded form gets it, then the result is an error."""
    big = 2**53 + 1
    with pytest.raises(OverflowError):
        fp.schiller_naumann_drag_coefficient(big)
    with pytest.raises(OverflowError):
        fp.schiller_naumann_drag_coefficient(Fraction(big, 2))  # type: ignore[arg-type]
    with pytest.raises(OverflowError):  # a float beside the int: the plain form checks the int
        fp.archimedes_number(1.0, 1.0, 1.0, big, 1.0)


def test_denominator_zero_is_an_error() -> None:
    """Given a denominator of 0, when the ratio form runs, then the library reports an error."""
    with pytest.raises(fp.InvalidInputError):
        _forms.call_ratio("stokes_drag_coefficient", [(1, 0)])
    with pytest.raises(fp.InvalidInputError):
        _forms.call_ratio("schiller_naumann_drag_coefficient", [(1, 0)])


def test_value_above_the_f32_range_is_an_error() -> None:
    """Given a value above the range of f32, when the f32 form runs, then there is an error."""
    np = pytest.importorskip("numpy")
    with pytest.raises(fp.FluidParticlesError):
        fp.stokes_drag_coefficient(np.float32(np.float64(1e39)))
    with pytest.raises(fp.FluidParticlesError):
        fp.stokes_drag_coefficient_f32(1e39)


def test_bool_is_refused_and_plain_floats_are_unchanged() -> None:
    """Given a bool, when a name gets it, then TypeError; given floats, the bits are the same."""
    flag: object = True
    with pytest.raises(TypeError):
        fp.stokes_drag_coefficient(flag)
    assert fp.stokes_drag_coefficient(0.5) == 48.0
    assert fp.stokes_drag_coefficient(0.5) == fp.stokes_drag_coefficient(re=0.5)
