"""Check that each language folder has each function of the C header.

Usage: check_language_functions.py [--write | --self-test | --exports LIBRARY.so]
docs/language-coverage.md has the exceptions: a table with rows `| language | function | reason |`.
The function may be a pattern (`*_u`). A reason such as "later" is refused.
tools/language_gaps/LANGUAGE.txt groups missing names by the word before the first `_`.
Names on each line and lines are sorted; single-name lines are also accepted.
Lists only become shorter: --write changes only affected files and removes empty ones.
When the folder does not exist, --write creates it from the missing functions.
--exports compares the header with the names in the compiled C library.
"""

import os
import re
import shutil
import subprocess
import sys
import tempfile
from collections import Counter
from fnmatch import fnmatch
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TABLE = "docs/language-coverage.md"
GAPS = "tools/language_gaps"
GAP_HEADER = (
    "# Functions of the C header that this language does not have yet. "
    "Write them; add no line; names with the same first word are on one line.\n"
)
LANGUAGES = {  # folder: the endings of its source files
    "wasm": (".rs", ".js", ".ts", ".mjs"),
    "python": (".py", ".pyi", ".rs"),
    "go": (".go",),
    "ada": (".ads", ".adb"),
    "r": (".R", ".r", ".c"),
    "java": (".java",),
    "csharp": (".cs",),
    "fortran": (".f90", ".F90", ".inc"),
    "cobol": (".cpy", ".cob", ".cbl", ".md"),
    "perl": (".pm", ".pl"),
    "matlab": (".m", ".c"),
    "excel": (".ts", ".js", ".mjs", ".json"),
    "excel-xll": (".c", ".h", ".rs"),
}
SKIP = re.compile(
    r"(^|/)(tests?|t|examples?|package-tests|target|node_modules|build|obj|man)/"
)
TEST = re.compile(r"_test\.go$|Test\.java$|(^|/)test_|\.test\.")
NAME = re.compile(r"\b(rm_\w+)\s*\(")
WORD = re.compile(r"[A-Za-z0-9_]+")
HELPER = re.compile(
    r"((status|detail|note|error)_?(message|text|name|kind|kind_name)|status|abi_version"
    r"|settings_(align|size|apply_env\w*)|(scratch|work)_len\w*|last_error\w*)$"
)
ENDINGS = {
    "_u": ("u", "uncertain", "uncertainty", "withuncertainty", "measured"),
    "_propagate": ("propagate", "propagated", "p"),
    "_f32": ("f32", "float32", "single", "f"),
}
BAD_REASON = re.compile(
    r"not written|to ?do|tbd|later|missing|not done|under construction", re.IGNORECASE
)
Row = tuple[str, str, str]


def plain(name: str) -> str:
    """Return a name in lower case without underscores."""
    return name.lower().replace("_", "")


def c_names(root: Path) -> set[str]:
    """Return the names of the functions in the C headers."""
    found: set[str] = set()
    for path in root.glob("capi/include/*.h"):
        text = path.read_text(encoding="utf-8")
        text = re.sub(
            r"/\*.*?\*/|//[^\n]*|^\s*#.*?$", " ", text, flags=re.DOTALL | re.MULTILINE
        )
        found |= set(NAME.findall(text))
    return found


def functions(root: Path) -> list[str]:
    """Return the functions without the common start of their C names and without helpers."""
    parts = [name.split("_")[1:] for name in c_names(root)]
    own = {
        plain(p.stem.removesuffix("_uncertain")) for p in root.glob("capi/include/*.h")
    }
    own |= {name.removeprefix("ricemath") for name in own}
    for pieces in parts:  # the start `rm_LIBRARY_`, where LIBRARY can have underscores
        size = next(
            (i for i in (3, 2, 1) if "".join(pieces[:i]) in own and len(pieces) > i), 0
        )
        del pieces[:size]
    while parts:  # another start that nine of ten names have
        first, count = Counter(p[0] for p in parts).most_common(1)[0]
        if count < max(0.9 * len(parts), 3):
            break
        parts = [p[1:] if p[0] == first and len(p) > 1 else p for p in parts]
    return sorted({n for p in parts if not HELPER.fullmatch(n := "_".join(p))})


def spellings(name: str) -> set[str]:
    """Return the names that another language can have for a function."""
    out = {""}
    again = True
    while again:
        again = False
        for ending, words in ENDINGS.items():
            if name.endswith(ending):
                name, again = name.removesuffix(ending), True
                out = {word + rest for word in words for rest in out}
    return {plain(name) + rest for rest in out}


def names(root: Path, language: str) -> set[str]:
    """Return the names in the sources of a language, also without the start of the C name."""
    found: set[str] = set()
    folder = root / language
    for path in folder.rglob("*"):
        name = str(path.relative_to(folder))
        if (
            path.suffix not in LANGUAGES[language]
            or SKIP.search(name)
            or TEST.search(name)
        ):
            continue
        for word in {
            path.stem,
            *WORD.findall(path.read_text(encoding="utf-8", errors="replace")),
        }:
            pieces = word.split("_")
            found |= {plain("_".join(pieces[i:])) for i in range(min(len(pieces), 6))}
    return found


def exceptions(root: Path) -> list[Row]:
    """Return the rows of the table of exceptions."""
    path = root / TABLE
    text = path.read_text(encoding="utf-8") if path.is_file() else ""
    rows = [
        [c.strip(" `") for c in x.strip("| ").split("|", 2)] for x in text.splitlines()
    ]
    return [(r[0], r[1], r[2]) for r in rows if len(r) == 3 and r[0] in LANGUAGES]


def absent(all_names: list[str], have: dict[str, set[str]]) -> set[tuple[str, str]]:
    """Return each language with each function that it does not have."""
    return {
        (x, n)
        for x, there in have.items()
        for n in all_names
        if not spellings(n) & there
    }


def check(
    lost: set[tuple[str, str]], rows: list[Row], gaps: set[tuple[str, str]]
) -> list[str]:
    """Return the functions with no reason and no gap line, and the lines that are wrong."""
    out = [
        f"{x}: {f}: this is no reason: {why}"
        for x, f, why in rows
        if BAD_REASON.search(why)
    ]
    excused = {
        (x, n) for x, n in lost if any(x == r[0] and fnmatch(n, r[1]) for r in rows)
    }
    out += [f"{x}: {n} is absent" for x, n in sorted(lost - excused - gaps)]
    out += [
        f"{x}: {n} is there: run --write" for x, n in sorted(gaps - (lost - excused))
    ]
    unused = [
        r for r in rows if not any(x == r[0] and fnmatch(n, r[1]) for x, n in lost)
    ]
    return out + [f"{r[0]}: {r[1]}: the exception is not necessary" for r in unused]


def read_gaps(path: Path) -> set[tuple[str, str]]:
    """Return the list of functions that are not written yet."""
    legacy = path.with_suffix(".txt")
    if legacy.exists():
        message = (
            "tools/language_gaps.txt is obsolete: take the version of the base "
            "(when the base does not have the file, git rm tools/language_gaps.txt), "
            "then run python3 -I tools/check_language_functions.py --write; "
            "never join both sides"
        )
        raise ValueError(message)
    found: set[tuple[str, str]] = set()
    for file in sorted(path.iterdir()) if path.exists() else []:
        if file.suffix != ".txt" or file.stem not in LANGUAGES or not file.is_file():
            message = f"{file.name}: unknown language gap file"
            raise ValueError(message)
        found |= {
            (file.stem, name)
            for line in file.read_text(encoding="utf-8").splitlines()
            if line.strip() and not line.lstrip().startswith("#")
            for name in line.split()
        }
    return found


def write_gaps(path: Path, lost: set[tuple[str, str]], rows: list[Row]) -> None:
    """Write only changed language lists; an existing folder only loses gaps."""
    before = read_gaps(path)
    now = {
        (x, n) for x, n in lost if not any(x == r[0] and fnmatch(n, r[1]) for r in rows)
    }
    if path.exists():
        now &= before
    path.mkdir(parents=True, exist_ok=True)
    for language in sorted(LANGUAGES):
        old = {n for x, n in before if x == language}
        new = {n for x, n in now if x == language}
        file = path / f"{language}.txt"
        if not new:
            file.unlink(missing_ok=True)
        elif old != new:
            if file.exists():
                text = shrink_gap_lines(file.read_bytes().decode("utf-8"), new)
            else:
                groups: dict[str, list[str]] = {}
                for name in sorted(new):
                    groups.setdefault(name.split("_", 1)[0], []).append(name)
                text = GAP_HEADER + "".join(
                    line + "\n"
                    for line in sorted(" ".join(group) for group in groups.values())
                )
            file.write_bytes(text.encode("utf-8"))


def shrink_gap_lines(text: str, keep: set[str]) -> str:
    """Remove completed names while preserving every unaffected line byte for byte."""
    lines = []
    for line in text.splitlines(keepends=True):
        if not line.strip() or line.lstrip().startswith("#"):
            lines.append(line)
            continue
        names = line.split()
        remaining = [name for name in names if name in keep]
        if names == remaining:
            lines.append(line)
        elif remaining:
            ending = line[len(line.rstrip("\r\n")) :]
            lines.append(" ".join(remaining) + ending)
    return "".join(lines)


def self_test(all_names: list[str], have: dict[str, set[str]]) -> list[str]:
    """Take one function away from each language; the check must name it."""
    out = []
    for language, there in have.items():
        name = next((n for n in all_names if spellings(n) & there), None)
        if name is None:
            out.append(f"self-test: {language}: no function was found")
            continue
        lost = absent(all_names, {language: there - spellings(name)})
        if f"{language}: {name} is absent" not in check(lost, [], set()):
            out.append(
                f"self-test: {language}: the absent function {name} was not found"
            )
    return out


def gap_files_self_test() -> None:
    """Given temporary registers, verify independent files and strictly shrinking lists."""
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        path = root / "language_gaps"
        original = {("go", "alpha"), ("java", "alpha"), ("go", "beta")}
        write_gaps(path, original, [])
        assert read_gaps(path) == original
        assert sorted(p.name for p in path.iterdir()) == ["go.txt", "java.txt"]
        other = path / "java.txt"
        other.write_bytes(b"# preserve this comment\nalpha\n")
        before, stamp = other.read_bytes(), other.stat().st_mtime_ns
        lost = original - {("go", "alpha")}
        assert check(lost, [], original) == ["go: alpha is there: run --write"]
        write_gaps(path, lost | {("go", "new"), ("python", "new")}, [])
        assert read_gaps(path) == lost
        assert other.read_bytes() == before
        assert other.stat().st_mtime_ns == stamp
        assert (path / "go.txt").read_text() == GAP_HEADER + "beta\n"
        write_gaps(path, lost, [("go", "beta", "available by another name")])
        assert not (path / "go.txt").exists()
        write_gaps(path, original, [])
        assert read_gaps(path) == {("java", "alpha")}
        (path / "unknown.txt").write_text("alpha\n")
        gap_error_self_test(path, "unknown.txt")
        (path / "unknown.txt").unlink()
        (path / "go.md").write_text("alpha\n")
        gap_error_self_test(path, "go.md")
        (path / "go.md").unlink()
        legacy = root / "language_gaps.txt"
        legacy.write_text("alpha: go\n")
        gap_error_self_test(path, "git rm tools/language_gaps.txt")
        legacy.unlink()
        write_gaps(path, set(), [])
        assert not list(path.iterdir())
        merge_gaps_self_test(root / "merge")
        grouped_gaps_self_test(root / "grouped")


def grouped_gaps_self_test(path: Path) -> None:
    """Given grouped or single names, remove only completed names and preserve other lines."""
    original = {
        ("go", "alpha_one"),
        ("go", "alpha_two"),
        ("go", "beta_one"),
        ("go", "beta_two"),
        ("go", "gamma"),
        ("java", "alpha_one"),
    }
    write_gaps(path, original, [])
    assert (path / "go.txt").read_text() == (
        GAP_HEADER + "alpha_one alpha_two\nbeta_one beta_two\ngamma\n"
    )
    assert read_gaps(path) == original
    ordered = path / "ordered"
    write_gaps(ordered, {("go", n) for n in ("a_z", "a1_x", "a_a")}, [])
    assert (ordered / "go.txt").read_text() == GAP_HEADER + "a1_x\na_a a_z\n"
    ordered.joinpath("go.txt").unlink()
    ordered.rmdir()
    file = path / "go.txt"
    file.write_bytes(
        b"# retain this comment\r\nalpha_one alpha_two\r\n"
        b"beta_one  beta_two\r\ngamma\r\n"
    )
    other = path / "java.txt"
    before, stamp = other.read_bytes(), other.stat().st_mtime_ns
    lost = original - {("go", "alpha_one")}
    assert check(lost, [], read_gaps(path)) == ["go: alpha_one is there: run --write"]
    write_gaps(path, lost | {("go", "alpha_new")}, [])
    assert file.read_bytes() == (
        b"# retain this comment\r\nalpha_two\r\nbeta_one  beta_two\r\ngamma\r\n"
    )
    assert read_gaps(path) == lost
    assert check(lost | {("go", "alpha_new")}, [], read_gaps(path)) == [
        "go: alpha_new is absent"
    ]
    assert other.read_bytes() == before
    assert other.stat().st_mtime_ns == stamp
    write_gaps(path, lost - {("go", "alpha_two")}, [])
    assert file.read_bytes() == (
        b"# retain this comment\r\nbeta_one  beta_two\r\ngamma\r\n"
    )


def gap_error_self_test(path: Path, message: str) -> None:
    """Given an invalid register, both reading and writing must reject it."""
    for operation in (lambda: read_gaps(path), lambda: write_gaps(path, set(), [])):
        try:
            operation()
        except ValueError as error:
            actual = str(error)
        else:
            raise AssertionError(message)
        assert message in actual


def merge_gaps_self_test(root: Path) -> None:
    """Given two language edits, a real Git merge keeps both removals without conflicts."""
    git = shutil.which("git")
    if git is None:
        print("language gap merge self-test: skipped (git is absent)")
        return
    root.mkdir()
    env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
    env.update(
        {"GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull, "TEST_GIT": git}
    )

    def run(command: str, first: str = "", second: str = "") -> None:
        subprocess.run(
            [
                "/bin/sh",
                "-c",
                (
                    'set -- "$TEST_COMMAND"; '
                    'if [ -n "$TEST_FIRST" ]; then set -- "$@" "$TEST_FIRST"; fi; '
                    'if [ -n "$TEST_SECOND" ]; then set -- "$@" "$TEST_SECOND"; fi; '
                    'exec "$TEST_GIT" -c user.name=Test -c user.email=test@example.invalid '
                    '-c commit.gpgsign=false -c core.hooksPath=/dev/null "$@"'
                ),
            ],
            cwd=root,
            env=env
            | {"TEST_COMMAND": command}
            | {"TEST_FIRST": first}
            | {"TEST_SECOND": second},
            capture_output=True,
            text=True,
            check=True,
            timeout=10,
        )

    path = root / "tools/language_gaps"
    original = {
        (x, n) for x in ("go", "java") for n in ("alpha_one", "alpha_two", "beta")
    }
    write_gaps(path, original, [])
    run("init", "--initial-branch=case-one")
    run("add", ".")
    run("commit", "-m", "Initial test register")
    run("branch", "case-two")
    write_gaps(path, original - {("go", "alpha_one")}, [])
    run("commit", "-am", "Complete one language")
    run("checkout", "case-two")
    write_gaps(path, original - {("java", "alpha_one")}, [])
    run("commit", "-am", "Complete another language")
    run("merge", "--no-edit", "case-one")
    assert read_gaps(path) == {
        (x, n) for x in ("go", "java") for n in ("alpha_two", "beta")
    }


def exports(root: Path, library: str) -> list[str]:
    """Compare the names in the header with the names in the compiled library."""
    env = os.environ | {"LIBRARY": library}
    done = subprocess.run(
        ["/bin/sh", "-c", 'exec nm --dynamic --defined-only --format=posix "$LIBRARY"'],
        capture_output=True,
        text=True,
        check=True,
        env=env,
    )
    there = {x.split()[0] for x in done.stdout.splitlines() if x.startswith("rm_")}
    want = c_names(root)
    out = [f"{n} is in the header and not in the library" for n in sorted(want - there)]
    return out + [
        f"{n} is in the library and not in the header" for n in sorted(there - want)
    ]


def main() -> None:
    """Run the check that the arguments name."""
    all_names, rows, gap_file = functions(ROOT), exceptions(ROOT), ROOT / GAPS
    if not all_names:
        sys.exit("no function in capi/include/")
    have = {x: names(ROOT, x) for x in LANGUAGES if (ROOT / x).is_dir()}
    mode = sys.argv[1] if sys.argv[1:] else ""
    if mode == "--exports":
        errors = exports(ROOT, sys.argv[2])
    elif mode == "--self-test":
        gap_files_self_test()
        errors = self_test(all_names, have)
    else:
        lost = absent(all_names, have)
        try:
            if mode == "--write":
                write_gaps(gap_file, lost, rows)
            errors = check(lost, rows, read_gaps(gap_file))
        except ValueError as error:
            sys.exit(str(error))
    if errors:
        sys.exit("\n".join(errors))
    print(f"languages: good, {len(all_names)} functions, {len(have)} languages")


if __name__ == "__main__":
    main()
