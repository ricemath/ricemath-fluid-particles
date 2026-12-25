"""tools/gen_keep.py --check fails when keep.rs misses an exported C function."""

import importlib.util
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]


def load_tool() -> object:
    """Load tools/gen_keep.py as a module."""
    spec = importlib.util.spec_from_file_location("gen_keep", ROOT / "tools" / "gen_keep.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def run_check(tool: object, keep: Path, monkeypatch: pytest.MonkeyPatch) -> int:
    """Run the check against the file keep."""
    monkeypatch.setattr(tool, "OUT", keep)
    monkeypatch.setattr(sys, "argv", ["gen_keep.py", "--check"])
    return tool.main()  # type: ignore[attr-defined, no-any-return]


def test_check_passes_on_the_committed_file(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given the committed keep.rs, when --check runs, then it returns 0."""
    keep = ROOT / "python" / "pyo3" / "src" / "keep.rs"
    assert run_check(load_tool(), keep, monkeypatch) == 0


def test_check_fails_when_a_function_is_missing(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Given keep.rs without one function, when --check runs, then it returns 1."""
    lines = (ROOT / "python" / "pyo3" / "src" / "keep.rs").read_text(encoding="utf-8").splitlines()
    index = next(i for i, line in enumerate(lines) if "rm_fluidparticles_version" in line)
    del lines[index]
    keep = tmp_path / "keep.rs"
    keep.write_text("\n".join(lines) + "\n", encoding="utf-8")
    assert run_check(load_tool(), keep, monkeypatch) == 1
