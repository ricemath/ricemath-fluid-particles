Inspect the existing documentation row and its changed-line budget.
Keep precision, admissibility, and example coverage while reducing duplicated text.
Run focused Rust tests and tools/gate.sh after the reduction.
Found repeated per-function precision paragraphs as the main budget cost; shorten them while retaining explicit policy and all doctests.
Shortened precision documentation and merged constant auditing into the existing source traversal. Doctests pass; corrected the audit to exclude the nonnumeric VERSION constant.
