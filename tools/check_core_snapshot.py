"""Check vendor/generated/num-core against its SNAPSHOT file (standard library only).

Each `file <sha256> <path>` line of SNAPSHOT names one file. The check fails for a missing,
extra, changed or linked file and names it. `--self-test` runs on copies below target/.
"""

import hashlib
import shutil
import sys
from pathlib import Path

DEFAULT = "vendor/generated/num-core"


def read_listed(snap: Path) -> dict[str, str]:
    """Return the path to digest map of the `file` lines."""
    listed = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if parts[0] == "file" and len(parts) == 3:
            listed[parts[2]] = parts[1]
    return listed


def check_listed(folder: Path, listed: dict[str, str]) -> list[str]:
    """Report each listed file that is a link, missing or changed."""
    out = []
    for name, digest in sorted(listed.items()):
        full = folder / name
        if full.is_symlink():
            out.append(f"{name}: is a link")
        elif not full.is_file():
            out.append(f"{name}: missing")
        elif hashlib.sha256(full.read_bytes()).hexdigest() != digest:
            out.append(f"{name}: changed")
    return out


def check_extra(folder: Path, listed: dict[str, str]) -> list[str]:
    """Report each file or link below the folder that SNAPSHOT does not list."""
    out = []
    for full in sorted(folder.rglob("*")):
        name = full.relative_to(folder).as_posix()
        if full.is_symlink():
            out.append(f"{name}: is a link")
        elif full.is_file() and name != "SNAPSHOT" and name not in listed:
            out.append(f"{name}: extra")
    return out


def problems(folder: Path) -> list[str]:
    """Return every difference between the folder and its SNAPSHOT."""
    snap = folder / "SNAPSHOT"
    if not snap.is_file() or snap.is_symlink():
        return [f"{snap}: missing"]
    listed = read_listed(snap)
    return check_listed(folder, listed) + check_extra(folder, listed)


def damage(kind: str, copy: Path) -> str:
    """Damage a copy in one way and return the path that the check must name."""
    if kind == "changed":
        with (copy / "src/measured.rs").open("ab") as f:
            f.write(b" ")
        return "src/measured.rs"
    if kind == "missing":
        (copy / "NOTICE").unlink()
        return "NOTICE"
    if kind == "extra":
        (copy / "extra.txt").write_text("x", encoding="utf-8")
        return "extra.txt"
    (copy / "NOTICE").unlink()
    (copy / "NOTICE").symlink_to("README.md")
    return "NOTICE"


def self_test(folder: Path) -> int:
    """Make damaged copies below target/ and expect the check to name each one."""
    base = Path("target") / "check_core_snapshot_selftest"
    if base.exists():
        shutil.rmtree(base)
    for kind in ("changed", "missing", "extra", "link"):
        copy = base / kind
        shutil.copytree(folder, copy, symlinks=True)
        named = damage(kind, copy)
        found = problems(copy)
        if not any(p.startswith(named + ":") for p in found):
            print(f"self-test {kind}: not caught: {found}")
            return 1
    shutil.rmtree(base)
    print("check_core_snapshot self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the check or the self-test."""
    args = [a for a in argv[1:] if a != "--self-test"]
    folder = Path(args[0] if args else DEFAULT)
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
