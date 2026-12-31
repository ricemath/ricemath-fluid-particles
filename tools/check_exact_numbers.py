"""Stop the gate on a rounded decimal literal in the Rust files of tools/exact_scope.txt.

Rule: an exact number is a fraction of two integers (`1.0 / 3.0`), never rounded decimal text.
A decimal literal passes when its value is an integer or has a power of two as denominator, or
when a mark covers it. Marks are `//` comments that start with the mark and have text after it:
  // cited: SOURCE                  one measured, fitted or chosen number of this line
  // cited-begin: SOURCE ... // cited-end        the lines between them
  // exact-ok: REASON               a tolerance or a limit of an algorithm
  // exact-ok-begin: REASON ... // exact-ok-end  a table of constants with its formula
The check reads the code up to a line `#[cfg(test)]`; it skips comments, strings and characters.

Usage: python3 -I tools/check_exact_numbers.py [--self-test]
"""

from __future__ import annotations

import string
import sys
from fractions import Fraction
from pathlib import Path

SCOPE = Path("tools/exact_scope.txt")
MARKS = ("cited-begin:", "cited:", "exact-ok-begin:", "exact-ok:")
IDENT = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_"
DIGITS = string.digits
Literal = tuple[int, str]


def _skip_block(text: str, i: int) -> int:
    """Return the index after the nested block comment that starts at i."""
    depth = 0
    n = len(text)
    while i < n:
        if text.startswith("/*", i):
            depth += 1
            i += 2
        elif text.startswith("*/", i):
            depth -= 1
            i += 2
            if depth == 0:
                return i
        else:
            i += 1
    return n


def _skip_string(text: str, i: int) -> int:
    """Return the index after the string that starts with a quote at i."""
    i += 1
    while i < len(text) and text[i] != '"':
        i += 2 if text[i] == "\\" else 1
    return i + 1


def _skip_raw(text: str, i: int) -> int:
    """Return the index after the raw string whose hashes or quote start at i."""
    hashes = 0
    while text[i] == "#":
        hashes += 1
        i += 1
    end = text.find('"' + "#" * hashes, i + 1)
    return len(text) if end < 0 else end + 1 + hashes


def _skip_quote(text: str, i: int) -> int:
    """Return the index after a character literal at i, or after the lifetime tick."""
    if text[i + 1 : i + 2] == "\\":
        end = text.find("'", i + 3)
        return len(text) if end < 0 else end + 1
    if text[i + 2 : i + 3] == "'":
        return i + 3
    return i + 1


def _number(text: str, i: int) -> tuple[int, str, bool]:
    """Read the number at i; return the end, the text and whether it is a decimal literal."""
    n = len(text)
    if text[i] == "0" and text[i + 1 : i + 2] in ("x", "o", "b"):
        j = i + 2
        while j < n and text[j] in IDENT:
            j += 1
        return j, text[i:j], False
    j = i
    while j < n and text[j] in DIGITS + "_":
        j += 1
    if i > 0 and text[i - 1] == ".":
        return j, text[i:j], False
    is_float = False
    if text[j : j + 1] == "." and text[j + 1 : j + 2] in tuple(DIGITS):
        is_float = True
        j += 1
        while j < n and text[j] in DIGITS + "_":
            j += 1
    elif text[j : j + 1] == "." and text[j + 1 : j + 2] not in (".", *IDENT):
        is_float = True
        j += 1
    j, exp = _exponent(text, j)
    k = j
    while k < n and text[k] in IDENT:
        k += 1
    suffix = text[j:k]
    return k, text[i:k], is_float or exp or suffix in ("f32", "f64")


def _exponent(text: str, j: int) -> tuple[int, bool]:
    """Read an exponent at j; return the new index and whether there was one."""
    if text[j : j + 1] not in ("e", "E"):
        return j, False
    k = j + 1
    if text[k : k + 1] in ("+", "-"):
        k += 1
    if text[k : k + 1] not in tuple(DIGITS):
        return j, False
    while k < len(text) and text[k] in DIGITS + "_":
        k += 1
    return k, True


def _word(text: str, i: int) -> int:
    """Return the index after the word at i, or after a whole string that it opens."""
    j = i
    while j < len(text) and text[j] in IDENT:
        j += 1
    word = text[i:j]
    after = text[j : j + 1]
    if word in ("r", "br") and after in ('"', "#"):
        return _skip_raw(text, j)
    if word == "b" and after == '"':
        return _skip_string(text, j)
    return j


def scan(text: str) -> tuple[list[Literal], dict[int, str]]:
    """Return the decimal literals (line, text) and the `//` comment of each line."""
    lits: list[Literal] = []
    comments: dict[int, str] = {}
    line = 1
    i = 0
    n = len(text)
    while i < n:
        c = text[i]
        j = i + 1
        if text.startswith("//", i):
            j = text.find("\n", i)
            j = n if j < 0 else j
            comments[line] = text[i + 2 : j].strip()
        elif text.startswith("/*", i):
            j = _skip_block(text, i)
        elif c == '"':
            j = _skip_string(text, i)
        elif c == "'":
            j = _skip_quote(text, i)
        elif c in DIGITS and (i == 0 or text[i - 1] not in IDENT):
            j, tok, decimal = _number(text, i)
            if decimal:
                lits.append((line, tok))
        elif c in IDENT:
            j = _word(text, i)
        line += text.count("\n", i, j)
        i = j
    return lits, comments


def is_exact(literal: str) -> bool:
    """Tell whether the decimal value is an integer or has a power of two as denominator."""
    body = literal.replace("_", "")
    for suffix in ("f32", "f64"):
        body = body.removesuffix(suffix)
    den = Fraction(body.rstrip(".") if body.endswith(".") else body).denominator
    return den & (den - 1) == 0


def _mark(comment: str) -> tuple[str, str] | None:
    """Return (mark, text) when the comment starts with a mark."""
    for mark in (*MARKS, "cited-end", "exact-ok-end"):
        if comment.startswith(mark):
            return mark, comment[len(mark) :].strip()
    return None


def _covered_lines(
    comments: dict[int, str], name: str, errors: list[str]
) -> tuple[set[int], set[int]]:
    """Return the lines that a mark covers; add the errors of empty marks."""
    covered: set[int] = set()
    ranges: set[int] = set()
    cited = exact = False
    for line in range(1, max(comments, default=0) + 1):
        found = _mark(comments.get(line, ""))
        mark, text = found or ("", "x")
        if mark.endswith(":") and not text:
            errors.append(f"{name}:{line}: mark {mark} has no text")
        if mark in ("cited-begin:", "exact-ok-begin:"):
            cited, exact = cited or mark[0] == "c", exact or mark[0] == "e"
        if cited or exact:
            ranges.add(line)
        if mark in ("cited:", "exact-ok:") and text:
            covered.add(line)
        if mark == "cited-end":
            cited = False
        if mark == "exact-ok-end":
            exact = False
    return covered, ranges


def check_text(name: str, text: str) -> list[str]:
    """Return the error messages of the code in text."""
    lines = text.split("\n")
    for k, row in enumerate(lines):
        if row.strip() == "#[cfg(test)]":
            text = "\n".join(lines[:k])
            break
    lits, comments = scan(text)
    errors: list[str] = []
    covered, ranges = _covered_lines(comments, name, errors)
    for line, tok in lits:
        if line in covered or line in ranges or is_exact(tok):
            continue
        errors.append(f"{name}:{line}: literal {tok} is not exact; use a fraction or mark")
    return errors


PASSES = [
    "1.0 / 3.0",
    "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
    "0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
    "1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
    "7 0xFF 0b1 0o7 1_000",
    "pair.0 + pair.1.0 1..2 1.max(2) 3u8",
    '"0.1"',
    "// 0.1",
    "/* a /* 0.1 */ 0.1 */",
    'r#"0.3"#',
    "3f64 + 2_f32 + 1_000.5",
    "#[cfg(test)]\n0.3",
    "fn f<'a>(x: &'a f64) {}",
    "let c = 'x'; let d = '\\n'; 1.0",
]
FAILS = [
    ("0.3333333333333333", "t:1: literal 0.3333333333333333 is not exact; use a fraction or mark"),
    ("0.1_f64", ""),
    ("0.1f32", ""),
    ("1e-7", ""),
    ("2.5e-3", ""),
    ("3.1_41", ""),
    ("1_000.1", ""),
    ("1.1e0", ""),
    ("0.1; // cited:", ""),
    ("0.1; // exact-ok:", ""),
    ("// cited-begin:\n1.0", ""),
    ("// cited-end\n0.1", "t:2: literal 0.1 is not exact; use a fraction or mark"),
    ("0.1; // note: cited: x", ""),
]


def self_test() -> int:
    """Run the cases in memory; return the exit code."""
    bad = [f"must pass: {t!r}: {check_text('t', t)}" for t in PASSES if check_text("t", t)]
    for text, message in FAILS:
        got = check_text("t", text)
        if not got or (message and got[0] != message):
            bad.append(f"must fail: {text!r}: {got}")
    for line in bad:
        print(line)
    if not bad:
        print("check_exact_numbers self-test: ok")
    return 1 if bad else 0


def main(argv: list[str]) -> int:
    """Run the self-test or check the files of the scope."""
    if argv == ["--self-test"]:
        return self_test()
    errors: list[str] = []
    for raw in SCOPE.read_text(encoding="utf-8").splitlines():
        name = raw.strip()
        if not name:
            continue
        path = Path(name)
        if not path.is_file():
            print(f"{name}: not a file")
            return 1
        errors += check_text(name, path.read_text(encoding="utf-8"))
    for error in errors:
        print(error)
    if not errors:
        print("check_exact_numbers: ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
