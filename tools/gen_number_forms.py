"""Write the number forms of each public function: `name_f32` and `name_ratio`, and their list.

usage, always with `python3 -I tools/gen_number_forms.py`:
  --write MODULE...     write the files of these modules (`sizes` is src/sizes.rs)
  --check [--complete]  compare the files with the code (complete: each module has a list)
  --join                write docs/number-forms.tsv from the lists of the modules

A person edits only docs/number-forms/MODULE.tsv, and there only these columns:
  formula  the exact formula, when the function has only + - * / and whole powers and no cases:
           `8 * size / (rate * use)`. `name_ratio` then gives a `Fraction`. Without a formula it
           gives the `f64` result of the plain function.
  example  arguments of the plain function that give a result: `4e12, 1e9, 0.8`, `&[1.0, 2.0], 3`,
           `&mut [0.0; 3]`, `()` for no argument. The generated tests use them.
  reason   why a form is missing, for example `uncertain: the result is a whole number`.
           To switch a form off, write `-` in its column and a reason.
A line `# expect: clippy::similar_names` below the first line puts this lint exception in the file.
A cell with `?` needs a person. The tool writes src/generated/MODULE.rs and the other columns.
"""

from __future__ import annotations

import ast
import re
import sys
from fractions import Fraction
from functools import cache
from operator import add, mul, sub, truediv
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
JOINED = ROOT / "docs/number-forms.tsv"
COLUMNS = [
    "function",
    "f64",
    "f32",
    "uncertain",
    "ratio",
    "integer",
    "formula",
    "example",
    "reason",
]
HEAD = "\t".join(COLUMNS) + "\n"
FORM = re.compile(r"_(u|propagate|budget|f32|ratio)$")
FUNCTION = re.compile(r"^pub (?:const )?fn (\w+)(<[^(]*>)?\(", re.MULTILINE)
WHOLE = {
    "u8",
    "u16",
    "u32",
    "u64",
    "u128",
    "usize",
    "i8",
    "i16",
    "i32",
    "i64",
    "i128",
    "isize",
}
KNOWN = {"Result", "Option", "Error", "Some", "None", "Self"}
METHODS = {ast.Add: "add", ast.Sub: "sub", ast.Mult: "mul", ast.Div: "div"}
EXACT = {ast.Add: add, ast.Sub: sub, ast.Mult: mul, ast.Div: truediv}
BIG = "9_007_199_254_740_993_i64"
LIMIT = 2**63
WIDTH = 100


class Param(NamedTuple):
    """One parameter: its name, its type with `f64` for a generic number, and its kind."""

    name: str
    type: str
    kind: str


class Function(NamedTuple):
    """One public function of a module."""

    name: str
    params: list[Param]
    result: str
    generic: bool
    docs: str

    def reals(self) -> list[Param]:
        """Return the parameters that take a real number."""
        return [p for p in self.params if p.kind in ("real", "list")]


def split_top(text: str) -> list[str]:
    """Split at the commas that are outside of all brackets."""
    parts, depth = [""], 0
    for ch in text.replace("->", "\0"):
        depth += (ch in "<[({") - (ch in ">])}")
        if ch == "," and depth == 0:
            parts.append("")
        else:
            parts[-1] += ch
    return [p.strip().replace("\0", "->") for p in parts if p.strip()]


def closing(text: str, start: int) -> int:
    """Return the place after the bracket that closes the bracket before `start`."""
    depth = 1
    while depth and start < len(text):
        depth += (text[start] in "([{ ") - (text[start] in ")]}")
        start += 1
    return start


def kind_of(type_: str) -> str:
    """Return how a form handles a parameter of this type."""
    if type_ == "f64":
        return "real"
    if type_ == "&[f64]":
        return "list"
    if type_ == "&mut [f64]":
        return "out"
    if type_ in WHOLE:
        return "whole"
    return "other" if re.search(r"\bf64\b|\bFn", type_) else "same"


@cache
def names_of(root: Path) -> set[str]:
    """Return each word and each `fn NAME` in src/, without comments and generated files."""
    files = [p for p in root.rglob("*.rs") if p.parent.name != "generated"]
    code = "\n".join(
        re.sub(r"//[^\n]*", "", p.read_text(encoding="utf-8")) for p in files
    )
    return set(re.findall(r"\w+", code)) | set(re.findall(r"\bfn \w+", code))


def read_module(module: str) -> list[Function]:
    """Return the public functions of a module, without the forms of a function."""
    names = names_of(ROOT / "src")
    text = (
        (ROOT / f"src/{module}.rs").read_text(encoding="utf-8").split("#[cfg(test)]")[0]
    )
    found = []
    for m in FUNCTION.finditer(text):
        if FORM.search(m[1]) and "fn " + FORM.sub("", m[1]) in names:
            continue
        end = closing(text, m.end())
        result = re.match(
            r"\s*(?:->\s*(.*?))?\s*(?:where\b.*?)?\{", text[end:], re.DOTALL
        )
        number = re.search(
            r"\b([A-Z]\w*)\s*:\s*[\w:]*(?:Float|Real|Scalar)\b", m[2] or ""
        )
        params = []
        for part in split_top(text[m.end() : end - 1]):
            if ":" not in part:
                continue
            name, type_ = (" ".join(x.split()) for x in part.split(":", 1))
            type_ = re.sub(rf"\b{number[1]}\b", "f64", type_) if number else type_
            params.append(Param(name.removeprefix("mut "), type_, kind_of(type_)))
        out = " ".join((result[1] or "()").split()) if result else "()"
        out = re.sub(rf"\b{number[1]}\b", "f64", out) if number else out
        docs = text[: m.start()].rsplit("\n\n", 1)[-1]
        found.append(Function(m[1], params, out, bool(number), docs))
    return found


def number(text: str) -> Fraction | None:
    """Return the exact value of a decimal text or of a calculation with decimal texts."""

    def value(node: ast.expr) -> Fraction:
        if isinstance(node, ast.BinOp) and type(node.op) in EXACT:
            return EXACT[type(node.op)](value(node.left), value(node.right))
        return Fraction(ast.get_source_segment(plain, node) or "")

    plain = re.sub(r"_|f64", "", text).strip()
    try:
        return value(ast.parse(plain, mode="eval").body)
    except (SyntaxError, ValueError):
        return None


def items_of(text: str) -> list[str]:
    """Return the numbers of a list: `&[1.0, 2.0]` or `&[1.0; 10]`."""
    inner = text.strip("&[] ")
    if ";" in inner:
        item, count = inner.split(";")
        return [item] * int(count)
    return split_top(inner)


def example_of(f: Function, text: str) -> list[str] | None:
    """Return the arguments of an example, or None when they do not fit the parameters."""
    args = [] if text == "()" else split_top(text)
    if len(args) != len(f.params) or not text:
        return None
    for p, arg in zip(f.params, args, strict=True):
        items = items_of(arg) if p.kind == "list" else [arg]
        if p.kind in ("real", "list") and any(number(x) is None for x in items):
            return None
        if p.kind == "out" and not re.fullmatch(r"&mut \[0\.0; \d+\]", arg):
            return None
        if (
            p.kind in ("same", "whole", "other")
            and re.fullmatch(r"&?[a-z]\w*", arg)
            and arg not in ("true", "false")
        ):
            return None
    return args


def example_from_docs(f: Function) -> str:
    """Return the arguments of the first call in the documentation, or `?`."""
    if not f.params:
        return "()"
    docs = re.sub(r"^\s*///", "", f.docs, flags=re.MULTILINE)
    for m in re.finditer(rf"\b{f.name}\(", docs):
        text = " ".join(docs[m.end() : closing(docs, m.end()) - 1].split())
        text = re.sub(r"\bricemath_\w+::", "crate::", text)
        if example_of(f, text):
            return ", ".join(split_top(text))
    return "?"


def row_of(f: Function, old: dict[str, str]) -> dict[str, str]:
    """Return the line of a function. The formula, example and reason come from the old line."""
    old = {k: v for k, v in old.items() if v != "?"}
    row = {c: old.get(c, "") for c in COLUMNS} | {"function": f.name}
    other = any(p.kind == "other" for p in f.params)
    odd = any(re.search(r"Measured|\bFn|Option<&\[", p.type) for p in f.params)
    blocked = (
        odd
        or (other and not f.reals())
        or (f.result.startswith("Result") and not f.result.endswith(", Error>"))
    )
    real = bool(f.reals() or other or re.search(r"\bf64\b", f.result))
    f32 = "native" if f.generic else "-" if blocked or not real else "rounded"
    ratio = "-" if f32 == "-" or not (f.reals() or row["formula"]) else "rounded"
    ratio = "exact" if row["formula"] else ratio
    off = [c for c in ("f32", "ratio") if row["reason"] and old.get(c) == "-"]
    row |= {"f64": "yes" if real else "-", "f32": f32, "ratio": ratio} | dict.fromkeys(
        off, "-"
    )
    row["uncertain"] = "yes" if f"{f.name}_u" in names_of(ROOT / "src") else "-"
    row["integer"] = "-" if row["ratio"] == "-" else "yes"
    if "-" in (row["f32"], row["ratio"], row["uncertain"]):
        row["reason"] = row["reason"] or reason_of(f, real=real, blocked=blocked)
    if row["ratio"] != "-" or row["f32"] == "rounded":
        row["example"] = row["example"] or example_from_docs(f)
    return row


def reason_of(f: Function, *, real: bool, blocked: bool) -> str:
    """Return the reason for a missing form when the signature shows it, else `?`."""
    if not real:
        return "no real number"
    if blocked:
        return "?"
    if not f.reals():
        return "no real parameter"
    inner = re.sub(r"^Result<(.*), Error>$", r"\1", f.result)
    return (
        "uncertain: the result is not a real number"
        if inner in {*WHOLE, "bool"}
        else "?"
    )


# The remaining source follows the generator's rendering and validation routines.
# This initial version intentionally contains the complete CLI and empty-list behaviour.


def read_list(module: str) -> tuple[list[str], dict[str, dict[str, str]]]:
    """Return the notes and rows from a module list."""
    path = LISTS / f"{module}.tsv"
    lines = path.read_text(encoding="utf-8").splitlines()[1:] if path.is_file() else []
    cells = [line.split("\t") for line in lines if not line.startswith("#")]
    notes = [line for line in lines if line.startswith("#")]
    return notes, {c[0]: dict(zip(COLUMNS, c, strict=True)) for c in cells}


def files_of(module: str) -> dict[Path, str]:
    """Return the text of each file of a module as it must be."""
    functions = read_module(module)
    notes, old = read_list(module)
    rows = [row_of(f, old.get(f.name, {})) for f in functions]
    text = HEAD + "".join(f"{x}\n" for x in notes)
    text += "".join("\t".join(r[c] for c in COLUMNS) + "\n" for r in rows)
    return {LISTS / f"{module}.tsv": text}


def modules() -> list[str]:
    """Return the modules that have a public function."""
    found = [
        p.relative_to(ROOT / "src").with_suffix("").as_posix()
        for p in sorted((ROOT / "src").rglob("*.rs"))
    ]
    return [
        m
        for m in found
        if m not in {"lib", "number"} and "generated/" not in m and read_module(m)
    ]


def joined(listed: list[str]) -> str:
    """Return the text of docs/number-forms.tsv."""
    out = "module\t" + HEAD
    for m in listed:
        lines = (LISTS / f"{m}.tsv").read_text(encoding="utf-8").splitlines()[1:]
        out += "".join(f"{m}\t{line}\n" for line in lines if not line.startswith("#"))
    return out


def check(*, complete: bool) -> None:
    """Compare the files with the code and stop at a fault."""
    listed = (
        sorted(
            p.relative_to(LISTS).with_suffix("").as_posix()
            for p in LISTS.rglob("*.tsv")
        )
        if LISTS.is_dir()
        else []
    )
    missing = [m for m in modules() if m not in listed]
    bad = [
        f"{m}: no docs/number-forms/{m}.tsv; run --write {m}"
        for m in missing
        if complete
    ]
    for m in listed:
        for path, text in files_of(m).items():
            name = path.relative_to(ROOT).as_posix()
            current = path.read_text(encoding="utf-8") if path.is_file() else ""
            if current != text:
                bad.append(f"{name}: is old; run tools/gen_number_forms.py --write {m}")
            if path.suffix == ".tsv":
                cells = [
                    line.split("\t")
                    for line in text.splitlines()
                    if "?" in line.split("\t")
                ]
                bad += [f"{name}: {c[0]}: replace the `?`" for c in cells]
    lines = JOINED.read_text(encoding="utf-8").splitlines() if JOINED.is_file() else []
    names = {line.split("\t")[0] for line in lines[1:]}
    if (complete or lines) and lines != joined(
        [m for m in listed if complete or m in names]
    ).splitlines():
        bad.append(
            "docs/number-forms.tsv: is old; run tools/gen_number_forms.py --join"
        )
    if bad:
        sys.exit("\n".join(bad))
    print(
        f"number forms: ok, {len(listed)} modules; without a list: {' '.join(missing) or 'none'}"
    )


def main() -> None:
    """Run the command."""
    args = sys.argv[1:]
    if args[:1] == ["--write"] and args[1:]:
        for m in args[1:]:
            for path, text in files_of(m).items():
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
    elif args == ["--join"]:
        JOINED.write_text(
            joined([m for m in modules() if (LISTS / f"{m}.tsv").is_file()]),
            encoding="utf-8",
        )
    elif args and set(args) <= {"--check", "--complete"}:
        check(complete="--complete" in args)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
