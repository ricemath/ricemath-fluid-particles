"""The PyPI page (python/README.md) is correct for Python users."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text(encoding="utf-8")
PROJECT = tomllib.loads((PYTHON / "pyproject.toml").read_text(encoding="utf-8"))["project"]


def test_example_prints_the_documented_output() -> None:
    """Given the first python block, when run, then stdout equals the block after it."""
    match = re.search(r"^```python\n(.*?)^```\n.*?^```text\n(.*?)^```$", README, re.M | re.S)
    assert match, "README needs a python block and then a text block"
    code, expected = match.groups()
    completed = subprocess.run(
        [sys.executable, "-c", code], check=True, capture_output=True, text=True, timeout=30
    )
    assert completed.stdout == expected


def test_sections_are_in_order() -> None:
    """Given the README, when read, then the title and sections are in the fixed order."""
    assert README.splitlines()[0] == "# pyrmathfluidparticles"
    assert re.findall(r"^## (.+)$", README, re.M) == [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    assert "pip install pyrmathfluidparticles" in README


def test_project_metadata() -> None:
    """Given pyproject.toml, when read, then it names the README file and the URLs."""
    assert PROJECT["readme"] == "README.md"
    assert len(PROJECT["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(PROJECT["urls"])


def test_links_are_absolute() -> None:
    """Given the README, when read, then every Markdown link starts with https://."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    links += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.M)
    assert links
    assert [link for link in links if not link.startswith("https://")] == []


def test_no_repository_work_text() -> None:
    """Given the README, when read, then it holds no text about work on the repository."""
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in README.lower()
