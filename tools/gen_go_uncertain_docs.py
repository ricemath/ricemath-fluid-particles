"""Write the function table of docs/go.md (between the go-uncertain markers) from go/*.go.

Each row gives the plain call, the U call and the Propagate call of one function. Use --check to
fail when docs/go.md differs from the generated text. Standard library only.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
START = "<!-- go-uncertain:start (tools/gen_go_uncertain_docs.py) -->"
END = "<!-- go-uncertain:end -->"
SIGNATURE = re.compile(
    r"^func (\w+)U\[T Float\]\(([^)]*)\) \(Uncertain\[T\], error\)", re.MULTILINE
)
INTRO = (
    "\n### Functions with an uncertainty form\n\n"
    "Plain call and uncertainty call for each function; `Propagate` takes `[]T` values, "
    "standard deviations and a correlation matrix (`nil` means identity).\n\n"
)


def functions() -> list[tuple[str, list[str]]]:
    """Return the sorted names and plain argument names of the functions with a U form."""
    files = sorted((ROOT / "go").glob("*.go"))
    sources = [p for p in files if not p.name.endswith("_test.go")]
    text = "\n".join(p.read_text(encoding="utf-8") for p in sources)
    rows = []
    for found in SIGNATURE.finditer(text):
        params = re.sub(r"\s+Measured\[T\]\s*$", "", found.group(2).strip())
        rows.append((found.group(1), [a.strip() for a in params.split(",")]))
    return sorted(rows)


def table() -> str:
    """Return the Markdown table."""
    out = [
        "| Function | Plain call | Call with an uncertainty | Call with a gradient |",
        "|---|---|---|---|",
    ]
    for name, args in functions():
        plain = f"`{name}[float64]({', '.join(args)})`"
        meas = ", ".join(f"m{i + 1}" for i in range(len(args)))
        unc = f"`{name}U({meas})`, each `mN` from `NewMeasured(value, stdDev)`"
        grad = f"`{name}Propagate(values, stdDevs, nil)`"
        out.append(f"| `{name}` | {plain} | {unc} | {grad} |")
    return "\n".join(out)


def main() -> None:
    """Write docs/go.md, or compare with it when --check is given."""
    path = ROOT / "docs" / "go.md"
    doc = path.read_text(encoding="utf-8")
    block = f"{START}\n\n{table()}\n\n{END}"
    if START in doc:
        pattern = re.escape(START) + r".*?" + re.escape(END)
        new = re.sub(pattern, lambda _m: block, doc, flags=re.DOTALL)
    else:
        new = doc.replace("\n## cgo package", f"{INTRO}{block}\n\n## cgo package", 1)
    if "--check" in sys.argv:
        if new != doc:
            sys.exit("docs/go.md differs from tools/gen_go_uncertain_docs.py output")
        return
    path.write_text(new, encoding="utf-8")


main()
