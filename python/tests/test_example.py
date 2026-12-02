"""The documented Python example matches its execution and the C example."""

import subprocess
import sys
from pathlib import Path

import ricemath_fluid_particles as fp

ROOT = Path(__file__).resolve().parents[2]


def expected_output(document: str, example: str) -> str:
    """Extract the marked text block with the C gate's line-based awk rule."""
    marker = False
    block = False
    lines = []
    for line in document.splitlines():
        if line == f"<!-- expected output of {example} -->":
            marker = True
            continue
        if marker and line == "```text":
            block, marker = True, False
            continue
        if block and line == "```":
            break
        if block:
            lines.append(line)
    assert lines, f"missing or empty expected output for {example}"
    return "\n".join(lines) + "\n"


def test_example_matches_python_and_c_documents() -> None:
    """Given the example, when run, then stdout equals both documented output blocks."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = expected_output(document, "python/examples/example.py")
    completed = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert completed.stdout == expected
    assert not completed.stderr
    c_document = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    assert expected == expected_output(c_document, "capi/examples/example.c")


def test_document_sections_and_public_api() -> None:
    """Given the user document, when checked, then sections and every export are present."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"## {section}" in document.splitlines()
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    table = "\n".join(line for line in api.splitlines() if line.startswith("|"))
    for name in vars(fp)["__all__"]:
        assert f"`{name}`" in table, f"API table omits {name}"
