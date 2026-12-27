"""Write the example table of docs/excel-xll.md (between the xll-uncertain markers).

Each row gives the plain call and the `_U` call of one function that
`excel-xll/src/udf_list.h` registers with an uncertain form,
with cell references for the arguments and the standard deviations.
The argument names come from the C header. Use --check to fail when the page differs.
Standard library only.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs" / "excel-xll.md"
START = "<!-- xll-uncertain:start (tools/gen_xll_uncertain_docs.py) -->"
END = "<!-- xll-uncertain:end -->"
INTRO = (
    "\n### Examples of every function with a `_U` form\n\n"
    "Each row shows a plain call and an uncertain call. The cells `A1`, `B1` and so on hold the "
    "inputs; the cells after them hold one standard deviation for each input.\n\n"
    "| Plain call | Uncertain call |\n|---|---|\n"
)


def cell(index: int) -> str:
    """Return the cell reference of the input with this index (row 1, column A to Z)."""
    return f"{ord('A') + index:c}1"


def rows() -> list[str]:
    """Return one table row for each registered function that has a `_U` form."""
    header = (ROOT / "capi/include/ricemath_fluid_particles_uncertain.h").read_text(
        encoding="utf-8"
    )
    listing = (ROOT / "excel-xll/src/udf_list.h").read_text(encoding="utf-8")
    out = []
    for line in sorted(listing.splitlines()):
        found = re.match(r"UDF\((\w+),\s*\w+,\s*(\w+),", line)
        if not found or found.group(2).startswith("LAW"):
            continue
        name = found.group(1)
        sig = re.search(rf"rm_fluidparticles_{name}_u\(([^)]*)\)", header)
        if sig is None:
            sys.exit(f"{name}: no _u form in the C header")
        count = sum(
            1
            for p in sig.group(1).split(",")
            if p.strip().startswith("rm_measured ") and "_out" not in p
        )
        plain = ",".join(cell(i) for i in range(count))
        unc = ",".join(cell(i) for i in range(2 * count))
        upper = name.upper()
        out.append(f"| `=FLUIDPARTICLES.{upper}({plain})` | `=FLUIDPARTICLES.{upper}_U({unc})` |")
    return out


def render(text: str) -> str:
    """Return the page text with the generated block."""
    block = f"{START}\n{INTRO}" + "\n".join(rows()) + f"\n\n{END}\n"
    if START in text:
        head, rest = text.split(START, 1)
        tail = rest.split(END, 1)[1].lstrip("\n")
        return head + block + ("\n" + tail if tail else "")
    return text.rstrip("\n") + "\n\n" + block


def main() -> None:
    """Write the page, or with --check compare it."""
    old = PAGE.read_text(encoding="utf-8")
    new = render(old)
    if "--check" in sys.argv:
        if new != old:
            sys.exit("docs/excel-xll.md is not generated: run tools/gen_xll_uncertain_docs.py")
        return
    PAGE.write_text(new, encoding="utf-8")


main()
