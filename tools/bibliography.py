"""Bibliography register: python3 -I tools/bibliography.py --check | --write [--root DIR].

Standard library only. The register is docs/bibliography/works.toml (one table for each work),
docs/bibliography/functions.toml (one table for each public function) and the method sections in
docs/methods/<module>.md. docs/missing-citations.txt lists each function that is not complete;
docs/bibliography/first-gaps.txt holds the names at the start and only gets shorter.
--write makes works.bib, docs/pages/bibliography.md, the "# References" part of each rustdoc,
a "Sources" line in docs/pages/functions.md and one README line. --check prints each fault with
the name and what to write, and exits 1 when there is one.
"""

from __future__ import annotations

import argparse
import pathlib
import re
import sys
import tomllib
import unicodedata

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
READ_WORDS = {
    "direct": "read directly by the author of the entry",
    "via": "taken from another source that was read",
    "none": "not read; the text was not available",
}
PROOF_MARK = {"derived": "**Derivation.**", "definition": "**Definition.**"}
BEGIN, END = "<!-- bibliography:begin -->", "<!-- bibliography:end -->"
PUB_FN = re.compile(r"^(\s*)pub (?:const )?fn (\w+)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)(?:<[^>]*>)?\s*\{")


def load(path: pathlib.Path) -> dict:
    """Read a TOML file; a missing file is an empty table."""
    if not path.exists():
        return {}
    return tomllib.loads(path.read_text(encoding="utf-8"))


def read_list(path: pathlib.Path) -> dict[str, str]:
    """Read `name<TAB>reason` lines (the reason may be empty)."""
    out: dict[str, str] = {}
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.strip():
                name, _, reason = line.partition("\t")
                out[name.strip()] = reason.strip()
    return out


def ascii_text(text: str) -> str:
    """Return text with accents removed, for rustdoc."""
    plain = "".join(c for c in unicodedata.normalize("NFKD", text) if not unicodedata.combining(c))
    return re.sub(r"\b([A-Z]+[a-z]+[A-Z]\w*)", r"`\1`", plain)


def public_functions(root: pathlib.Path) -> dict[str, tuple[pathlib.Path, str]]:
    """Map each public function name (or Type::method) to its file and module name."""
    found: dict[str, tuple[pathlib.Path, str]] = {}
    for path in sorted((root / "src").rglob("*.rs")):
        owner = None
        for line in path.read_text(encoding="utf-8").splitlines():
            if not line.startswith(" ") and line.strip():
                owner = IMPL.match(line).group(1) if IMPL.match(line) else None
            m = PUB_FN.match(line)
            if m and not m.group(1):
                found[m.group(2)] = (path, path.stem)
            elif m and owner:
                found[f"{owner}::{m.group(2)}"] = (path, path.stem)
    return found


def slug(heading: str) -> str:
    """Make the anchor of a heading."""
    return re.sub(r"[^a-z0-9_-]", "", heading.strip().lower().replace(" ", "-"))


def sections(path: pathlib.Path) -> dict[str, str]:
    """Map the anchor of each `##` heading of a method file to the text of its section."""
    if not path.exists():
        return {}
    out: dict[str, str] = {}
    for part in re.split(r"^## ", path.read_text(encoding="utf-8"), flags=re.MULTILINE)[1:]:
        head, _, body = part.partition("\n")
        out[slug(head)] = body
    return out


def lookup(name: str, funcs: dict) -> dict | None:
    """Find the entry of a name; `Type::*` covers the plain accessors of a type."""
    if name in funcs:
        return funcs[name]
    if "::" in name:
        return funcs.get(name.partition("::")[0] + "::*")
    return None


class Register:
    """The register of one tree: works, functions, gap lists and method sections."""

    def __init__(self, root: pathlib.Path) -> None:
        """Read every file of the register under root."""
        self.root = root
        self.works = load(root / "docs/bibliography/works.toml")
        self.funcs = load(root / "docs/bibliography/functions.toml")
        self.gaps = read_list(root / "docs/missing-citations.txt")
        self.first = read_list(root / "docs/bibliography/first-gaps.txt")
        self.public = public_functions(root)

    def method_text(self, entry: dict) -> str | None:
        """Return the method section of an entry, or None when it is missing."""
        file, _, head = entry.get("method", "").partition("#")
        if not file or not head:
            return None
        return sections(self.root / file).get(head)

    def complete(self, name: str, seen: tuple = ()) -> bool:
        """Say whether a function is complete (the rules of docs/bibliography/README.md)."""
        entry = lookup(name, self.funcs)
        if entry is None or name in seen:
            return False
        kind = entry.get("kind")
        if kind == "same-as":
            return self.complete(entry.get("of", ""), (*seen, name))
        text = self.method_text(entry)
        if kind in PROOF_MARK:
            return text is not None and PROOF_MARK[kind] in text
        return any(
            r.get("read") in ("direct", "via") and r.get("locator", "missing") != "missing"
            for r in entry.get("refs", [])
        )

    def faults(self) -> list[str]:
        """Return every fault of the register, each with the name and what to write."""
        names = set(self.public)
        out = self.list_faults(names)
        for name, entry in self.funcs.items():
            out += self.entry_faults(name, entry, names)
        for key, work in self.works.items():
            if work.get("kind") not in WORK_KINDS:
                out.append(f"work {key}: kind must be one of {sorted(WORK_KINDS)}")
            out += [
                f"work {key}: write `{f}`"
                for f in ("authors", "title", "year", "checked")
                if f not in work
            ]
        return out + self.spec_faults()

    def list_faults(self, names: set) -> list[str]:
        """Return the faults of the entries against the gap lists and src/."""
        out: list[str] = []
        for name in sorted(names):
            entry = lookup(name, self.funcs)
            done = entry is not None and self.complete(name)
            if entry is None and name not in self.gaps:
                out.append(f"{name}: no entry; add a table to functions.toml or a gap line")
            elif done and name in self.gaps:
                out.append(f"{name}: is complete but is in missing-citations.txt; remove the line")
            elif entry is not None and not done and name not in self.gaps:
                out.append(f"{name}: is not complete; add `{name}<TAB>reason` to the gap list")
        for name in self.gaps:
            if name not in self.first:
                out.append(f"{name}: is in missing-citations.txt but not in first-gaps.txt")
            if name not in names:
                out.append(f"{name}: is in missing-citations.txt but does not exist in src/")
        out += [
            f"{n}: is in first-gaps.txt but does not exist in src/"
            for n in self.first
            if n not in names
        ]
        return out

    def entry_faults(self, name: str, entry: dict, names: set) -> list[str]:
        """Return the faults of one functions.toml table."""
        out = []
        covered = name.endswith("::*") or name in names
        if not covered:
            out.append(f"{name}: does not exist in src/; remove the table")
        kind = entry.get("kind")
        if kind not in KINDS:
            out.append(f"{name}: kind must be one of {sorted(KINDS)}")
        if kind == "same-as":
            if entry.get("refs"):
                out.append(f"{name}: a same-as entry has no refs")
            if entry.get("of") not in self.funcs:
                out.append(f"{name}: `of` must name a function with an entry")
        else:
            text = self.method_text(entry)
            if text is None:
                out.append(
                    f"{name}: method must be docs/methods/<module>.md#<heading> with that heading"
                )
            elif kind in PROOF_MARK and PROOF_MARK[kind] not in text:
                out.append(f"{name}: write {PROOF_MARK[kind]} in the method section")
        for ref in entry.get("refs", []):
            out += self.ref_faults(name, ref)
        return out

    def ref_faults(self, name: str, ref: dict) -> list[str]:
        """Return the faults of one ref of a function."""
        out = []
        if ref.get("work") not in self.works:
            out.append(
                f"{name}: ref names the work {ref.get('work')!r}, which is not in works.toml"
            )
        if ref.get("read") not in READS:
            out.append(f"{name}: read must be direct, via or none")
        if ref.get("role") not in ROLES:
            out.append(f"{name}: role must be one of {sorted(ROLES)}")
        if ref.get("read") == "via" and ref.get("via") not in self.works:
            out.append(f"{name}: read via needs `via` = the key of the work that was read")
        if ref.get("read") in ("direct", "via") and ref.get("locator", "missing") in (
            "",
            "missing",
        ):
            out.append(f"{name}: a direct or via ref needs a locator that was read")
        return out

    def best_read(self, key: str) -> str:
        """Return the strongest read state of a work in the register."""
        reads = {
            r.get("read")
            for e in self.funcs.values()
            for r in e.get("refs", [])
            if r.get("work") == key
        }
        return "direct" if "direct" in reads else "via" if "via" in reads else "none"

    def spec_faults(self) -> list[str]:
        """Check the `work:` lines of the spec citations against the register."""
        out = []
        for path in sorted((self.root / "spec").glob("*.yaml")):
            text = path.read_text(encoding="utf-8")
            for m in re.finditer(
                r"^\s+work:\s*(\S+)\s*\n(?:\s+locator:.*\n)?\s+read:\s*(\S+)", text, re.MULTILINE
            ):
                key, read = m.group(1), m.group(2)
                if key not in self.works:
                    out.append(
                        f"{path.name}: citation names the work {key!r}, which is not in works.toml"
                    )
                elif read != "none" and self.best_read(key) == "none":
                    out.append(f"{path.name}: read {read} for {key}, but the register says none")
        return out

    # ---- generated text ----

    def cite(self, key: str) -> str:
        """Return a plain citation of a work."""
        w = self.works[key]
        authors = "; ".join(w["authors"])
        place = w.get("container", w.get("publisher", ""))
        if "volume" in w:
            place += f" {w['volume']}" + (f"({w['issue']})" if "issue" in w else "")
        if "pages" in w:
            place += f", {w['pages']}"
        tail = f". {place}" if place else ""
        return f"{authors} ({w['year']}), {w['title']}{tail}"

    def bib(self) -> str:
        """Return works.bib."""
        kinds = {"paper": "article", "book": "book", "report": "techreport", "web": "misc"}
        out = []
        for key in sorted(self.works):
            w = self.works[key]
            lines = [f"@{kinds.get(w['kind'], 'misc')}{{{key},"]
            lines.append("  author = {" + " and ".join(w["authors"]) + "},")
            lines.append("  title = {" + w["title"] + "},")
            lines.append(f"  year = {{{w['year']}}},")
            for src, dst in (
                ("container", "journal"),
                ("volume", "volume"),
                ("issue", "number"),
                ("pages", "pages"),
                ("publisher", "publisher"),
                ("doi", "doi"),
                ("url", "url"),
            ):
                if src in w:
                    lines.append(f"  {dst} = {{{w[src]}}},")
            out.append("\n".join(lines) + "\n}\n")
        return "\n".join(out)

    def users(self, key: str) -> list[str]:
        """Return the names of the functions with a ref to the work."""
        return sorted(
            n for n, e in self.funcs.items() if any(r.get("work") == key for r in e.get("refs", []))
        )

    def counts(self) -> tuple[int, int, int]:
        """Return the number of public functions, complete ones and gaps."""
        total = len(self.public)
        gaps = sum(1 for n in self.public if n in self.gaps)
        return total, total - gaps, gaps

    def page(self) -> str:
        """Return docs/pages/bibliography.md."""
        total, done, gaps = self.counts()
        out = [
            "# Bibliography",
            "",
            "Each work that a public function cites, its functions and whether it was read.",
            f"{done} of {total} public functions have a complete source record;",
            f"{gaps} are in the gap list (docs/missing-citations.txt).",
            "",
        ]
        for key in sorted(self.works):
            w = self.works[key]
            out += [
                f"## {key}",
                "",
                self.cite(key) + ("." if not self.cite(key).endswith(".") else ""),
            ]
            if "doi" in w:
                out.append(f"DOI: {w['doi']}")
            out.append(f"Publication data checked: {w['checked']}.")
            out.append(f"Read state: {READ_WORDS[self.best_read(key)]}.")
            users = self.users(key)
            out += [
                "Used by: " + (", ".join(f"`{u}`" for u in users) if users else "no function yet"),
                "",
            ]
        return "\n".join(out)

    def doc_block(self, name: str, indent: str) -> list[str]:
        """Return the rustdoc lines `# References` of a function."""
        entry = lookup(name, self.funcs)
        lines = ["# References", ""]
        method = entry.get("method")
        if entry["kind"] == "same-as":
            lines.append(f"Same method as `{entry['of']}`; its sources are listed there.")
        else:
            if method:
                lines.append(f"Method: `{method.split('#')[0]}`, section `{method.split('#')[1]}`.")
            if entry.get("refs"):
                lines.append("")
            for ref in entry.get("refs", []):
                read = READ_WORDS[ref["read"]]
                lines.append(
                    f"- {ascii_text(self.cite(ref['work']))}. Role: {ref['role']}. "
                    f"Locator: {ref.get('locator', 'missing')}. Read: {read}."
                )
            if entry["kind"] in PROOF_MARK:
                lines += ["", f"The {entry['kind']} is written out in the method section."]
        if name in self.gaps:
            lines += ["", f"Gap: {self.gaps[name]}."]
        return [f"{indent}/// {x}".rstrip() for x in lines]

    def rust_files(self) -> dict[pathlib.Path, str]:
        """Return each source file whose doc comments carry `# References`."""
        out: dict[pathlib.Path, str] = {}
        wanted: dict[pathlib.Path, list[str]] = {}
        for name, (path, _) in self.public.items():
            if lookup(name, self.funcs) is not None:
                wanted.setdefault(path, []).append(name)
        for path, names in wanted.items():
            lines = path.read_text(encoding="utf-8").split("\n")
            for name in names:
                lines = self.patch(lines, name)
            out[path] = "\n".join(lines)
        return out

    def patch(self, lines: list[str], name: str) -> list[str]:
        """Set the `# References` part in the doc comment of one function."""
        base = name.rpartition("::")[2]
        at = next(
            i for i, ln in enumerate(lines) if re.match(rf"^\s*pub (?:const )?fn {base}\b", ln)
        )
        indent = re.match(r"\s*", lines[at]).group(0)
        top = at
        while top > 0 and lines[top - 1].strip().startswith("#["):
            top -= 1
        start = top
        while start > 0 and lines[start - 1].strip().startswith("///"):
            start -= 1
        doc = lines[start:top]
        for i, ln in enumerate(doc):
            if ln.strip() == "/// # References":
                doc = doc[:i]
                while doc and doc[-1].strip() == "///":
                    doc.pop()
                break
        if doc:
            doc.append(f"{indent}///")
        return lines[:start] + doc + self.doc_block(name, indent) + lines[top:]

    def functions_page(self, text: str) -> str:
        """Put a Sources line in each ### section of functions.md that has an entry."""
        parts = re.split(r"^(### .*\n)", text, flags=re.MULTILINE)
        for i in range(1, len(parts), 2):
            name = parts[i].replace("`", "").split()[1] if len(parts[i].split()) > 1 else ""
            entry = lookup(name, self.funcs)
            body = re.sub(r"^\*\*Sources:\*\*.*\n\n", "", parts[i + 1], flags=re.MULTILINE)
            if entry is None:
                parts[i + 1] = body
                continue
            line = "**Sources:** " + self.sources_line(name, entry) + "\n"
            m = re.search(r"^\*\*Method:\*\*.*\n", body, flags=re.MULTILINE)
            if m:
                body = body[: m.end()] + "\n" + line + body[m.end() :]
            parts[i + 1] = body
        return "".join(parts)

    def sources_line(self, name: str, entry: dict) -> str:
        """Return the plain-words Sources line of a function."""
        if entry["kind"] == "same-as":
            return f"the same as `{entry['of']}`."
        if name in self.gaps:
            head = (
                "; ".join(self.cite(r["work"]) for r in entry.get("refs", []))
                or "no source is named yet"
            )
            return f"{head}. Gap: {self.gaps[name]}. Method: {entry.get('method', '')}."
        if entry["kind"] in PROOF_MARK:
            return f"written out in {entry['method']} ({entry['kind']} in this repository)."
        return "; ".join(self.cite(r["work"]) for r in entry.get("refs", [])) + "."

    def readme(self, text: str) -> str:
        """Set the README line with the true counts."""
        total, done, gaps = self.counts()
        line = (
            f"Sources: {done} of {total} public functions have a complete source record and "
            f"{gaps} are listed as gaps. See the [bibliography](docs/pages/bibliography.md)."
        )
        block = f"{BEGIN}\n{line}\n{END}\n\n"
        if BEGIN in text:
            return re.sub(
                re.escape(BEGIN) + r".*?" + re.escape(END) + r"\n\n",
                lambda _: block,
                text,
                flags=re.DOTALL,
            )
        return text.replace("## Functions\n", block + "## Functions\n", 1)

    def outputs(self) -> dict[pathlib.Path, str]:
        """Return every generated file with its text."""
        r = self.root
        out = {
            r / "docs/bibliography/works.bib": self.bib(),
            r / "docs/pages/bibliography.md": self.page() + "\n",
        }
        out.update(self.rust_files())
        page = r / "docs/pages/functions.md"
        if page.exists():
            out[page] = self.functions_page(page.read_text(encoding="utf-8"))
        readme = r / "README.md"
        if readme.exists():
            out[readme] = self.readme(readme.read_text(encoding="utf-8"))
        return out


def main(argv: list[str]) -> int:
    """Run --check or --write."""
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", default=str(pathlib.Path(__file__).resolve().parent.parent))
    mode = ap.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--write", action="store_true")
    args = ap.parse_args(argv)
    reg = Register(pathlib.Path(args.root))
    faults = reg.faults()
    if args.write:
        if faults:
            print("\n".join("bibliography: " + f for f in faults), file=sys.stderr)
            return 1
        for path, text in reg.outputs().items():
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
        return 0
    for path, text in reg.outputs().items():
        if not path.exists() or path.read_text(encoding="utf-8") != text:
            faults.append(
                f"{path.relative_to(reg.root)}: differs from what --write gives; run --write"
            )
    if faults:
        print("\n".join("bibliography: " + f for f in faults), file=sys.stderr)
        return 1
    total, done, gaps = reg.counts()
    print(f"bibliography: {total} public functions, {done} complete, {gaps} in the gap list")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
