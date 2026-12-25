"""The pyo3 package python/pyo3: build, manifest, root workspace and source rules."""

import importlib
import json
import os
import shutil
import subprocess
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyo3"


def cargo() -> str:
    """Return the cargo program."""
    found = shutil.which("cargo") or str(Path.home() / ".cargo" / "bin" / "cargo")
    return os.environ.get("CARGO", found)


def test_pyo3_package_builds_outside_the_root_workspace(pyo3_library: Path) -> None:
    """The package builds, and the root workspace has no pyo3 package."""
    assert pyo3_library.is_file()
    out = subprocess.run(
        # argv[0] is only the program name (rustup dispatches on its basename); executable= runs it.
        ["./cargo", "metadata", "--offline", "--no-deps", "--format-version", "1"],
        executable=cargo(),
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        timeout=50,
    ).stdout
    names = {package["name"] for package in json.loads(out)["packages"]}
    assert "pyrmathfluidparticles-pyo3" not in names
    assert {"ricemath-fluid-particles", "ricemath-fluid-particles-capi"} <= names


def test_root_cargo_toml_changes_only_the_workspace_exclude() -> None:
    """The root workspace has its members, the pyo3 exclude and the lint tables only."""
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]
    assert workspace["exclude"] == ["python/pyo3"]
    assert set(workspace) == {"members", "exclude", "lints"}
    assert workspace["members"] == ["capi", "wasm"]


def test_pyo3_manifest_is_pinned_and_linted() -> None:
    """Pyo3 is pinned exactly; abi3-py311 is the default feature; lints equal the root."""
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    pyo3 = manifest["dependencies"]["pyo3"]
    assert pyo3["version"].startswith("=")
    assert set(pyo3["features"]) == {"extension-module"}
    assert manifest["features"] == {
        "default": ["abi3"],
        "abi3": ["pyo3/abi3-py311"],
        "free-threaded": [],
    }
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    assert manifest["dependencies"]["ricemath-fluid-particles"]["path"] == "../.."
    assert manifest["lints"] == {"workspace": True}
    assert manifest["workspace"] == {"lints": root["workspace"]["lints"]}
    assert (PACKAGE / "Cargo.lock").is_file()


def test_no_unsafe_and_no_numpy_crate() -> None:
    """The source has no unsafe, and no dependency is a numpy crate."""
    for path in (PACKAGE / "src").rglob("*.rs"):
        assert "unsafe" not in path.read_text(encoding="utf-8"), path
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    for table in ("dependencies", "dev-dependencies", "build-dependencies"):
        assert not any("numpy" in name for name in manifest.get(table, {}))
    assert "numpy" not in (PACKAGE / "Cargo.lock").read_text(encoding="utf-8")


def test_pyo3_module_imports(native_pyo3: object) -> None:
    """The development build imports as pyrmathfluidparticles._native_pyo3."""
    module = importlib.import_module("pyrmathfluidparticles._native_pyo3")
    assert module is native_pyo3
    assert module.__name__ == "pyrmathfluidparticles._native_pyo3"
