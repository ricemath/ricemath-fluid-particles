"""Write the Swift wrapper files and the function table of the Swift page from the C headers.

Use `python3 -I tools/gen_swift.py` to write the files and `--check` to find a difference.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ("ricemath_fluidparticles.h", "ricemath_fluid_particles_uncertain.h")
OUT = ROOT / "swift" / "Sources" / "RiceMathFluidParticles"
TEST_OUT = ROOT / "swift" / "tests" / "RiceMathFluidParticlesTests"
PAGE = ROOT / "swift" / "README.md"
FUNCTIONS_MD = ROOT / "docs" / "pages" / "functions.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
PREFIX = "rm_fluidparticles_"
BANNER = "// DO NOT EDIT. Written by python3 -I tools/gen_swift.py from the C headers.\n"
FIXED_ARRAYS = {"state": 4, "fluid_velocity": 2}
UTILITY = {"error_kind", "error_kind_name", "version", "note_text"}
DECL = re.compile(r"^(?:int32_t|const char \*)\s*(rm_fluidparticles_\w+)\(([^;]*)\);", re.MULTILINE)


class Param(NamedTuple):
    """One C parameter: its type and its name."""

    ctype: str
    name: str


class Func(NamedTuple):
    """One C function: its short name and its parameters."""

    name: str
    params: tuple[Param, ...]


def camel(name: str) -> str:
    """Return the lower camel case form of a snake case name."""
    head, *tail = name.split("_")
    return head + "".join(part[:1].upper() + part[1:] for part in tail)


def parse_param(text: str) -> Param:
    """Split one C parameter into its type and its name."""
    found = re.match(r"^(.*?)(\w+)$", text.strip())
    if found is None:
        message = f"cannot read the C parameter: {text}"
        raise ValueError(message)
    return Param(found.group(1).strip(), found.group(2))


def read_functions(root: Path) -> list[Func]:
    """Return every function that the C headers declare, in header order."""
    funcs: list[Func] = []
    for header in HEADERS:
        text = (root / "capi" / "include" / header).read_text(encoding="utf-8")
        for found in DECL.finditer(text):
            short = found.group(1)[len(PREFIX) :]
            if short.endswith(("_ratio", "_i64")):
                continue  # the forms of this language come with its own task
            params = tuple(parse_param(p) for p in found.group(2).split(","))
            funcs.append(Func(short, params))
    return funcs


def precision(func: Func) -> str:
    """Return the Swift type of a function: Double or Float."""
    text = " ".join(p.ctype for p in func.params)
    return "Float" if "float" in text or "_f32" in text else "Double"


def base_name(short: str) -> str:
    """Return the name of a function without its f32 and measured marks."""
    return short.removesuffix("_f32").removesuffix("_u").removesuffix("_f32")


def kind_of(func: Func) -> str:
    """Return the group of a function: plain, measured, propagate or utility."""
    if func.name in UTILITY:
        return "utility"
    if func.name.endswith(("_propagate", "_propagate_f32")):
        return "propagate"
    if any(p.ctype in {"rm_measured", "rm_measured_f32"} for p in func.params):
        return "measured"
    return "plain"


def swift_type(ctype: str, prec: str) -> str:
    """Return the Swift type of a scalar C type."""
    return "Int32" if ctype == "int32_t" else prec


def plain_args(func: Func, prec: str) -> tuple[list[str], list[str]]:
    """Return the Swift parameter list and the C call arguments of a plain function."""
    decl: list[str] = []
    call: list[str] = []
    skip = False
    for param in func.params[:-2]:
        label = camel(param.name)
        if skip or param.ctype == "size_t":
            skip = False
            continue
        if param.ctype.startswith("rm_fluidparticles_drag_fn"):
            decl.append(f"drag: @escaping ({prec}) throws -> {prec}")
            call += ["callback", "context"]
            skip = True
        elif param.ctype.startswith("const"):
            fixed = FIXED_ARRAYS.get(param.name)
            decl.append(f"{label}: [{prec}]")
            call.append(f"{label}Pointer.baseAddress")
            if fixed is None:
                call.append(f"{label}.count")
        else:
            decl.append(f"{label}: {swift_type(param.ctype, prec)}")
            call.append(label)
    return decl, call


def plain_body(func: Func, prec: str, call: list[str]) -> list[str]:
    """Return the body lines of a plain wrapper."""
    c_name = PREFIX + func.name
    arrays = [p for p in func.params if p.ctype.startswith("const")]
    has_drag = any(p.ctype.startswith("rm_fluidparticles_drag_fn") for p in func.params)
    out_array = func.name.startswith("particle_trajectory_step")
    suffix = "F32" if prec == "Float" else ""
    array = "Array" if out_array else ""
    start = f"[{prec}](repeating: 0, count: 4)" if out_array else f"{prec}(0)"
    invoke = "invokeArray" if out_array else "invoke"
    args = ", ".join(call)
    lines: list[str] = []
    for param in arrays:
        label = camel(param.name)
        if param.name in FIXED_ARRAYS:
            lines.append(
                f'  try requireCount({label}.count, {FIXED_ARRAYS[param.name]}, "{param.name}")'
            )
    inner = f"{c_name}({args}, out, detail)"
    for param in reversed(arrays):
        label = camel(param.name)
        inner = f"{label}.withUnsafeBufferPointer {{ {label}Pointer in {inner} }}"
    if has_drag:
        lines.append(
            f"  return try invokeDrag{array}{suffix}(drag, {start}) "
            f"{{ callback, context, out, detail in {inner} }}"
        )
    else:
        lines.append(f"  return try {invoke}({start}) {{ out, detail in {inner} }}")
    return lines


def render_plain(func: Func) -> str:
    """Return the Swift text of one plain function."""
    prec = precision(func)
    decl, call = plain_args(func, prec)
    result = f"[{prec}]" if func.name.startswith("particle_trajectory_step") else prec
    name = camel(base_name(func.name))
    head = f"  public static func {name}({', '.join(decl)}) throws -> {result} {{"
    body = plain_body(func, prec, call)
    return "\n".join([head, *("  " + line for line in body), "  }"])


def render_measured(func: Func) -> str:
    """Return the Swift text of one function with measured inputs."""
    prec = precision(func)
    inputs = func.params[:-2]
    decl = [
        f"{camel(p.name)}: Measured<{prec}>"
        if p.ctype.startswith("rm_measured")
        else f"{camel(p.name)}: {swift_type(p.ctype, prec)}"
        for p in inputs
    ]
    call = [
        f"cMeasured({camel(p.name)})" if p.ctype.startswith("rm_measured") else camel(p.name)
        for p in inputs
    ]
    c_out = "rm_measured_out_f32" if prec == "Float" else "rm_measured_out"
    name = camel(base_name(func.name))
    return (
        f"  public static func {name}({', '.join(decl)}) throws -> MeasuredResult<{prec}> {{\n"
        f"    let raw = try invoke({c_out}()) {{ out, detail in\n"
        f"      {PREFIX}{func.name}({', '.join(call)}, out, detail)\n"
        f"    }}\n"
        f"    return makeResult(raw)\n"
        f"  }}"
    )


def render_propagate(func: Func, arity: int) -> str:
    """Return the Swift text of one propagation function."""
    prec = precision(func)
    c_out = "rm_measured_out_f32" if prec == "Float" else "rm_measured_out"
    name = camel(base_name(func.name))
    return (
        f"  public static func {name}(values: [{prec}], stdDevs: [{prec}], "
        f"correlation: [{prec}]? = nil) throws -> Propagation<{prec}> {{\n"
        f"    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, "
        f"arity: {arity}, zero: {c_out}()) {{ v, s, c, out, gradient, detail in\n"
        f"      {PREFIX}{func.name}(v, s, c, out, gradient, detail)\n"
        f"    }}\n"
        f"  }}"
    )


def arity_of(funcs: list[Func]) -> dict[str, int]:
    """Return the number of real inputs of each function, by base name."""
    found: dict[str, int] = {}
    for func in funcs:
        if kind_of(func) == "plain" and precision(func) == "Double":
            found[func.name] = sum(1 for p in func.params[:-2] if p.ctype == "double")
    return found


def render_files(funcs: list[Func]) -> dict[str, str]:
    """Return the text of each generated Swift file, by file name."""
    arity = arity_of(funcs)
    groups: dict[str, list[str]] = {"plain": [], "measured": [], "propagate": []}
    for func in funcs:
        kind = kind_of(func)
        if kind == "plain":
            groups[kind].append(render_plain(func))
        elif kind == "measured":
            groups[kind].append(render_measured(func))
        elif kind == "propagate":
            plain = base_name(func.name).removesuffix("_propagate")
            groups[kind].append(render_propagate(func, arity[plain]))
    files = {}
    for kind, text in (("plain", "Plain"), ("measured", "Measured"), ("propagate", "Propagate")):
        body = "\n\n".join(groups[kind])
        files[f"Generated{text}.swift"] = (
            f"{BANNER}// Swift wrappers of the C functions of the {kind} group.\n\n"
            f"import CRiceMathFluidParticles\n\nextension FluidParticles {{\n{body}\n}}\n"
        )
    return files


def dispatch_args(func: Func, prec: str) -> str:
    """Return the Swift arguments of one dispatch call, read from the array x."""
    args: list[str] = []
    index = 0
    skip = False
    for param in func.params[:-2]:
        label = camel(param.name)
        if skip:
            skip = False
        elif param.ctype.startswith("rm_fluidparticles_drag_fn"):
            conv = "Float" if prec == "Float" else ""
            law, shape = "Int32(x[0])", f"{conv}(x[1])"
            call = f"FluidParticles.dragCoefficient(law: {law}, sphericity: {shape}, re: $0)"
            args.append(f"drag: {{ try {call} }}")
            index = 2
            skip = True
        else:
            word = "Int32" if param.ctype == "int32_t" else ("Float" if prec == "Float" else "")
            args.append(f"{label}: {word}(x[{index}])")
            index += 1
    return ", ".join(args)


def render_dispatch(funcs: list[Func]) -> str:
    """Return the Swift test file that calls each scalar function by its C name."""
    parts = [f"{BANNER}// Call each scalar function by name, for the replay test.\n"]
    parts.append("import RiceMathFluidParticles\n")
    for prec, word in (("Double", "F64"), ("Float", "F32")):
        lines = [f"func dispatch{word}(_ name: String, _ x: [Double]) throws -> Double? {{"]
        lines.append("  switch name {")
        for func in funcs:
            plain = kind_of(func) == "plain"
            if not plain or precision(func) != prec or func.name.startswith("basset"):
                continue
            if func.name.startswith("particle_trajectory"):
                continue
            call = f"FluidParticles.{camel(base_name(func.name))}({dispatch_args(func, prec)})"
            lines.append(f'  case "{base_name(func.name)}": return Double(try {call})')
        lines += ["  default: return nil", "  }", "}", ""]
        parts.append("\n".join(lines))
    return "\n".join(parts)


def read_sections(text: str) -> dict[str, str]:
    """Return the text of each ### section of functions.md, by snake case name."""
    found: dict[str, str] = {}
    for part in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        head, _, body = part.partition("\n")
        body = re.split(r"^## ", body, flags=re.MULTILINE)[0].rstrip()
        found[head.strip().strip("`")] = f"### {head}\n{body}\n"
    return found


def unit_of(text: str) -> str:
    """Return the unit that a line of the input list names."""
    found = re.search(r"\((no unit)\)|, in ([^.]*?)\.", text)
    if found is None:
        return "no unit"
    return found.group(1) or found.group(2)


def table_row(name: str, section: str | None) -> str:
    """Return one line of the function table."""
    swift = camel(name)
    if section is None:
        return f"| `{swift}` | see the C header | see the C header |"
    items = re.findall(r"^- `(\w+)`: (.*)$", section, re.MULTILINE)
    inputs = ", ".join(f"`{camel(i)}` ({unit_of(t)})" for i, t in items) or "none"
    result = re.search(r"^\*\*Result:\*\* (.*)$", section, re.MULTILINE)
    out_unit = unit_of(result.group(1)) if result else "no unit"
    return f"| `{swift}` | {inputs} | {out_unit} |"


def rename_line(line: str) -> str:
    """Return one line of functions.md with Swift names."""
    head = re.match(r"^### `(\w+)`$", line)
    item = re.match(r"^- `(\w+)`: (.*)$", line)
    if head:
        return f"### `{camel(head.group(1))}`"
    if item:
        return f"- `{camel(item.group(1))}`: {item.group(2)}"
    return line


def rename_section(section: str) -> str:
    """Return a section of functions.md with Swift names in its headers and input lists."""
    return "\n".join(rename_line(line) for line in section.splitlines())


def read_left_out(root: Path) -> list[tuple[str, str]]:
    """Return the lines of the file of functions that are not in this package."""
    path = root / "swift" / "not-in-this-package.tsv"
    rows = [line.split("\t", 1) for line in path.read_text(encoding="utf-8").splitlines() if line]
    return [(row[0], row[1]) for row in rows]


def page_block(root: Path, funcs: list[Func]) -> str:
    """Return the generated block of the page: the table and one section per function."""
    sections = read_sections(FUNCTIONS_MD.read_text(encoding="utf-8"))
    plain = sorted({f.name for f in funcs if kind_of(f) == "plain" and precision(f) == "Double"})
    left = read_left_out(root)
    rows = [table_row(n, sections.get(n)) for n in plain]
    rows += [f"| `{camel(n)}` | not in this package | not in this package |" for n, _ in left]
    names = ", ".join(n for n, _ in left)
    lines = [
        BEGIN,
        "| Function | Inputs (unit) | Result (unit) |",
        "| --- | --- | --- |",
        *rows,
        "",
        f"Not in this language: {names}.",
        "",
        *(rename_section(sections[n]) + "\n" for n in plain if n in sections),
        END,
    ]
    return "\n".join(lines)


def replace_block(page: str, block: str) -> str:
    """Return the page text with the generated block in place of the old one."""
    head, _, rest = page.partition(BEGIN)
    _, _, tail = rest.partition(END)
    return head + block + tail


def expected_outputs(root: Path) -> dict[Path, str]:
    """Return the text that each generated file must have."""
    funcs = read_functions(root)
    outputs = {OUT / name: text for name, text in render_files(funcs).items()}
    outputs[TEST_OUT / "GeneratedDispatch.swift"] = render_dispatch(funcs)
    page = PAGE.read_text(encoding="utf-8")
    if BEGIN in page and END in page:
        outputs[PAGE] = replace_block(page, page_block(root, funcs))
    return outputs


def main() -> int:
    """Write the generated files, or with --check find a difference."""
    check = "--check" in sys.argv
    status = 0
    for path, text in expected_outputs(ROOT).items():
        current = path.read_text(encoding="utf-8") if path.is_file() else None
        if current == text:
            continue
        if check:
            sys.stderr.write(f"gen_swift: {path.relative_to(ROOT)} is not up to date\n")
            status = 1
        else:
            path.write_text(text, encoding="utf-8")
    return status


if __name__ == "__main__":
    sys.exit(main())
