#!/usr/bin/env python3
"""Check the user pages of the repository (standard library only).

Usage: check_pages.py [--self-test]

docs/pages/functions.md must hold a `###` header and an "In plain words" paragraph for each public
function of the crate root. Each page that has the line `<!-- user-page -->` must hold the Languages
line, the footer and `## Release notes`, no banned text outside a last `## Technical notes` section,
and the exact "In plain words" paragraph of each function that it documents.
"""
import glob
import os
import re
import sys

BASE = "https://github.com/ricemath/ricemath-fluid-particles/blob/main/"
_U = BASE + "docs/pages/under-construction.md#"
_LANGS = [
    ("Rust", BASE + "README.md"), ("Go", BASE + "go/README.md"),
    ("Python", BASE + "python/README.md"), ("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
    ("C", BASE + "docs/c-api.md"), ("R (under construction)", _U + "r"),
    ("Perl", BASE + "docs/perl.md"), ("Java (under construction)", _U + "java"),
    ("Ada (under construction)", _U + "ada"), ("Kotlin (under construction)", _U + "kotlin"),
    ("Fortran (under construction)", _U + "fortran"), ("MATLAB and Octave", BASE + "docs/matlab.md"),
    ("C# and .NET (under construction)", _U + "csharp"), ("Excel", BASE + "docs/excel.md"),
    ("PHP (under construction)", _U + "php"), ("Swift (under construction)", _U + "swift"),
    ("Visual Basic (under construction)", _U + "vb"),
]
LANG = "**Languages:** " + " | ".join("[%s](%s)" % pair for pair in _LANGS)
FOOT = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](" + BASE + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + BASE + "LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O",
          "route X", "not yet published", "names no overlap"]
SPECIAL = ("functions.md", "under-construction.md")
PLAIN = "**In plain words:**"
TECH = "## Technical notes"


def norm(name):
    return name.replace("`", "").replace("_", "").lower()


def public_functions(lib_text):
    names = []
    for block in re.findall(r"pub use [a-z_]+::\{(.*?)\};|pub use [a-z_]+::(\w+);", lib_text, re.S):
        for item in re.split(r"[,\s]+", block[0] or block[1]):
            if item and item[0].islower():
                names.append(item)
    return names


def sections(text):
    """Map the normalized first word of each ### header to its 'In plain words' paragraph or None."""
    found = {}
    parts = re.split(r"^### ", text, flags=re.M)[1:]
    for part in parts:
        head, _, body = part.partition("\n")
        word = re.split(r"[\s(]", head.replace("`", "").strip())[0]
        body = re.split(r"^#{1,3} ", body, flags=re.M)[0]
        m = re.search(r"^" + re.escape(PLAIN) + r"[ \t]*(.*?)(?:\n\s*\n|\Z)", body, re.M | re.S)
        found[norm(word)] = m.group(1).strip() if m else None
    return found


def check_functions(text, funcs):
    got = sections(text)
    faults = []
    for name in funcs:
        if norm(name) not in got:
            faults.append("no ### header for %s" % name)
        elif not got[norm(name)]:
            faults.append("no 'In plain words' paragraph for %s" % name)
    return faults


def check_page(name, text, funcs, plain):
    if MARK not in text:
        return []
    faults = []
    if LANG not in text:
        faults.append("the Languages line is missing")
    if FOOT not in text:
        faults.append("the footer is missing")
    base = os.path.basename(name)
    if base not in SPECIAL and "## Release notes" not in text:
        faults.append("## Release notes is missing")
    body = text
    if TECH in text:
        body, _, tail = text.partition(TECH)
        if re.search(r"^## ", tail, re.M):
            faults.append("## Technical notes is not the last section")
    for word in BANNED:
        if word in body:
            faults.append("banned text: %s" % word)
    if base in SPECIAL:
        return faults
    got = sections(text)
    left = set()
    for line in text.splitlines():
        if line.startswith("Not in this language:"):
            for item in re.split(r"[,;\s]+", line.split(":", 1)[1]):
                left.add(norm(item.strip(".")))
    for fn in funcs:
        key = norm(fn)
        hit = key if key in got else "new" + key if "new" + key in got else None
        if hit is None:
            if key not in left:
                faults.append("function %s is neither documented nor named in 'Not in this language'" % fn)
        elif got[hit] != plain[key]:
            faults.append("the 'In plain words' paragraph of %s differs from functions.md" % fn)
    return faults


def run(root):
    with open(os.path.join(root, "src/lib.rs"), encoding="utf-8") as f:
        funcs = public_functions(f.read())
    with open(os.path.join(root, "docs/pages/functions.md"), encoding="utf-8") as f:
        fn_text = f.read()
    faults = ["docs/pages/functions.md: " + x for x in check_functions(fn_text, funcs)]
    plain = {norm(k): v for k, v in sections(fn_text).items()}
    pages = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
    pages += sorted(glob.glob(os.path.join(root, "docs/*.md")) + glob.glob(os.path.join(root, "docs/pages/*.md")))
    for page in pages:
        path = page if os.path.isabs(page) else os.path.join(root, page)
        if os.path.isfile(path):
            with open(path, encoding="utf-8") as f:
                faults += [os.path.relpath(path, root) + ": " + x for x in check_page(path, f.read(), funcs, plain)]
    return faults


def self_test():
    funcs = ["rafter_length", "slope"]
    fn = "### `rafter_length`\n\n**In plain words:** Tells you the length.\n\n**Inputs:**\n\n### `slope`\n\n**In plain words:** Gives the slope.\n"
    plain = {norm(k): v for k, v in sections(fn).items()}
    good = "\n".join([LANG, "## Release notes", "### RafterLength", "", PLAIN + " Tells you the length.", "",
                      "Not in this language: slope", "", FOOT])
    assert check_functions(fn, funcs) == []
    assert check_functions(fn.replace("### `slope`", "### `other`"), funcs)
    assert check_functions(fn.replace(PLAIN + " Gives the slope.", "x"), funcs)
    assert check_page("a.md", good, funcs, plain) == []
    assert check_page("a.md", "no marker here fixture", funcs, plain) == []
    assert check_page("a.md", good.replace("### RafterLength", "### Other"), funcs, plain)
    assert check_page("a.md", good.replace("Tells you the length.", "Tells the length."), funcs, plain)
    assert check_page("a.md", good.replace("---\n**[justanyone.com]", "---\n**[x]"), funcs, plain)
    assert check_page("a.md", good.replace(LANG, "Languages"), funcs, plain)
    assert check_page("a.md", good.replace("## Release notes", "## Notes"), funcs, plain)
    assert check_page("a.md", good + "\nSee PLAN.md\n", funcs, plain)
    assert check_page("a.md", good.replace("Not in this language: slope", ""), funcs, plain)
    assert check_page("a.md", good.replace(FOOT, FOOT + "\n" + TECH + "\nPLAN.md\n"), funcs, plain) == []
    assert check_page("a.md", good.replace(FOOT, TECH + "\nPLAN.md\n\n## More\n" + FOOT), funcs, plain)
    assert check_page("functions.md", good.replace("## Release notes\n", ""), funcs, plain) == []
    assert public_functions("pub use a::{X_MAX, f_one, G};\npub use b::{h_two};\npub use c::{DragLaw, k};") == ["f_one", "h_two", "k"]
    print("check_pages self-test ok")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
        sys.exit(0)
    problems = run(os.getcwd())
    for p in problems:
        print("check_pages: " + p)
    if problems:
        sys.exit(1)
    print("check_pages ok")
