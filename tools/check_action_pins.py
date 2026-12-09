#!/usr/bin/env python3
"""Check GitHub Actions pins in .github/workflows (standard library only, offline).

Fails when a workflow pins pypa/gh-action-pypi-publish to the commit that does not exist
(aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b), or when a `uses: owner/repo@<ref>` line has a
ref that is not 40 lowercase hex characters. No network is used.

Usage:
  check_action_pins.py [--root DIR]   check every workflow under DIR (default: repository root)
  check_action_pins.py --self-test    run the built-in cases
"""

import argparse
import pathlib
import re
import sys
import tempfile

BAD_PUBLISH_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*([^\s#]+)")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")


def check_text(name, text):
    """Return a list of problem strings for one workflow file's text."""
    problems = []
    for number, line in enumerate(text.splitlines(), 1):
        match = USES.match(line)
        if not match:
            continue
        target = match.group(1)
        if target.startswith("./") or target.startswith("docker://") or "@" not in target:
            continue
        action, ref = target.rsplit("@", 1)
        if action == "pypa/gh-action-pypi-publish" and ref == BAD_PUBLISH_PIN:
            problems.append(f"{name}:{number}: pypa/gh-action-pypi-publish pins {BAD_PUBLISH_PIN}, which does not exist; use 7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3")
        elif not FULL_SHA.match(ref):
            problems.append(f"{name}:{number}: {action} is pinned to '{ref}', which is not a 40-character lowercase hex commit sha")
    return problems


def check_root(root):
    problems = []
    files = sorted(pathlib.Path(root, ".github", "workflows").glob("*.yml"))
    for path in files:
        problems.extend(check_text(str(path), path.read_text(encoding="utf-8")))
    return problems


def self_test():
    good = (
        "jobs:\n  publish:\n    steps:\n"
        "      - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
        "      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2\n"
        "      - uses: ./local-action\n"
    )
    bad_pin = good.replace("7245906fb61fa33a13554f9d5fb856fe61758086", BAD_PUBLISH_PIN)
    short_sha = good.replace("11bd71901bbe5b1630ceea73d27597364c9af683", "11bd719")
    cases = [
        ("correct file", good, 0),
        ("bad publish pin", bad_pin, 1),
        ("short sha", short_sha, 1),
    ]
    failed = False
    with tempfile.TemporaryDirectory() as tmp:
        for label, text, expected in cases:
            wf = pathlib.Path(tmp, label.replace(" ", "_"), ".github", "workflows")
            wf.mkdir(parents=True)
            (wf / "case.yml").write_text(text, encoding="utf-8")
            found = check_root(pathlib.Path(tmp, label.replace(" ", "_")))
            if len(found) != expected:
                print(f"self-test FAILED: {label}: expected {expected} problem(s), got {found}")
                failed = True
    if failed:
        return 1
    print("self-test ok: correct file passes; bad publish pin and short sha fail")
    return 0


def main(argv):
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", default=str(pathlib.Path(__file__).resolve().parent.parent))
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    problems = check_root(args.root)
    for problem in problems:
        print(f"check_action_pins: {problem}", file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
