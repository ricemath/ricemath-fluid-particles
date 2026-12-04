# Guidance for Claude in this repository

Read [AGENTS.md](AGENTS.md) first. It holds the source denylist, the fixture rule, the one-file-set-per-row
rule, the citation rule and lint standard v1. They apply to every task here and override convenience.

Short form: never type a fixture value; never read Numerical Recipes, GSL or other GPL/LGPL code; do not
read `fluids` source or write `fluids` code from memory; a function row edits only its own module, test
and spec files; put a new file in a folder, never in the repository root; never write a citation locator
you did not read; no `allow` lint attribute, no weaker `tools/lint/`; do not publish or push; keep
`tools/gate.sh` green (`GATE GREEN`).
