"""Generate the PHP FFI declarations, the wrapper class and the page table.

Run `python3 -I tools/gen_php.py` to write the files, or add `--check` to compare them.
Standard library only. The C headers are the only input.
"""

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = (
    "capi/include/ricemath_fluidparticles.h",
    "capi/include/ricemath_fluid_particles_uncertain.h",
)
PREFIX = "rm_fluidparticles_"
DECL = "php/src/declarations.h"
WRAP = "php/src/FluidParticles.php"
PAGE = "php/README.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
PROTO = re.compile(r"^(int32_t|const char \*)\s*(rm_fluidparticles_\w+)\((.*)\);$")
NAME = re.compile(r"^(?P<base>.*?)(?P<f32>_f32)?(?P<kind>_u|_propagate)?(?P<f32b>_f32)?$")
OUT_LEN = {"particle_trajectory_step": 4}
UNITS = {
    "diameter": "m",
    "height": "m",
    "height0": "m",
    "length": "m",
    "curvature_radius": "m",
    "rho_particle": "kg/m^3",
    "rho_fluid": "kg/m^3",
    "mu": "Pa s",
    "mu_particle": "Pa s",
    "g": "m/s^2",
    "velocity": "m/s",
    "v0": "m/s",
    "v_terminal": "m/s",
    "relative_velocity": "m/s",
    "fluid_velocity": "m/s",
    "time": "s",
    "tau": "s",
    "dt": "s",
    "gradient": "Pa/m",
    "surface_tension": "N/m",
    "yield_stress": "Pa",
    "consistency": "Pa s^n",
    "state": "m, m, m/s, m/s",
    "law": "law code",
}
RESULT_UNITS = {
    "settling_velocity": "m/s",
    "terminal_velocity": "m/s",
    "basset_history_force": "N",
    "particle_trajectory_step": "m, m, m/s, m/s",
}
UTILITY = {
    "error_kind": ("int $code", "int", "(int) self::text('error_kind', $code, false)"),
    "error_kind_name": ("int $code", "string", "self::text('error_kind_name', $code)"),
    "version": ("", "string", "self::text('version', null)"),
    "note_text": ("int $note", "string", "self::text('note_text', $note)"),
}


@dataclass
class Func:
    """One C function with its parsed parts."""

    cname: str
    ret: str
    params: list[tuple[str, str]]
    doc: str
    base: str = ""
    f32: bool = False
    kind: str = "plain"
    utility: bool = False


def camel(text: str) -> str:
    """Return the lowerCamelCase form of a snake_case name."""
    head, *tail = text.split("_")
    return head + "".join(part[:1].upper() + part[1:] for part in tail)


def split_param(text: str) -> tuple[str, str]:
    """Split one C parameter into its type and its name."""
    found = re.match(r"^(.*?)(\w+)$", text.strip())
    if found is None:
        message = f"cannot read parameter: {text}"
        raise ValueError(message)
    return found.group(1).strip(), found.group(2)


def read_headers() -> tuple[list[str], list[Func]]:
    """Return the typedef lines and the functions of both headers."""
    typedefs: list[str] = []
    funcs: list[Func] = []
    for rel in HEADERS:
        doc = ""
        for line in (ROOT / rel).read_text().splitlines():
            if line.startswith("typedef ") and line not in typedefs and "rm_ratio" not in line:
                typedefs.append(line)
            found = PROTO.match(line)
            if found and found.group(2).endswith(("_ratio", "_i64")):
                continue
            if found:
                params = [split_param(p) for p in found.group(3).split(", ") if p != "void"]
                funcs.append(Func(found.group(2)[len(PREFIX) :], found.group(1), params, doc))
                doc = ""
            elif line.startswith("/* ") and line.endswith(" */") and "\n" not in line:
                doc = line[3:-3]
    return typedefs, funcs


def classify(funcs: list[Func]) -> None:
    """Set the base name, the precision and the kind of each function."""
    for func in funcs:
        names = [name for _, name in func.params]
        func.utility = "detail" not in names
        parts = NAME.match(func.cname)
        if parts is None:
            continue
        func.base = parts.group("base")
        func.f32 = bool(parts.group("f32") or parts.group("f32b"))
        if func.utility:
            func.base = func.cname
        elif parts.group("kind") == "_propagate":
            func.kind = "propagate"
        elif parts.group("kind") == "_u":
            func.kind = "measured"


def php_type(ctype: str) -> str:
    """Return the PHP type of a C scalar type."""
    return "int" if ctype == "int32_t" else "float"


def plain_method(func: Func) -> str:
    """Return the PHP source of a plain call (scalars, callbacks and arrays)."""
    sig, args, last = [], [], ""
    elem = "float" if func.f32 else "double"
    for ctype, name in func.params:
        pname = camel(name)
        if name in ("out", "detail"):
            continue
        if "drag_fn" in ctype:
            sig.append(f"\\Closure ${pname}")
            args.append(f"${pname}")
        elif name == "ctx":
            args.append("null")
        elif ctype == "size_t":
            args.append(f"count(${last})")
        elif ctype.startswith("const"):
            sig.append(f"array ${pname}")
            args.append(f"${pname}")
            last = pname
        else:
            sig.append(f"{php_type(ctype)} ${pname}")
            args.append(f"${pname}")
    out_len = OUT_LEN.get(func.base, 0)
    ret = "array" if out_len else "float"
    body = f"Call::scalar('{func.cname}', '{elem}', [{', '.join(args)}], {out_len})"
    return render(func, sig, ret, body)


def measured_method(func: Func) -> str:
    """Return the PHP source of a call with uncertain inputs."""
    names = [camel(n) for t, n in func.params if t.startswith("rm_measured") and n != "out"]
    sig = [f"Measured ${n}" for n in names]
    args = ", ".join(f"${n}" for n in names)
    body = f"Call::measured('{func.cname}', {str(func.f32).lower()}, [{args}])"
    return render(func, sig, "MeasuredResult", body)


def propagate_method(func: Func, arity: int) -> str:
    """Return the PHP source of a propagation call."""
    sig = [
        "array $values",
        "array $stdDevs",
        "?array $correlation = null",
        "bool $gradient = false",
    ]
    body = (
        f"Call::propagate('{func.cname}', {str(func.f32).lower()}, {arity}, "
        "$values, $stdDevs, $correlation, $gradient)"
    )
    return render(func, sig, "Propagation", body)


def render(func: Func, sig: list[str], ret: str, body: str) -> str:
    """Return one static method with its comment."""
    doc = func.doc or "Call the C function of the same name."
    name = method_name(func)
    return (
        f"    /** {doc} (C: {PREFIX}{func.cname}) */\n"
        f"    public static function {name}({', '.join(sig)}): {ret}\n"
        f"    {{\n        return {body};\n    }}\n"
    )


def method_name(func: Func) -> str:
    """Return the PHP method name of a function."""
    suffix = {"plain": "", "measured": "Measured", "propagate": "Propagate"}[func.kind]
    return camel(func.base) + ("F32" if func.f32 else "") + suffix


def utility_method(func: Func) -> str:
    """Return the PHP source of a helper function without a status."""
    sig, ret, body = UTILITY[func.cname]
    name = camel(func.cname)
    doc = func.doc or "Return the text of the C function of the same name."
    return (
        f"    /** {doc} (C: {PREFIX}{func.cname}) */\n"
        f"    public static function {name}({sig}): {ret}\n"
        f"    {{\n        return {body};\n    }}\n"
    )


def make_declarations(typedefs: list[str], funcs: list[Func]) -> str:
    """Return the text of php/src/declarations.h."""
    lines = ["/* DO NOT EDIT: generated by tools/gen_php.py from the C headers. */"]
    lines += typedefs
    for func in funcs:
        params = ", ".join(f"{t} {n}" if not t.endswith("*") else f"{t}{n}" for t, n in func.params)
        lines.append(f"{func.ret} {PREFIX}{func.cname}({params or 'void'});")
    return "\n".join(lines) + "\n"


def make_wrapper(funcs: list[Func]) -> str:
    """Return the text of php/src/FluidParticles.php."""
    arity = {f.cname: len(f.params) - 2 for f in funcs if f.kind == "plain" and not f.utility}
    parts = []
    for func in funcs:
        if func.utility:
            parts.append(utility_method(func))
        elif func.kind == "plain":
            parts.append(plain_method(func))
        elif func.kind == "measured":
            parts.append(measured_method(func))
        else:
            plain = func.base + ("_f32" if func.f32 else "")
            parts.append(propagate_method(func, arity[plain]))
    head = (
        "<?php\n"
        "// DO NOT EDIT: generated by tools/gen_php.py from the C headers.\n"
        "declare(strict_types=1);\n\n"
        "namespace RiceMath\\FluidParticles;\n\n"
        "/** All functions of the C library as static methods. */\n"
        "final class FluidParticles\n{\n"
        "    private static function text(string $name, ?int $code, bool $string = true)"
        ": string|int\n"
        "    {\n        return Call::text($name, $code, $string);\n    }\n\n"
    )
    return head + "\n".join(parts) + "}\n"


def unit_of(name: str) -> str:
    """Return the unit of an input name."""
    return UNITS.get(name, "1")


def result_unit(base: str, docs: list[str]) -> str:
    """Return the unit of a result."""
    if base in RESULT_UNITS:
        return RESULT_UNITS[base]
    for doc in docs:
        found = re.search(r"\(([^()]*)\)\.?$", doc)
        if found:
            return found.group(1)
    return "1"


def make_table(funcs: list[Func]) -> str:
    """Return the function table of the page, one line for each function."""
    groups: dict[str, list[Func]] = {}
    for func in funcs:
        groups.setdefault(func.base, []).append(func)
    rows = ["| Function | Inputs (unit) | Result (unit) | Forms |", "|---|---|---|---|"]
    for base, items in groups.items():
        first = next(f for f in items if (f.kind == "plain" and not f.f32) or f.utility)
        if first.utility:
            ins = ", ".join(f"`{n}`" for t, n in first.params if t == "int32_t") or "none"
            rows.append(f"| `{camel(base)}` | {ins} | text | one form |")
            continue
        ins = (
            ", ".join(
                f"`{camel(n)}` ({unit_of(n)})"
                for t, n in first.params
                if n not in ("out", "detail", "ctx") and t != "size_t"
            )
            or "none"
        )
        ins = ins.replace("`drag` (1)", "`drag` (callback)")
        res = result_unit(base, [f.doc for f in items])
        forms = ", ".join(f"`{method_name(f)}`" for f in items)
        rows.append(f"| `{camel(base)}` | {ins} | {res} | {forms} |")
    return "\n".join(rows)


def norm(name: str) -> str:
    """Compare names without case, backticks and underscores."""
    return name.replace("`", "").replace("_", "").lower()


def read_plain_words() -> dict[str, tuple[str, str | None]]:
    """Map each name of docs/pages/functions.md to its first word and its plain-words text."""
    text = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    found: dict[str, tuple[str, str | None]] = {}
    for part in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        head, _, body = part.partition("\n")
        word = re.split(r"[\s(]", head.replace("`", "").strip())[0]
        body = re.split(r"^#{1,3} ", body, flags=re.MULTILINE)[0]
        plain = re.search(r"\*\*In plain words:\*\*[ \t]*(.*?)(?:\n\s*\n|\Z)", body, re.DOTALL)
        found[norm(word)] = (word, plain.group(1).strip() if plain else None)
    return found


def make_sections(groups: dict[str, list[Func]]) -> str:
    """Return one section for each function, with the plain words of functions.md."""
    words = read_plain_words()
    parts = []
    for base, items in groups.items():
        first = items[0]
        plain = words.get(norm(base), ("", None))[1]
        lines = [f"### `{camel(base)}`", ""]
        lines += [f"**In plain words:** {plain or first.doc or 'Returns text.'}", ""]
        shown = [(t, n) for t, n in first.params if n not in ("out", "detail", "ctx")]
        shown = [(t, n) for t, n in shown if t != "size_t"]
        if shown and not first.utility:
            lines += ["**Inputs:**"]
            lines += [f"- `{camel(n)}`: {unit_of(n)}" for _, n in shown]
            lines += [""]
        forms = ", ".join(f"`{method_name(f)}`" for f in items)
        lines += [f"**Result:** {result_unit(base, [f.doc for f in items])}.", ""]
        lines += [f"**Methods:** {forms}.", ""]
        parts.append("\n".join(lines))
    return "\n".join(parts)


def make_block(funcs: list[Func]) -> str:
    """Return the table, the left-out line and the sections of the page."""
    groups: dict[str, list[Func]] = {}
    for func in funcs:
        groups.setdefault(func.base, []).append(func)
    have = {norm(base) for base in groups}
    left = [word for key, (word, _) in read_plain_words().items() if key not in have]
    note = (
        f"Not in this language: {', '.join(left)}.\n\n"
        "These Rust helpers have no C entry point. Call the scalar methods in a loop.\n"
        if left
        else "All functions of the C headers have PHP methods. There are no excluded functions.\n"
    )
    return "\n".join((make_table(funcs), "", note, make_sections(groups)))


def build() -> dict[str, str]:
    """Return the new text of each generated file."""
    typedefs, funcs = read_headers()
    classify(funcs)
    page = (ROOT / PAGE).read_text()
    table = make_block(funcs)
    head, _, rest = page.partition(BEGIN)
    _, _, tail = rest.partition(END)
    if not rest:
        message = f"{PAGE} has no {BEGIN} marker"
        raise SystemExit(message)
    new_page = f"{head}{BEGIN}\n{table}\n{END}{tail}"
    return {
        DECL: make_declarations(typedefs, funcs),
        WRAP: make_wrapper(funcs),
        PAGE: new_page,
    }


def main(argv: list[str]) -> int:
    """Write the files, or compare them with `--check`."""
    check = "--check" in argv
    bad = 0
    for rel, text in build().items():
        path = ROOT / rel
        if check:
            if not path.exists() or path.read_text() != text:
                sys.stderr.write(f"stale generated file: {rel}\n")
                bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
