# Bibliography register

This folder says where the method of each public function comes from. The website and the crate docs read it.

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`, and when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`. `checked` says where the publication data were checked and the date, or `no`. It proves the publication data, not that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain accessors of a type. Keys: `kind`; `method` = `docs/methods/<module>.md#<heading>`; `refs` = list of `{work, locator, read, via, role}`; `note`.
  - `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also.
  - `kind` is published, textbook, derived, definition, algorithm, constants or same-as. A same-as entry (a bulk, `_u`, `_into`, `_propagate` or typed form) has `of` = the plain function and no refs.
- `docs/methods/<module>.md`: one `##` section for each function that is not same-as: what it calculates, the equation, the steps that the code really does, the valid range and errors, and the source or derivation. A `definition` entry needs the paragraph `**Definition.**` in its section; a `derived` entry needs `**Derivation.**` with a full derivation from stated starting equations.
- `docs/missing-citations.txt`: `name<TAB>reason` for each function that is not complete. `first-gaps.txt` holds the names at the start; it only gets shorter.

A function is complete when it is: definition or derived, with the definition or a full derivation in its section; or another kind with one ref that has a locator and `read` direct or via; or same-as a complete function. Fitted coefficients cannot be derived. A work that nobody read has `read = "none"` and `locator = "missing"`.

Never write a reference, page or equation number that you did not read. Use only sources that the owner decision in AGENTS.md (section 1) allows.

Commands: `python3 -I tools/bibliography.py --write` makes `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, a Sources line in `docs/pages/functions.md` and one README line. `--check` (in the gate) fails with the name and what to write. Do not edit a generated file by hand.
