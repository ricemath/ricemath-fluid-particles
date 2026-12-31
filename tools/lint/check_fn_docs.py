"""Require Usage, Examples, See also, and (for Result) Errors on public functions.

Run with python3 -I tools/lint/check_fn_docs.py. Only the standard library is used.
Scan src/**/*.rs, excluding comments and literals from item matching. This is a
source lint for explicit pub fn items, including methods, not a macro expander.
"""

import pathlib
import re
import sys

ITEM = re.compile(r"\bpub\s+(?:(?:async|const|unsafe|extern)\s+)*fn\s+(\w+)")
TOKEN = re.compile(
    r'//[^\n]*|/\*|\b(?:b|c)?r(?P<hashes>\#*)"|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\\n])\'',
    re.DOTALL,
)
RESULT = re.compile(r"\s*->\s*(?:(?:\w+)\s*::\s*)*Result\s*<")


def code_only(source: str) -> str:
    """Mask comments and string/character literals while preserving source offsets."""
    parts = []
    start = 0
    while match := TOKEN.search(source, start):
        end = match.end()
        if match.group() == "/*":
            depth = 1
            while depth and end < len(source):
                if source.startswith("/*", end):
                    depth += 1
                    end += 2
                elif source.startswith("*/", end):
                    depth -= 1
                    end += 2
                else:
                    end += 1
        elif match.group("hashes") is not None:
            closing = '"' + match.group("hashes")
            closing_at = source.find(closing, end)
            end = len(source) if closing_at < 0 else closing_at + len(closing)
        parts.extend(
            (source[start : match.start()], re.sub(r"[^\n]", " ", source[match.start() : end]))
        )
        start = end
    return "".join(parts) + source[start:]


def doc_block(source: str, code: str, position: int) -> list[str]:
    """Read the preceding /// block across whitespace and outer attributes."""
    prefix = source[:position].rstrip()
    while prefix.endswith("]"):
        cursor = len(prefix) - 1
        depth = 1
        while cursor and depth:
            cursor -= 1
            if code[cursor] == "]":
                depth += 1
            elif code[cursor] == "[":
                depth -= 1
        if depth or cursor == 0 or code[cursor - 1] != "#":
            break
        prefix = prefix[: cursor - 1].rstrip()
    docs = []
    for line in reversed(prefix.splitlines()):
        stripped = line.lstrip()
        if not stripped.startswith("///") or stripped.startswith("////"):
            break
        docs.append(stripped[3:].removeprefix(" ").rstrip())
    return list(reversed(docs))


def returns_result(code: str, start: int) -> bool:
    """Find the function's parameter list, skipping generic Fn bounds."""
    angles = 0
    parentheses = 0
    for position in range(start, len(code)):
        char = code[position]
        if char == "<" and parentheses == 0:
            angles += 1
        elif char == ">" and code[position - 1] != "-" and parentheses == 0:
            angles -= 1
        elif char == "(" and angles == 0:
            parentheses += 1
        elif char == ")" and parentheses:
            parentheses -= 1
            if parentheses == 0:
                return RESULT.match(code, position + 1) is not None
    return False


def headings(docs: list[str]) -> set[str]:
    """Collect level-one headings outside fenced code examples."""
    found = set()
    fence = ""
    for doc_line in docs:
        if doc_line.startswith(("    ", "\t")):
            continue
        line = doc_line.lstrip(" ")
        if fence:
            if re.fullmatch(re.escape(fence[0]) + "{" + str(len(fence)) + r",}\s*", line):
                fence = ""
        elif match := re.match(r"(`{3,}|~{3,})", line):
            fence = match.group()
        elif line.startswith("# "):
            found.add(line.rstrip("# "))
    return found


def check_source(path: pathlib.Path, source: str) -> list[str]:
    """Return file:line diagnostics for each explicit public function's omissions."""
    code = code_only(source)
    faults = []
    for match in ITEM.finditer(code):
        required = ["# Usage", "# Examples", "# See also"]
        if returns_result(code, match.end()):
            required.append("# Errors")
        present = headings(doc_block(source, code, match.start()))
        missing = [section for section in required if section not in present]
        if missing:
            line = source.count("\n", 0, match.start()) + 1
            faults.append(f"{path}:{line}: {match[1]}: missing {', '.join(missing)}")
    return faults


def main() -> int:
    """Check the crate's source tree and return a failing status for missing sections."""
    root = pathlib.Path(__file__).resolve().parents[2]
    faults = []
    for path in sorted((root / "src").rglob("*.rs")):
        # Generated number forms receive documentation from the plain functions.
        if "generated" in path.relative_to(root / "src").parts:
            continue
        faults.extend(check_source(path.relative_to(root), path.read_text(encoding="utf-8")))
    for fault in faults:
        print(fault)
    if not faults:
        print("public function rustdoc sections: ok")
    return int(bool(faults))


if __name__ == "__main__":
    sys.exit(main())
