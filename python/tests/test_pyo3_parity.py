"""The pyo3 module has the names, signatures, results and errors of the ctypes layer.

This project has no pytest-bdd, so each Given / When / Then criterion is a plain pytest test.
"""

import ast
import inspect
import math
import os
import shutil
import subprocess
import sys
import threading
import time
from collections.abc import Callable
from pathlib import Path

import pyrmathfluidparticles
import pytest

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyrmathfluidparticles"
FIELDS = ("status", "kind", "status_name", "position", "name", "reason")
CALLABLES = (*vars(pyrmathfluidparticles)["_TABLE_FUNCTIONS"], "drag_law", "drag_law_f32")
# The error classes that a call can raise; the class is the compared outcome.
OUTCOME_ERRORS = (
    pyrmathfluidparticles.FluidParticlesError,
    ArithmeticError,
    LookupError,
    RuntimeError,
    TypeError,
    ValueError,
)


def shape(function: Callable[..., object]) -> list[tuple[str, object, str]]:
    """Return the name, kind and default text of each parameter."""
    return [
        (p.name, p.kind, repr(p.default)) for p in inspect.signature(function).parameters.values()
    ]


def outcome(function: Callable[..., float], *args: object) -> tuple[str, object]:
    """Return the result, or the error class name with its fields and cause."""
    try:
        return ("value", function(*args))
    except OUTCOME_ERRORS as error:
        fields = tuple(getattr(error, field, None) for field in FIELDS)
        cause = error.__cause__
        cause_fields = tuple(getattr(cause, field, None) for field in FIELDS)
        return (type(error).__name__, (fields, type(cause).__name__, cause_fields))


def arguments(name: str, value: float, drag: Callable[[float], float] | None) -> list[object]:
    """Return one argument list: law codes get `law`, callbacks get `drag`, floats `value`."""
    parameters = inspect.signature(getattr(pyrmathfluidparticles, name)).parameters
    special: dict[str, object] = {"law": 2, "drag": drag}
    return [special.get(p, value) for p in parameters]


def stokes(re: float) -> float:
    """Return the Stokes drag coefficient, as a Python callback."""
    return 24.0 / re


def test_every_ctypes_name_exists_in_pyo3(native_pyo3: object) -> None:
    """Given both layers, when the public names are compared, then pyo3 has each ctypes name."""
    missing = [name for name in pyrmathfluidparticles.__all__ if not hasattr(native_pyo3, name)]
    assert missing == []
    assert list(vars(native_pyo3)["_FUNCTION_NAMES"]) == list(
        vars(pyrmathfluidparticles)["_TABLE_FUNCTIONS"]
    )


def test_signatures_are_equal(native_pyo3: object) -> None:
    """Given each function, f64 and f32, then parameter names, order and defaults are equal."""
    assert len(CALLABLES) == 132
    for name in CALLABLES:
        native = shape(getattr(native_pyo3, name))
        assert native == shape(getattr(pyrmathfluidparticles, name)), name


@pytest.mark.parametrize("value", [math.nan, -1.0, 0.0, 0.5, 2.0, 1e9])
def test_same_results_and_error_classes(native_pyo3: object, value: float) -> None:
    """Given inputs that pass or make a C error status, then both layers give the same outcome."""
    errors = 0
    for name in vars(pyrmathfluidparticles)["_TABLE_FUNCTIONS"]:
        args = arguments(name, value, stokes)
        expected = outcome(getattr(pyrmathfluidparticles, name), *args)
        found = outcome(getattr(native_pyo3, name), *args)
        if expected[0] == "value" and math.isnan(expected[1]):
            assert found[0] == "value", name
            assert math.isnan(found[1]), name
        else:
            assert found == expected, name
        errors += expected[0] != "value"
    if math.isnan(value):
        # NaN is outside the domain of every function, so each one raises.
        assert errors == len(vars(pyrmathfluidparticles)["_TABLE_FUNCTIONS"])


def test_same_error_classes_for_bad_law_and_failing_callback(native_pyo3: object) -> None:
    """Given a bad law code or a raising callback, then both raise the same class and cause."""
    for suffix in ("", "_f32"):
        for law in (-1, 12, pyrmathfluidparticles.DragLaw.GANSER):
            name = "drag_coefficient" + suffix
            expected = outcome(getattr(pyrmathfluidparticles, name), law, -2.0, 10.0)
            assert outcome(getattr(native_pyo3, name), law, -2.0, 10.0) == expected
        for drag in (lambda _re: 1 / 0, lambda _re: math.inf, None):
            for name in ("terminal_reynolds_number", "terminal_velocity"):
                args = arguments(name + suffix, 1.0, drag)
                expected = outcome(getattr(pyrmathfluidparticles, name + suffix), *args)
                assert outcome(getattr(native_pyo3, name + suffix), *args) == expected
    error = outcome(native_pyo3.drag_coefficient, 99, 0.0, 1.0)
    assert error[0] == "InvalidInputError"


def test_drag_law_factories_match(native_pyo3: object) -> None:
    """Given the drag law factories, then their callbacks give the ctypes values."""
    for law in pyrmathfluidparticles.DragLaw:
        for factory in ("drag_law", "drag_law_f32"):
            ctypes_drag = getattr(pyrmathfluidparticles, factory)(int(law), 0.8)
            pyo3_drag = getattr(native_pyo3, factory)(native_pyo3.DragLaw(int(law)), 0.8)
            assert outcome(pyo3_drag, 3.0) == outcome(ctypes_drag, 3.0)
    assert [m.name for m in native_pyo3.DragLaw] == [m.name for m in pyrmathfluidparticles.DragLaw]


def test_slice_inputs_use_the_buffer_protocol() -> None:
    """Given the ctypes layer, then no function takes a slice, so no buffer form is needed.

    Each parameter is a float, a drag law code or a drag callback. When the ctypes layer gets a
    slice function, this test fails and the pyo3 form must take the buffer protocol.
    """
    allowed = {"float", "pyrmathfluidparticles._laws.DragLaw | int", "collections.abc.Callable"}
    for name in vars(pyrmathfluidparticles)["_TABLE_FUNCTIONS"]:
        for p in inspect.signature(getattr(pyrmathfluidparticles, name)).parameters.values():
            text = inspect.formatannotation(p.annotation)
            assert text in allowed or text.startswith("collections.abc.Callable"), (name, text)


def test_stubs_match_the_module(native_pyo3: object) -> None:
    """Given __init__.pyi, then each public function has a stub with the same parameters."""
    tree = ast.parse((PACKAGE / "__init__.pyi").read_text(encoding="utf-8"))
    stubs = {node.name: node.args for node in tree.body if isinstance(node, ast.FunctionDef)}
    assert set(stubs) == set(CALLABLES)
    for name, args in stubs.items():
        parameters = inspect.signature(getattr(native_pyo3, name)).parameters.values()
        assert [a.arg for a in args.args] == [p.name for p in parameters], name
        defaults = [p.name for p in parameters if p.default is not inspect.Parameter.empty]
        assert [a.arg for a in args.args[len(args.args) - len(args.defaults) :]] == defaults


def test_gil_is_released_around_pure_math(native_pyo3: object) -> None:
    """Given a long GIL-free call, then a second thread runs Python code before it returns."""
    progress = []
    worker = threading.Thread(target=vars(native_pyo3)["_detached_sleep"], args=(0.3,))
    started = time.monotonic()
    worker.start()
    while worker.is_alive():
        progress.append(native_pyo3.stokes_drag_coefficient(0.5))
    worker.join()
    assert time.monotonic() - started >= 0.3
    assert len(progress) > 100
    with pytest.raises(native_pyo3.InvalidInputError, match="seconds"):
        vars(native_pyo3)["_detached_sleep"](-1.0)


def run_import(folder: Path, *, hide: bool) -> list[str]:
    """Import the package copy in `folder` in a new interpreter and name the layer used."""
    code = (
        "import sys\n"
        f"sys.path.insert(0, {str(folder)!r})\n"
        f"if {hide}: sys.modules['pyrmathfluidparticles._native_pyo3'] = None\n"
        "import pyrmathfluidparticles as p\n"
        "pyo3 = p._pyo3 is not None and p.drag_coefficient is p._pyo3.drag_coefficient\n"
        "print(pyo3, p.FluidParticlesError.__module__, p.stokes_drag_coefficient(0.5))\n"
    )
    env = dict(os.environ)
    default = ROOT / "target" / "release" / "libricemath_fluid_particles_capi.so"
    env.setdefault("RICEMATH_FLUID_PARTICLES_LIB", str(default))
    done = subprocess.run(
        [sys.executable, "-I", "-"],
        input=code,
        cwd=folder,
        env=env,
        check=False,
        capture_output=True,
        text=True,
        timeout=50,
    )
    assert done.returncode == 0, done.stderr
    return done.stdout.split()


def test_import_falls_back_to_ctypes(pyo3_library: Path, tmp_path: Path) -> None:
    """Given the pyo3 module, then import uses it; given it is hidden, then ctypes is used."""
    copy = tmp_path / "pyrmathfluidparticles"
    shutil.copytree(PACKAGE, copy, ignore=shutil.ignore_patterns("__pycache__", "_lib"))
    shutil.copyfile(pyo3_library, copy / "_native_pyo3.abi3.so")
    present = run_import(tmp_path, hide=False)
    hidden = run_import(tmp_path, hide=True)
    assert present[:2] == ["True", "pyrmathfluidparticles._native_pyo3"]
    assert hidden[:2] == ["False", "pyrmathfluidparticles._errors"]
    assert present[2] == hidden[2] == "48.0"
