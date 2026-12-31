"""Gate check of the user pages (standard library only): python3 -I tools/check_pages.py.

Checks docs/pages/functions.md (a header and plain words for each public function) and each page
with the line `<!-- user-page -->`. Use `--self-test` to run the tests of this check.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
BASE = "https://github.com/ricemath/ricemath-fluid-particles/blob/main/"
_LANGS = re.split(
    r"\|",
    "Rust|README.md|Go|go/README.md|Python|python/README.md|"
    "JavaScript and TypeScript|wasm/js/README.md|C|docs/c-api.md|R|r/README.md|Perl|docs/perl.md|"
    "Java|java/README.md|Ada|docs/ada.md|COBOL|cobol/README.md|Kotlin|kotlin/README.md|"
    "Fortran|fortran/README.md|"
    "MATLAB and Octave|docs/matlab.md|"
    "C# and .NET|csharp/README.md|Excel|docs/excel.md|PHP|php/README.md|Swift|swift/README.md|"
    "Visual Basic|vb/README.md",
)


def _link(name: str, tail: str) -> str:
    """Return one Markdown link of the Languages line."""
    return f"[{name}]({BASE}{tail})"


LANG = "**Languages:** " + " | ".join(map(_link, _LANGS[::2], _LANGS[1::2]))
FOOT = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    f"Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]({BASE}LICENSE-MIT) or "
    f"the [Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
PREP = "<!-- package: in preparation -->"
REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)
BANNED = re.split(
    r"\|",
    "factory-progress|dev-0|PLAN.md|mutants|lint standard|fixture|route O|route X|"
    "not yet published|names no overlap",
)
NAMES = (
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "java/README.md",
    "r/README.md",
    "cobol/README.md",
    "csharp/README.md",
    "kotlin/README.md",
    "php/README.md",
    "swift/README.md",
    "vb/README.md",
)
SPECIAL = ("functions.md", "under-construction.md")
GUIDE = "docs/guide/numbers-with-an-uncertainty.md"
FIRST = "## Without uncertainty nothing changes"
PLAIN = "**In plain words:**"
TECH = "## Technical notes"
MULTI = re.MULTILINE
ALL = re.DOTALL


def norm(name: str) -> str:
    """Compare names without case, backticks and underscores."""
    return name.replace("`", "").replace("_", "").lower()


def public_functions(lib_text: str, root: pathlib.Path = ROOT) -> list[str]:
    """Return the function names that src/lib.rs re-exports at the crate root."""
    names = []
    for block in re.findall(r"pub use [a-z_]+::\{(.*?)\};|pub use [a-z_]+::(\w+);", lib_text, ALL):
        items = re.split(r"[,\s]+", block[0] or block[1])
        names += [item for item in items if item and item[0].islower()]
    # Generated forms follow their plain function's page and language coverage.
    generated = {
        name
        for path in (root / "src/generated").rglob("*.rs")
        for name in re.findall(r"^pub fn (\w+)\(", path.read_text(encoding="utf-8"), MULTI)
    }
    return [name for name in names if name not in generated]


def sections(text: str) -> dict[str, str | None]:
    """Map the first word of each ### header to its 'In plain words' paragraph (or None)."""
    found: dict[str, str | None] = {}
    for part in re.split(r"^### ", text, flags=MULTI)[1:]:
        head, _, body = part.partition("\n")
        word = re.split(r"[\s(]", head.replace("`", "").strip())[0]
        body = re.split(r"^#{1,3} ", body, flags=MULTI)[0]
        found_plain = re.search(re.escape(PLAIN) + r"[ \t]*(.*?)(?:\n\s*\n|\Z)", body, ALL)
        found[norm(word)] = found_plain.group(1).strip() if found_plain else None
    return found


def check_functions(text: str, funcs: list[str]) -> list[str]:
    """Check that each function has a header and a plain-words paragraph."""
    got = sections(text)
    faults = []
    for name in funcs:
        if norm(name) not in got:
            faults.append(f"no ### header for {name}")
        elif not got[norm(name)]:
            faults.append(f"no 'In plain words' paragraph for {name}")
    return faults


def left_out(text: str) -> set[str]:
    """Return the normalized names of the 'Not in this language' lines."""
    names = set()
    for line in text.splitlines():
        if line.startswith("Not in this language:"):
            names.update(norm(i.strip(".")) for i in re.split(r"[,;\s]+", line.split(":", 1)[1]))
    return names


def check_words(text: str) -> list[str]:
    """Check the banned text, which is allowed only in a last Technical notes section."""
    body, _, tail = text.partition(TECH)
    faults = []
    if re.search(r"^## ", tail, MULTI):
        faults.append("## Technical notes is not the last section")
    faults += [f"banned text: {word}" for word in BANNED if word in body]
    return faults


def check_docs(text: str, funcs: list[str], plain: dict[str, str | None]) -> list[str]:
    """Check that each function is documented with the exact paragraph, or named as left out."""
    got = sections(text)
    left = left_out(text)
    faults = []
    for fn in funcs:
        key = norm(fn)
        hit = next((k for k in (key, "new" + key) if k in got), None)
        if hit is None and key not in left:
            faults.append(f"function {fn} is neither documented nor named as left out")
        elif hit is not None and got[hit] != plain[key]:
            faults.append(f"the 'In plain words' paragraph of {fn} differs from functions.md")
    return faults


def check_page(name: str, text: str, funcs: list[str], plain: dict[str, str | None]) -> list[str]:
    """Return the faults of one page; a page without the user-page line has none."""
    if MARK not in text:
        return []
    faults = [
        m
        for ok, m in (
            (LANG in text, "the Languages line is missing"),
            (FOOT in text, "the footer is missing"),
        )
        if not ok
    ]
    faults += [
        f"{name}: registry absence claim on line {number}: {line.strip()}"
        for number, line in enumerate(text.splitlines(), start=1)
        if not line.lstrip().startswith("|") and REGISTRY_ABSENCE.search(line)
    ]
    special = pathlib.PurePath(name).name in SPECIAL
    if not special and "## Release notes" not in text:
        faults.append("## Release notes is missing")
    faults += check_words(text)
    return faults if special or PREP in text else faults + check_docs(text, funcs, plain)


def check_guide(text: str) -> list[str]:
    """Check the uncertainty guide: its first section, the banned text and the plain call first."""
    faults = check_words(text)
    heads = [line for line in text.splitlines() if line.startswith("## ")]
    if not heads or heads[0] != FIRST:
        faults.append(f"the first section must be '{FIRST}'")
    plain, measured = text.find("stokes_drag_coefficient("), text.find("_u(")
    if plain < 0 or measured < 0 or plain > measured:
        faults.append("the plain call must come before the measured call")
    return faults


def run(root: pathlib.Path) -> list[str]:
    """Check functions.md and every user page; return the faults with the page names."""
    funcs = public_functions((root / "src/lib.rs").read_text(encoding="utf-8"), root)
    fn_text = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    faults = ["docs/pages/functions.md: " + x for x in check_functions(fn_text, funcs)]
    plain = sections(fn_text)
    pages = [root / p for p in NAMES]
    pages += sorted((root / "docs").glob("*.md")) + sorted((root / "docs/pages").glob("*.md"))
    for page in pages:
        if page.is_file():
            found = check_page(str(page), page.read_text(encoding="utf-8"), funcs, plain)
            faults += [f"{page.relative_to(root)}: {x}" for x in found]
    guide = root / GUIDE
    if guide.is_file():
        faults += [f"{GUIDE}: {x}" for x in check_guide(guide.read_text(encoding="utf-8"))]
    else:
        faults.append(f"{GUIDE}: the page is missing")
    return faults


def self_test() -> None:
    """Run the cases: a good page passes; each fault is found."""
    funcs = ["rafter_length", "slope"]
    fn = (
        "### `rafter_length`\n\n**In plain words:** Tells you the length.\n\n**Inputs:**\n\n"
        "### `slope`\n\n**In plain words:** Gives the slope.\n"
    )
    plain = sections(fn)
    good = "\n".join(
        [
            LANG,
            "## Release notes",
            "### RafterLength",
            "",
            PLAIN + " Tells you the length.",
            "",
            "Not in this language: slope",
            "",
            FOOT,
        ]
    )

    def bad(text: str) -> bool:
        return bool(check_page("a.md", text, funcs, plain))

    assert check_functions(fn, funcs) == []
    assert check_functions(fn.replace("### `slope`", "### `other`"), funcs)
    assert check_functions(fn.replace(PLAIN + " Gives the slope.", "x"), funcs)
    assert not bad(good)
    faults = check_page(
        "csharp/README.md", good + "\nThe package is not on NuGet yet.\n", funcs, plain
    )
    assert any("csharp/README.md: registry absence claim" in fault for fault in faults)
    table = good + "\n| Other platforms | source | not on PyPI yet |\n"
    assert not check_page("python/README.md", table, funcs, plain)
    assert not bad("no marker here fixture")
    assert bad(good.replace("### RafterLength", "### Other"))
    assert bad(good.replace("Tells you the length.", "Tells the length."))
    assert bad(good.replace("---\n**[justanyone.com]", "---\n**[x]"))
    assert bad(good.replace(LANG, "Languages"))
    assert bad(good.replace("## Release notes", "## Notes"))
    assert bad(good + "\nSee PLAN.md\n")
    assert bad(good.replace("Not in this language: slope", ""))
    assert not bad(good + "\n" + TECH + "\nPLAN.md\n")
    assert bad(good.replace(FOOT, TECH + "\nPLAN.md\n\n## More\n" + FOOT))
    prep = good.replace("Not in this language: slope", "").replace("### RafterLength", PREP)
    assert not bad(prep.replace(PLAIN + " Tells you the length.", "x"))
    assert bad(prep.replace(PREP, "x").replace(PLAIN + " Tells you the length.", "x"))
    assert not check_page("functions.md", good.replace("## Release notes\n", ""), funcs, plain)
    lib = "pub use a::{X_MAX, f_one, G};\npub use b::{h_two};\npub use c::{DragLaw, k};"
    assert public_functions(lib) == ["f_one", "h_two", "k"]
    page = f"# T\n\n{FIRST}\n\n```rust\nstokes_drag_coefficient(1)\n```\n\nx_u(1)\n"
    assert not check_guide(page)
    assert check_guide(page.replace(FIRST, "## Other"))
    assert check_guide(page.replace("stokes_drag_coefficient(1)", "x"))
    assert check_guide(page + "\nPLAN.md\n")
    sys.stdout.write("check_pages self-test ok\n")


def main() -> None:
    """Run the self-test or check the pages of this repository."""
    if "--self-test" in sys.argv:
        self_test()
        return
    problems = run(ROOT)
    for problem in problems:
        sys.stdout.write(f"check_pages: {problem}\n")
    if problems:
        sys.exit(1)
    sys.stdout.write("check_pages ok\n")


if __name__ == "__main__":
    main()
