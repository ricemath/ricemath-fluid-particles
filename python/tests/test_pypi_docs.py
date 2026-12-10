"""The documents that the PyPI sidebar links to are present, linked and runnable."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
NAMES = ("python-install.md", "python-wheels.md", "python-notes.md")
RUN = ("python-install.md", "python-notes.md")
DOCS = {name: (ROOT / "docs" / name).read_text(encoding="utf-8") for name in NAMES}
BASE = "https://github.com/ricemath/ricemath-fluid-particles/blob/main/"
BLOCKS = {
    f"{name}-{number}": code
    for name in RUN
    for number, code in enumerate(re.findall(r"```python\n(.*?)```", DOCS[name], re.DOTALL))
    if code.split("\n", 1)[0] != "# not run"
}


@pytest.mark.parametrize("name", NAMES)
def test_document(name: str) -> None:
    """Given a document, when read, then it has a title, good links and no work text."""
    text = DOCS[name]
    assert text.startswith("# ")
    for link in re.findall(r"\]\(([^)]*)\)", text):
        target = link.split("#", 1)[0]
        if target and not target.startswith("https://"):
            assert (ROOT / "docs" / target).is_file(), link
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in text


def test_links_to_the_documents() -> None:
    """Given pyproject.toml and the README, when read, then both link the documents."""
    text = (ROOT / "python/pyproject.toml").read_text(encoding="utf-8")
    urls = tomllib.loads(text)["project"]["urls"]
    assert urls["Install"] == BASE + "docs/python-install.md"
    assert urls["Wheels"] == BASE + "docs/python-wheels.md"
    assert urls["Python notes"] == BASE + "docs/python-notes.md"
    assert urls["Changelog"] == BASE + "CHANGELOG.md"
    readme = (ROOT / "python/README.md").read_text(encoding="utf-8")
    for name in NAMES:
        assert f"({BASE}docs/{name})" in readme


def test_both_documents_have_python_blocks() -> None:
    """Given the two documents, when searched, then both have blocks to run."""
    for name in RUN:
        assert any(key.startswith(name) for key in BLOCKS)


@pytest.mark.parametrize("code", BLOCKS.values(), ids=BLOCKS.keys())
def test_python_block_runs(code: str) -> None:
    """Given a python block, when run in the gate environment, then it has no error."""
    result = subprocess.run(
        [sys.executable, "-"],
        input=code,
        capture_output=True,
        text=True,
        check=False,
        timeout=20,
    )
    assert result.returncode == 0, result.stderr
