#!/usr/bin/env python3
"""Writes the function table of docs/go.md (between the go-uncertain markers) from go/*.go.

Each row gives the plain call, the U call and the Propagate call of one function. Use --check to
fail when docs/go.md differs from the generated text. Standard library only.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
START = "<!-- go-uncertain:start (tools/gen_go_uncertain_docs.py) -->"
END = "<!-- go-uncertain:end -->"


def functions():
    text = "\n".join(p.read_text(encoding="utf-8") for p in sorted((ROOT / "go").glob("*.go"))
                     if not p.name.endswith("_test.go"))
    rows = []
    for m in re.finditer(r"^func (\w+)U\[T Float\]\(([^)]*)\) \(Uncertain\[T\], error\)", text, re.M):
        name, params = m.group(1), m.group(2)
        args = [a.strip() for a in re.sub(r"\s+Measured\[T\]\s*$", "", params.strip()).split(",")]
        rows.append((name, args))
    return sorted(rows)


def table():
    out = ["| Function | Plain call | Call with an uncertainty | Call with a gradient |", "|---|---|---|---|"]
    for name, args in functions():
        plain = f"`{name}[float64]({', '.join(args)})`"
        meas = ", ".join(f"m{i + 1}" for i in range(len(args)))
        unc = f"`{name}U({meas})`, each `mN` from `NewMeasured(value, stdDev)`"
        grad = f"`{name}Propagate(values, stdDevs, nil)`"
        out.append(f"| `{name}` | {plain} | {unc} | {grad} |")
    return "\n".join(out)


def main():
    path = ROOT / "docs" / "go.md"
    doc = path.read_text(encoding="utf-8")
    block = f"{START}\n\n{table()}\n\n{END}"
    if START in doc:
        new = re.sub(re.escape(START) + r".*?" + re.escape(END), lambda _m: block, doc, flags=re.S)
    else:
        new = doc.replace("\n## cgo package", f"\n### Functions with an uncertainty form\n\n"
                          f"Plain call and uncertainty call for each function; `Propagate` takes `[]T` values, "
                          f"standard deviations and a correlation matrix (`nil` means identity).\n\n{block}\n\n## cgo package", 1)
    if "--check" in sys.argv:
        if new != doc:
            sys.exit("docs/go.md differs from tools/gen_go_uncertain_docs.py output")
        return
    path.write_text(new, encoding="utf-8")


main()
