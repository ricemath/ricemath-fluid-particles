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
TAG_PREFIX = re.compile(r"startsWith\(\s*github\.ref_name\s*,\s*'npm-v'\s*\)")
TAG_CHECK = re.compile(r"GITHUB_REF_NAME.*npm-v")
VERSION_READ = re.compile(r"wasm/js/package\.json")


def split_jobs(lines):
    """Map job name to (start index, end index) of its block in `lines`."""
    jobs = {}
    in_jobs = False
    current = None
    for index, line in enumerate(lines):
        if TOP.match(line):
            in_jobs = line.startswith("jobs:")
            if current:
                jobs[current[0]] = (current[1], index)
                current = None
            continue
        if not in_jobs:
            continue
        match = JOB.match(line)
        if match:
            if current:
                jobs[current[0]] = (current[1], index)
            current = (match.group(1), index)
    if current:
        jobs[current[0]] = (current[1], len(lines))
    return jobs


def check_text(name: str, text: str) -> list[str]:
    """Return the problems found in one workflow file's text."""
    problems = []
    lines = text.splitlines()
    where = lambda number: f"{name}:{number}"  # noqa: E731

    tags = [(i + 1, l) for i, l in enumerate(lines) if re.search(r"^\s*tags:", l)]
    if not tags:
        problems.append(f"{name}: no tag trigger found")
    for number, line in tags:
        if not re.search(r"""tags:\s*\[\s*["']npm-v\*["']\s*\]""", line):
            problems.append(f"{where(number)}: tag pattern must be npm-v*")
    if not any(TAG_CHECK.search(l) and "npm-v" in l for l in lines):
        problems.append(f"{name}: tag/version check is missing (tag must be npm-v + version)")
    if not any(VERSION_READ.search(l) for l in lines):
        problems.append(f"{name}: tag/version check does not read wasm/js/package.json")

    jobs = split_jobs(lines)
    for index, line in enumerate(lines):
        number = index + 1
        match = USES.match(line)
        if match:
            ref, comment = match.group(1), match.group(2)
            if not ref.startswith("./") and not PIN.match(ref):
                problems.append(f"{where(number)}: action is not pinned by a 40-character sha: {ref}")
            elif not re.match(r"^\s*#\s*\S", comment):
                problems.append(f"{where(number)}: pinned action needs a version comment")
        if not PUBLISH.search(line) or "--dry-run" in line:
            continue
        job = next((n for n, (s, e) in jobs.items() if s <= index < e), None)
        if job is None:
            problems.append(f"{where(number)}: npm publish without --dry-run is outside any job")
            continue
        start, end = jobs[job]
        block = lines[start:end]
        condition = next((l for l in block if re.match(r"^    if:", l)), "")
        if not TAG_ONLY.search(condition):
            problems.append(
                f"{where(number)}: npm publish without --dry-run can run on workflow_dispatch "
                f"(job {job} must require github.ref_type == 'tag')"
            )
        if not any(re.match(r"^    environment:\s*npm\s*$", l) for l in block):
            problems.append(f"{where(number)}: publish in job {job} has no `environment: npm`")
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


def self_test() -> int:
    cases = {
        "good": (SAMPLE_GOOD, False),
        "dispatch publish": (
            SAMPLE_GOOD.replace(
                "      - if: github.event_name == 'workflow_dispatch'\n        run: npm publish --dry-run --access public",
                "      - run: npm publish --access public",
            ),
            True,
        ),
        "no environment": (SAMPLE_GOOD.replace("    environment: npm\n", ""), True),
        "bad tag pattern": (SAMPLE_GOOD.replace('tags: ["npm-v*"]', 'tags: ["v*"]'), True),
        "no tag check": (SAMPLE_GOOD.replace('test "${GITHUB_REF_NAME}" = "npm-v${v}"', "true"), True),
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
