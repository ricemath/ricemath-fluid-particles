"""The PyPI page (python/README.md) is correct for Python users."""

import ast
import re
import runpy
import tomllib
from pathlib import Path

import pytest

PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text(encoding="utf-8")
BLOCKS = re.findall(
    r"^ *```(python|text|sh)\n(.*?)^ *```", README, re.DOTALL | re.MULTILINE
)
PAIRS = [
    (code, BLOCKS[i + 1][1])
    for i, (kind, code) in enumerate(BLOCKS)
    if kind == "python" and i + 1 < len(BLOCKS) and BLOCKS[i + 1][0] == "text"
]
SECTIONS = (
    "## Install",
    "## Quick start",
    "## Functions",
    "## Errors",
    "## Number types",
    "## Accuracy",
    "## Release notes",
    "## Help",
)


def _dedent(text: str) -> str:
    """Remove the indent of a block that sits inside a list item."""
    lines = text.splitlines()
    indent = min((len(x) - len(x.lstrip()) for x in lines if x.strip()), default=0)
    return "".join(x[indent:] + "\n" for x in lines)


def _public_functions() -> list[str]:
    """Return the names of the public functions in the type stubs, without the f32 forms."""
    tree = ast.parse(
        (PYTHON / "pyrmathfluidparticles" / "__init__.pyi").read_text(encoding="utf-8")
    )
    names = [n.name for n in tree.body if isinstance(n, ast.FunctionDef)]
    return [n for n in names if not n.endswith("_f32")]


def test_examples_print_the_documented_output(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    """Given each python block with a text block after it, when run, then stdout equals it."""
    assert len(PAIRS) >= len(_public_functions())
    for number, (code, expected) in enumerate(PAIRS):
        script = tmp_path / f"example_{number}.py"
        script.write_text(_dedent(code), encoding="utf-8")
        runpy.run_path(str(script))
        assert capsys.readouterr().out == _dedent(expected), code


def test_sections_are_in_order() -> None:
    """Given the README, when read, then the title, the sections and their order are right."""
    assert README.startswith("# pyrmathfluidparticles\n")
    positions = [README.index(f"\n{part}\n") for part in SECTIONS]
    assert positions == sorted(positions)
    assert "pip install pyrmathfluidparticles" in README
    assert "import pyrmathfluidparticles as fp" in README
    assert "## Technical notes" not in README
    assert README.rstrip().endswith("<!-- user-page -->")


def test_each_function_has_its_section() -> None:
    """Given the type stubs, when compared, then each function has all its parts."""
    for name in _public_functions():
        body = (
            README.split(f"\n### `{name}`\n", 1)[1]
            .split("\n### ", 1)[0]
            .split("\n## ", 1)[0]
        )
        for part in (
            "**In plain words:**",
            "- **Call:**",
            "- **Inputs:**",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
            f"`{name}_f32`" if name != "drag_law" else "`drag_law_f32`",
        ):
            assert part in body, (name, part)
        assert f"](#{name})" in README


def test_links_are_absolute() -> None:
    """Given the README, when read, then each link is absolute or inside the page, no work text."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    assert links
    assert all(link.startswith(("https://", "#")) for link in links)
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in README


def test_project_metadata() -> None:
    """Given pyproject.toml, when read, then it names the README file, the URLs and the text."""
    project = tomllib.loads((PYTHON / "pyproject.toml").read_text(encoding="utf-8"))[
        "project"
    ]
    assert project["readme"] == "README.md"
    assert {"Homepage", "Documentation", "Repository", "Issues", "Changelog"} <= set(
        project["urls"]
    )
    assert len(project["description"]) <= 120
    assert project["keywords"]
    assert (
        project["urls"]["Repository"]
        == "https://github.com/ricemath/ricemath-fluid-particles"
    )
