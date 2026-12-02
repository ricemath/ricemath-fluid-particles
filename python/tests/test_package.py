"""Given the package, verify its ABI, typing surface, version and missing-library error."""

import ast
import ctypes as ct
import inspect
import os
import subprocess
import sys
from pathlib import Path

import ricemath_fluid_particles as fp
from ricemath_fluid_particles._native import ERROR_DETAIL

ROOT = Path(__file__).resolve().parents[2]


def test_surface() -> None:
    """Given the stub, when parsed, then all public signatures and names agree."""
    tree = ast.parse((ROOT / "python/ricemath_fluid_particles/__init__.pyi").read_text())
    names = set()
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            names.add(node.name)
            assert list(inspect.signature(getattr(fp, node.name)).parameters) == [
                arg.arg for arg in node.args.args
            ]
        elif isinstance(node, ast.ImportFrom):
            names.update(alias.asname or alias.name for alias in node.names)
        elif isinstance(node, ast.AnnAssign):
            names.add(node.target.id)
    assert set(fp.__all__) == names
    assert f'version = "{fp.__version__}"' in (ROOT / "Cargo.toml").read_text()


def test_layout() -> None:
    """Given the C ABI, when ctypes lays out details, then size and offsets agree."""
    assert ct.sizeof(ERROR_DETAIL) == 208
    assert [getattr(ERROR_DETAIL, name).offset for name, _ in ERROR_DETAIL._fields_] == [
        0,
        4,
        8,
        16,
        24,
        32,
        40,
        48,
        80,
    ]


def test_missing_library() -> None:
    """Given a missing override, when imported, then the diagnostic names both places."""
    missing = str(ROOT / "target/nonexistent-library")
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_fluid_particles"],
        env={**os.environ, "RICEMATH_FLUID_PARTICLES_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert missing in result.stderr
    assert str(ROOT / "target/release") in result.stderr
