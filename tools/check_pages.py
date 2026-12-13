"""Gate check of the user pages (standard library only): python3 -I tools/check_pages.py.

docs/pages/functions.md must hold a `###` header and an "In plain words" paragraph for each public
function of the crate root. Each page that has the line `<!-- user-page -->` must hold the
Languages line, the footer and `## Release notes`, no banned text outside a last `## Technical
notes` section, and the exact "In plain words" paragraph of each function that it documents.
Use `--self-test` to run the tests of this check.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
BASE = "https://github.com/ricemath/ricemath-fluid-particles/blob/main/"
_U = BASE + "docs/pages/under-construction.md#"
_LANGS = [
    ("Rust", BASE + "README.md"),
    ("Go", BASE + "go/README.md"),
    ("Python", BASE + "python/README.md"),
    ("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
    ("C", BASE + "docs/c-api.md"),
    ("R (under construction)", _U + "r"),
    ("Perl", BASE + "docs/perl.md"),
    ("Java (under construction)", _U + "java"),
    ("Ada (under construction)", _U + "ada"),
    ("Kotlin (under construction)", _U + "kotlin"),
    ("Fortran (under construction)", _U + "fortran"),
    ("MATLAB and Octave", BASE + "docs/matlab.md"),
    ("C# and .NET (under construction)", _U + "csharp"),
    ("Excel", BASE + "docs/excel.md"),
    ("PHP (under construction)", _U + "php"),
    ("Swift (under construction)", _U + "swift"),
    ("Visual Basic (under construction)", _U + "vb"),
]
LANG = "**Languages:** " + " | ".join(f"[{name}]({url})" for name, url in _LANGS)
FOOT = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    f"Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]({BASE}LICENSE-MIT) or "
    f"the [Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
SPECIAL = ("functions.md", "under-construction.md")
PLAIN = "**In plain words:**"
TECH = "## Technical notes"
MULTI = re.MULTILINE
ALL = re.DOTALL


def norm(name: str) -> str:
    """Compare names without case, backticks and underscores."""
    return name.replace("`", "").replace("_", "").lower()


def public_functions(lib_text: str) -> list[str]:
    """Return the function names that src/lib.rs re-exports at the crate root."""
    names = []
    for block in re.findall(r"pub use [a-z_]+::\{(.*?)\};|pub use [a-z_]+::(\w+);", lib_text, ALL):
        items = re.split(r"[,\s]+", block[0] or block[1])
        names += [item for item in items if item and item[0].islower()]
    return names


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
    faults = [m for ok, m in ((LANG in text, "the Languages line is missing"),
                              (FOOT in text, "the footer is missing")) if not ok]
    special = pathlib.PurePath(name).name in SPECIAL
    if not special and "## Release notes" not in text:
        faults.append("## Release notes is missing")
    faults += check_words(text)
    return faults if special else faults + check_docs(text, funcs, plain)


def run(root: pathlib.Path) -> list[str]:
    """Check functions.md and every user page; return the faults with the page names."""
    funcs = public_functions((root / "src/lib.rs").read_text(encoding="utf-8"))
    fn_text = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    faults = ["docs/pages/functions.md: " + x for x in check_functions(fn_text, funcs)]
    plain = sections(fn_text)
    pages = [root / p for p in ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md")]
    pages += sorted((root / "docs").glob("*.md")) + sorted((root / "docs/pages").glob("*.md"))
    for page in pages:
        if page.is_file():
            found = check_page(str(page), page.read_text(encoding="utf-8"), funcs, plain)
            faults += [f"{page.relative_to(root)}: {x}" for x in found]
    return faults


def self_test() -> None:
    """Run the cases: a good page passes; each fault is found."""
    funcs = ["rafter_length", "slope"]
    fn = ("### `rafter_length`\n\n**In plain words:** Tells you the length.\n\n**Inputs:**\n\n"
          "### `slope`\n\n**In plain words:** Gives the slope.\n")
    plain = sections(fn)
    good = "\n".join([LANG, "## Release notes", "### RafterLength", "",
                      PLAIN + " Tells you the length.", "", "Not in this language: slope", "", FOOT])

    def bad(text: str) -> bool:
        return bool(check_page("a.md", text, funcs, plain))

    assert check_functions(fn, funcs) == []
    assert check_functions(fn.replace("### `slope`", "### `other`"), funcs)
    assert check_functions(fn.replace(PLAIN + " Gives the slope.", "x"), funcs)
    assert not bad(good)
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
    assert not check_page("functions.md", good.replace("## Release notes\n", ""), funcs, plain)
    lib = "pub use a::{X_MAX, f_one, G};\npub use b::{h_two};\npub use c::{DragLaw, k};"
    assert public_functions(lib) == ["f_one", "h_two", "k"]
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
