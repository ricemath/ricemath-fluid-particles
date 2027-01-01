"""The worked examples page runs its Python blocks and prints the documented result."""

import contextlib
import io
import re
import runpy
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "docs"
PAGE = DOCS / "pages" / "examples.md"
FENCE = re.compile(r"^ *```(\w+)\n(.*?)^ *```", re.DOTALL | re.MULTILINE)


def _dedent(text: str) -> str:
    """Remove the indent of a block that sits inside a list item."""
    lines = text.splitlines()
    indent = min((len(x) - len(x.lstrip()) for x in lines if x.strip()), default=0)
    return "".join(x[indent:] + "\n" for x in lines)


def _examples(text: str) -> list[tuple[str, str]]:
    """Return (heading, section text) for each example, in page order."""
    parts = re.split(r"^## ", text, flags=re.MULTILINE)[1:]
    return [(part.splitlines()[0].strip(), part) for part in parts]


def _block(section: str, kind: str) -> str | None:
    """Return the text of the first fenced block of the given kind, or None."""
    for found, body in FENCE.findall(section):
        if found == kind:
            return body
    return None


def _result(section: str) -> str | None:
    """Return the text block that follows the words 'Printed result:'."""
    after = section.split("Printed result:", 1)
    if len(after) < 2:
        return None
    return _block(after[1], "text")


def test_examples_python_blocks_print_the_documented_result(tmp_path: Path) -> None:
    """Given the examples page, when run, then each Python block prints its documented result."""
    if not DOCS.is_dir():
        print("docs/ is not in this copy of the repository; the examples page is not checked")
        return
    assert PAGE.is_file(), f"{PAGE} is missing"
    examples = _examples(PAGE.read_text(encoding="utf-8"))
    assert examples, "the examples page has no example (no '## ' heading)"
    for number, (heading, section) in enumerate(examples):
        code = _block(section, "python")
        if code is None:
            if _block(section, "rust") is not None:
                msg = f"example '{heading}' has a Rust block and no Python block"
            else:
                msg = f"example '{heading}' has no Python block"
            raise AssertionError(msg)
        expected = _result(section)
        if expected is None:
            msg = f"example '{heading}' has no printed result block"
            raise AssertionError(msg)
        script = tmp_path / f"example_{number}.py"
        script.write_text(_dedent(code), encoding="utf-8")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            runpy.run_path(str(script))
        if out.getvalue() != _dedent(expected):
            msg = f"example '{heading}': printed text differs from the page result"
            raise AssertionError(msg)
