"""Write the Ada uncertainty function table of docs/ada.md from ada/src/*.ads.

Each row gives the plain call and the measured call of one function. Use --check to fail when
docs/ada.md differs from the generated text. Standard library only.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
START = "<!-- ada-uncertain:start (tools/gen_ada_uncertain_docs.py) -->"
END = "<!-- ada-uncertain:end -->"
DECL = re.compile(r"\bfunction\s+(\w+)\s*\(([^;]*?)\)\s*return\s+([\w.]+)\s*;", re.DOTALL)
INTRO = (
    "\n### Functions with a measured call\n\n"
    "Each row gives one plain call and one call with an uncertainty. In the measured call, "
    "each `X_M` is a `U.Measured` value `(Value => X, Std_Dev => S)`. The result is a "
    "`U.Measured_Result`. Read `U.Value`, `U.Std_Dev` and `U.Note_Text` of `R.Output`; "
    "the gradient is in `R.Output.Gradient`.\n\n"
)


def parse_params(text: str) -> list[tuple[list[str], str]]:
    """Return (names, type) for each parameter group of a parameter list."""
    groups = []
    for part in text.split(";"):
        names, _, kind = part.partition(":")
        groups.append(([n.strip() for n in names.split(",")], kind.strip()))
    return groups


def functions() -> list[tuple[str, str, tuple[str, ...], tuple[str, ...]]]:
    """Return (package, name, all arg names, measured arg names), sorted."""
    rows: list[tuple[str, str, tuple[str, ...], tuple[str, ...]]] = []
    for path in sorted((ROOT / "ada" / "src").glob("*.ads")):
        package = "_".join(w.capitalize() for w in path.stem.split("_"))
        text = re.sub(r"--[^\n]*", "", path.read_text(encoding="utf-8"))
        for found in DECL.finditer(text):
            groups = parse_params(found.group(2))
            if not any("U.Measured" in kind for _, kind in groups):
                continue
            args = [n for names, _ in groups for n in names]
            meas = [n for names, kind in groups if "U.Measured" in kind for n in names]
            rows.append((package, found.group(1), tuple(args), tuple(meas)))
    return sorted(set(rows))


def table() -> str:
    """Return the Markdown table."""
    out = [
        "| Function | Package | Plain call | Call with an uncertainty |",
        "|---|---|---|---|",
    ]
    for package, name, args, meas in functions():
        plain = ", ".join(f"{a} => {a}" for a in args)
        unc = ", ".join(f"{a} => {a}_M" if a in meas else f"{a} => {a}" for a in args)
        out.append(f"| `{name}` | `{package}` | `{name} ({plain})` | `{name} ({unc})` |")
    return "\n".join(out)


def render(doc: str) -> str:
    """Return doc with the generated block inserted or replaced."""
    block = f"{START}\n\n{table()}\n\n{END}"
    if START in doc:
        pattern = re.escape(START) + r".*?" + re.escape(END)
        return re.sub(pattern, lambda _m: block, doc, flags=re.DOTALL)
    return doc.replace("\n## Release notes", f"{INTRO}{block}\n\n## Release notes", 1)


def main() -> None:
    """Write docs/ada.md, or fail on a difference when --check is given."""
    target = ROOT / "docs" / "ada.md"
    current = target.read_text(encoding="utf-8")
    updated = render(current)
    if "--check" not in sys.argv:
        target.write_text(updated, encoding="utf-8")
    elif updated != current:
        sys.exit("docs/ada.md differs from tools/gen_ada_uncertain_docs.py output")


main()
