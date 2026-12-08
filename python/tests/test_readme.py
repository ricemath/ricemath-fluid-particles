"""The PyPI page (python/README.md) is correct for Python users."""

import re
import runpy
import tomllib
from pathlib import Path

import pytest

PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text(encoding="utf-8")


def test_example_prints_the_documented_output(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    """Given the first python block, when run, then stdout equals the block after it."""
    code, expected = re.findall(r"```(?:python|text)\n(.*?)```", README, re.DOTALL)[:2]
    (tmp_path / "example.py").write_text(code, encoding="utf-8")
    runpy.run_path(str(tmp_path / "example.py"))
    assert capsys.readouterr().out == expected


def test_readme_text() -> None:
    """Given the README, when read, then it has its parts, absolute links and no work text."""
    assert README.startswith("# pyrmathfluidparticles\n")
    for part in (
        "## Install",
        "pip install pyrmathfluidparticles",
        "## Example",
        "## Rust core",
        "## Licence",
    ):
        assert part in README
    links = re.findall(r"\]\(([^)]*)\)", README)
    assert links
    assert all(link.startswith("https://") for link in links)
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in README


def test_project_metadata() -> None:
    """Given pyproject.toml, when read, then it names the README file and the URLs."""
    project = tomllib.loads((PYTHON / "pyproject.toml").read_text(encoding="utf-8"))["project"]
    assert project["readme"] == "README.md"
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(project["urls"])
