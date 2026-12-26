#!/usr/bin/env python3
"""Check vendor/generated/num-core against its SNAPSHOT file (standard library only).

Each `file <sha256> <path>` line of SNAPSHOT names one file. The check fails for a missing,
extra, changed or linked file and names it. `--self-test` runs on copies below target/.
"""
import hashlib
import os
import shutil
import sys

DEFAULT = "vendor/generated/num-core"


def problems(folder):
    out = []
    snap = os.path.join(folder, "SNAPSHOT")
    if not os.path.isfile(snap) or os.path.islink(snap):
        return [f"{snap}: missing"]
    listed = {}
    with open(snap, encoding="utf-8") as f:
        for line in f:
            parts = line.rstrip("\n").split(" ", 2)
            if parts[0] == "file" and len(parts) == 3:
                listed[parts[2]] = parts[1]
    for path, digest in sorted(listed.items()):
        full = os.path.join(folder, path)
        if os.path.islink(full):
            out.append(f"{path}: is a link")
        elif not os.path.isfile(full):
            out.append(f"{path}: missing")
        else:
            with open(full, "rb") as g:
                if hashlib.sha256(g.read()).hexdigest() != digest:
                    out.append(f"{path}: changed")
    for root, dirs, files in os.walk(folder):
        for name in dirs + files:
            full = os.path.join(root, name)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if os.path.islink(full):
                out.append(f"{rel}: is a link")
            elif os.path.isfile(full) and rel != "SNAPSHOT" and rel not in listed:
                out.append(f"{rel}: extra")
    return out


def self_test(folder):
    base = os.path.join("target", "check_core_snapshot_selftest")
    if os.path.exists(base):
        shutil.rmtree(base)
    cases = {
        "changed": lambda d: open(os.path.join(d, "src/measured.rs"), "ab").write(b" "),
        "missing": lambda d: os.remove(os.path.join(d, "NOTICE")),
        "extra": lambda d: open(os.path.join(d, "extra.txt"), "w").write("x"),
        "link": lambda d: (os.remove(os.path.join(d, "NOTICE")), os.symlink("README.md", os.path.join(d, "NOTICE"))),
    }
    expect = {"changed": "src/measured.rs", "missing": "NOTICE", "extra": "extra.txt", "link": "NOTICE"}
    for name, change in cases.items():
        copy = os.path.join(base, name)
        shutil.copytree(folder, copy, symlinks=True)
        change(copy)
        found = problems(copy)
        if not any(p.startswith(expect[name] + ":") for p in found):
            print(f"self-test {name}: not caught: {found}")
            return 1
    shutil.rmtree(base)
    print("check_core_snapshot self-test: ok")
    return 0


def main(argv):
    args = [a for a in argv[1:] if a != "--self-test"]
    folder = args[0] if args else DEFAULT
    if "--self-test" in argv:
        return self_test(folder)
    found = problems(folder)
    for p in found:
        print(f"check_core_snapshot: {p}")
    if not found:
        print(f"check_core_snapshot: {folder} matches SNAPSHOT")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
