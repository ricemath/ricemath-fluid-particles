"""Check .github/workflows/npm.yml (standard library only, offline).

Fails, with the file and line, when:
  - an `npm publish` step without `--dry-run` can run on workflow_dispatch
    (its job does not require github.ref_type == 'tag');
  - the job that publishes has no `environment: npm`;
  - the tag pattern is not `npm-v*`;
  - the tag/version check (tag == npm-v + wasm/js/package.json version) is missing;
  - an action is not pinned by a 40-character commit sha with a version comment.

Usage (run through gate.sh as `python3 -I tools/check_npm_workflow.py FILE`):
  check_npm_workflow.py FILE        check one workflow file
  check_npm_workflow.py --self-test run the built-in cases
"""

import argparse
import pathlib
import re
import sys
import tempfile

JOB = re.compile(r"^  ([A-Za-z][\w-]*):\s*$")
TOP = re.compile(r"^[A-Za-z]")
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)(.*)$")
PIN = re.compile(r"^[^@\s]+@[0-9a-f]{40}$")
PUBLISH = re.compile(r"\bnpm publish\b")
TAG_ONLY = re.compile(r"github\.ref_type\s*==\s*'tag'")
TAG_CHECK = re.compile(r"GITHUB_REF_NAME.*npm-v")
TAG_LINE = re.compile(r"""tags:\s*\[\s*["']npm-v\*["']\s*\]""")
VERSION_READ = re.compile(r"wasm/js/package\.json")


def split_jobs(lines: list[str]) -> dict[str, tuple[int, int]]:
    """Map each job name to the (first, end) line index of its block."""
    starts: list[tuple[str, int]] = []
    in_jobs = False
    for index, line in enumerate(lines):
        if TOP.match(line):
            in_jobs = line.startswith("jobs:")
            continue
        match = JOB.match(line) if in_jobs else None
        if match:
            starts.append((match.group(1), index))
    jobs: dict[str, tuple[int, int]] = {}
    for position, (name, start) in enumerate(starts):
        end = starts[position + 1][1] if position + 1 < len(starts) else len(lines)
        jobs[name] = (start, end)
    return jobs


def check_pins(name: str, number: int, line: str) -> list[str]:
    """Return a problem when the action on this line is not pinned."""
    match = USES.match(line)
    if not match:
        return []
    ref, comment = match.group(1), match.group(2)
    if ref.startswith("./"):
        return []
    if not PIN.match(ref):
        return [f"{name}:{number}: action is not pinned by a 40-character sha: {ref}"]
    if not re.match(r"^\s*#\s*\S", comment):
        return [f"{name}:{number}: pinned action needs a version comment"]
    return []


def check_publish(name: str, number: int, job: str, block: list[str]) -> list[str]:
    """Return problems with one job that runs `npm publish` without --dry-run."""
    problems = []
    condition = next((ln for ln in block if re.match(r"^    if:", ln)), "")
    if not TAG_ONLY.search(condition):
        problems.append(
            f"{name}:{number}: npm publish without --dry-run can run on "
            f"workflow_dispatch (job {job} must require github.ref_type == 'tag')"
        )
    if not any(re.match(r"^    environment:\s*npm\s*$", ln) for ln in block):
        problems.append(
            f"{name}:{number}: publish in job {job} has no `environment: npm`"
        )
    return problems


def check_text(name: str, text: str) -> list[str]:
    """Return the problems found in one workflow file's text."""
    problems: list[str] = []
    lines = text.splitlines()
    tag_lines = [(i + 1, ln) for i, ln in enumerate(lines) if "tags:" in ln]
    if not tag_lines:
        problems.append(f"{name}: no tag trigger found")
    for number, line in tag_lines:
        if not TAG_LINE.search(line):
            problems.append(f"{name}:{number}: tag pattern must be npm-v*")
    if not any(TAG_CHECK.search(ln) for ln in lines):
        problems.append(f"{name}: tag/version check is missing (npm-v + version)")
    if not any(VERSION_READ.search(ln) for ln in lines):
        problems.append(f"{name}: tag/version check must read wasm/js/package.json")

    jobs = split_jobs(lines)
    for index, line in enumerate(lines):
        number = index + 1
        problems.extend(check_pins(name, number, line))
        if not PUBLISH.search(line) or "--dry-run" in line:
            continue
        owner = [j for j, (s, e) in jobs.items() if s <= index < e]
        if not owner:
            problems.append(f"{name}:{number}: npm publish is outside any job")
            continue
        start, end = jobs[owner[0]]
        problems.extend(
            check_publish(name, number, owner[0], lines[start:end])
        )
    return problems


SAMPLE_GOOD = """name: npm
on:
  push:
    tags: ["npm-v*"]
  workflow_dispatch:
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - if: github.ref_type == 'tag'
        run: |
          v="$(node -p "require('./wasm/js/package.json').version")"
          test "${GITHUB_REF_NAME}" = "npm-v${v}"
      - if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
  publish:
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    needs: build
    runs-on: ubuntu-24.04
    environment: npm
    steps:
      - run: npm publish --provenance --access public
"""

DRY_RUN_STEP = (
    "      - if: github.event_name == 'workflow_dispatch'\n"
    "        run: npm publish --dry-run --access public"
)
REAL_PUBLISH_STEP = "      - run: npm publish --access public"


def self_test() -> int:
    """Run the built-in cases; return 0 when every case gives its answer."""
    cases = {
        "good": (SAMPLE_GOOD, False),
        "dispatch publish": (
            SAMPLE_GOOD.replace(DRY_RUN_STEP, REAL_PUBLISH_STEP),
            True,
        ),
        "no environment": (SAMPLE_GOOD.replace("    environment: npm\n", ""), True),
        "bad tag pattern": (SAMPLE_GOOD.replace('tags: ["npm-v*"]', 'tags: ["v*"]'), True),
        "no tag check": (
            SAMPLE_GOOD.replace('test "${GITHUB_REF_NAME}" = "npm-v${v}"', "true"),
            True,
        ),
        "unpinned action": (
            SAMPLE_GOOD.replace("@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2", "@v4"),
            True,
        ),
    }
    failed = 0
    with tempfile.TemporaryDirectory() as tmp:
        for label, (text, bad) in cases.items():
            path = pathlib.Path(tmp) / "npm.yml"
            path.write_text(text, encoding="utf-8")
            problems = check_text(str(path), text)
            if bool(problems) != bad:
                print(f"self-test FAILED: {label}: {problems}", file=sys.stderr)
                failed += 1
            elif bad:
                print(f"self-test ok: {label} rejected: {problems[0]}")
    if failed:
        return 1
    print("self-test ok")
    return 0


def main() -> int:
    """Check the workflow file named on the command line, or run the self-test."""
    parser = argparse.ArgumentParser()
    parser.add_argument("file", nargs="?")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if not args.file:
        parser.error("a workflow file is required")
    path = pathlib.Path(args.file)
    text = path.read_text(encoding="utf-8")
    problems = check_text(str(path), text)
    for problem in problems:
        print(f"check_npm_workflow: ERROR: {problem}", file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
