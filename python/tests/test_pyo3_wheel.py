"""The maturin wheel: pyo3 module in use, file list, pyproject, wheels workflow and docs."""

import importlib
import os
import struct
import tomllib
import zipfile
from pathlib import Path

import pyrmathfluidparticles as fp
import pytest

ROOT = Path(__file__).resolve().parents[2]
WHEEL = os.environ.get("RICEMATH_FLUID_PARTICLES_WHEEL", "")
installed = pytest.mark.skipif(not WHEEL, reason="runs in the wheel step of tools/gate.sh")


def is_abi3_module_name(name: str) -> bool:
    """Return True for the file name of the abi3 pyo3 module, on any platform.

    Linux and macOS: _native_pyo3.abi3.so. Windows abi3 modules carry no tag: _native_pyo3.pyd.
    """
    base = name.rsplit("/", 1)[-1]
    if base == "_native_pyo3.pyd":
        return True
    return base.startswith("_native_pyo3.") and ".abi3." in base


@installed
def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when imported, then _native_pyo3 is the compiled module in use."""
    native = importlib.import_module("pyrmathfluidparticles._native_pyo3")
    package = Path(fp.__file__).resolve().parent
    assert ROOT / "python" not in package.parents, package
    assert vars(fp)["_pyo3"] is native
    native_file = native.__file__
    assert native_file is not None
    assert Path(native_file).parent == package
    assert is_abi3_module_name(Path(native_file).name)
    # A public name that looks at its types is a Python function; the compiled one does the work.
    assert native_file is not None
    assert "site-packages" in Path(native_file).resolve().parts
    assert vars(fp)["_TABLE_FUNCTIONS"]["particle_reynolds_number"] is not None
    args = (1.0, 0.001, 1000.0, 0.001)
    same = struct.pack("<d", fp.particle_reynolds_number(*args))
    assert same == struct.pack("<d", native.particle_reynolds_number(*args))
    assert fp.FluidParticlesError is native.FluidParticlesError


@installed
def test_wheel_holds_pyo3_module_and_ctypes_layer() -> None:
    """Given the built wheel, when its file list is read, then both layers are present."""
    names = set(zipfile.ZipFile(WHEEL).namelist())
    assert "-cp311-abi3-" in Path(WHEEL).name
    assert any(is_abi3_module_name(n) and n.startswith("pyrmathfluidparticles/") for n in names)
    for module in (
        "__init__",
        "_native",
        "_functions",
        "_laws",
        "_errors",
        "_forms",
        "_forms_table",
    ):
        assert f"pyrmathfluidparticles/{module}.py" in names
    assert any(n.startswith("pyrmathfluidparticles/_lib/") and "capi" in n for n in names)


def test_is_abi3_module_name_accepts_only_the_abi3_module() -> None:
    """Given module file names, when checked, then only the abi3 pyo3 module is accepted."""
    assert is_abi3_module_name("_native_pyo3.abi3.so")
    assert is_abi3_module_name("_native_pyo3.pyd")
    assert not is_abi3_module_name("_native_pyo3.cpython-312-x86_64-linux-gnu.so")
    assert not is_abi3_module_name("_native_pyo3.cp312-win_amd64.pyd")
    assert not is_abi3_module_name("_other.pyd")


def test_pyproject_builds_with_maturin() -> None:
    """Given python/pyproject.toml, when read, then maturin builds the pyo3 module."""
    data = tomllib.loads((ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8"))
    assert data["build-system"]["build-backend"] == "maturin"
    maturin = data["tool"]["maturin"]
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == "pyrmathfluidparticles._native_pyo3"


def test_wheels_workflow_publishes_only_on_py_tag() -> None:
    """Given wheels.yml, then maturin builds nine platform wheels.

    Only the publish job publishes, on a py-v tag, with no secret.
    """
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    assert "uses: ricemath/" not in text
    runners = (
        "ubuntu-24.04",
        "ubuntu-24.04-arm",
        "macos-15-intel",
        "macos-15",
        "windows-2025",
        "windows-11-arm",
    )
    for runner in runners:
        assert f"os: {runner}," in text
    assert "secrets." not in text
    assert "maturin upload" not in text
    assert 'tags: ["py-v*"]' in text
    assert 'tags: ["v*"]' not in text
    assert text.count("pypa/gh-action-pypi-publish@") == 1
    publish = text[text.index("\n  publish:") :]
    assert "pypa/gh-action-pypi-publish@" in publish
    assert "needs: wheels" in publish
    assert "if: startsWith(github.ref, 'refs/tags/py-v')" in publish
    assert "id-token: write" in publish
    assert text.count("id-token") == 1


def test_docs_describe_the_compiled_module() -> None:
    """Given docs/python.md, when read, then it names the pyo3 module and the overhead note."""
    text = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    assert "pyrmathfluidparticles._native_pyo3" in text
    assert "call overhead" in text.lower()
    assert "ctypes" in text
