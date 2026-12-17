"""Shared fixtures: a development build of the pyo3 module pyrmathfluidparticles._native_pyo3."""

import importlib
import os
import shutil
import subprocess
from pathlib import Path

import pyrmathfluidparticles
import pytest

ROOT = Path(__file__).resolve().parents[2]


@pytest.fixture(scope="session")
def pyo3_library() -> Path:
    """Build python/pyo3 offline (debug) and return the shared library."""
    cargo = os.environ.get(
        "CARGO", shutil.which("cargo") or str(Path.home() / ".cargo" / "bin" / "cargo")
    )
    target = ROOT / "target" / "pyo3"
    subprocess.run(
        # argv[0] is only the program name (rustup dispatches on its basename); executable= runs it.
        ["./cargo", "build", "--offline", "--locked"],
        executable=cargo,
        cwd=ROOT / "python" / "pyo3",
        env=os.environ | {"CARGO_TARGET_DIR": str(target)},
        check=True,
        timeout=170,
    )
    return target / "debug" / "lib_native_pyo3.so"


@pytest.fixture(scope="session")
def native_pyo3(pyo3_library: Path, tmp_path_factory: pytest.TempPathFactory) -> object:
    """Install the build into a temporary package path entry and import it."""
    folder = tmp_path_factory.mktemp("pyo3")
    shutil.copyfile(pyo3_library, folder / "_native_pyo3.abi3.so")
    pyrmathfluidparticles.__path__.append(str(folder))
    return importlib.import_module("pyrmathfluidparticles._native_pyo3")
