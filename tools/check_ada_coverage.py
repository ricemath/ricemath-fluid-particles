"""Coverage check: each C uncertainty form has a same-name overload in ada/.

Reads only capi/include/ricemath_fluid_particles_uncertain.h and the names in ada/src/*.ads.
A function with a _u or _propagate form counts once; its _f32 form counts with the f64 form.
Use --self-test to run the in-memory checks only (no repository state needed).
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_fluid_particles_uncertain.h"
ADA_SRC = ROOT / "ada/src"

# Functions that cannot have an Ada uncertainty form: name -> reason.
# "Not written yet" is no reason.
EXEMPT: dict[str, str] = {}

FORM = re.compile(r"rm_fluidparticles_([a-z0-9_]+?)_(?:u|propagate)(?:_f32)?\(")
DECL = re.compile(r"\b(?:function|procedure)\s+(\w+)([^;]*);", re.DOTALL)


def c_functions(text: str) -> set[str]:
    """Return base names that have a _u or _propagate form; _f32 counts with f64."""
    return {re.sub(r"_f32$", "", m.group(1)) for m in FORM.finditer(text)}


def ada_names(texts: list[str]) -> set[str]:
    """Return lower-case names of subprograms that take a Measured or U.* argument."""
    names = set()
    for text in texts:
        for m in DECL.finditer(text):
            if "Measured" in m.group(2) or "U." in m.group(2):
                names.add(m.group(1).lower())
    return names


def missing(c_names: set[str], ada: set[str], exempt: dict[str, str]) -> list[str]:
    """Return sorted C names with no Ada overload and no exemption."""
    return sorted(n for n in c_names if n not in ada and n not in exempt)


def exempt_problems(exempt: dict[str, str]) -> list[str]:
    """Return exemption names whose reason is empty or "not written yet"."""
    return [n for n, r in exempt.items() if not r.strip() or "not written yet" in r.lower()]


def self_test() -> None:
    """Run the in-memory checks."""
    c = c_functions(
        "int rm_fluidparticles_foo_u(a);\nint rm_fluidparticles_foo_u_f32(a);\n"
        "int rm_fluidparticles_foo_propagate_f32(a);\nint rm_fluidparticles_bar_propagate(a);\n"
    )
    assert c == {"foo", "bar"}, c  # f32 and f64 count once
    ada = ada_names(["function Foo (X : U.Measured) return Real;\nfunction Bar (X : Measured);"])
    assert not missing(c, ada, {})
    assert missing(c, ada - {"bar"}, {}) == ["bar"]  # a removed form fails and names it
    assert exempt_problems({"a": "", "b": "Not written yet", "c": "no real input"}) == ["a", "b"]
    assert not exempt_problems(EXEMPT), "each exemption needs a real reason"


def main() -> int:
    """Run the coverage check and return the exit code."""
    self_test()
    if "--self-test" in sys.argv:
        print("ada coverage self-test: ok")
        return 0
    c = c_functions(HEADER.read_text())
    ada = ada_names([p.read_text() for p in sorted(ADA_SRC.glob("*.ads"))])
    gone = missing(c, ada, EXEMPT)
    if gone:
        print(
            f"ada coverage: {len(gone)} of {len(c)} functions have no Ada overload:",
            file=sys.stderr,
        )
        for name in gone:
            print(f"  {name}", file=sys.stderr)
        return 1
    print(f"ada coverage: {len(c)} functions, all have an Ada overload")
    return 0


if __name__ == "__main__":
    sys.exit(main())
