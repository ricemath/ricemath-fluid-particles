"""One-off: the public docs moved to the wrappers, so strip them from the private submodules."""

import re

for path in ("src/drag_shape/uncertain_part.rs", "src/transient/uncertain_part.rs"):
    lines = open(path, encoding="utf-8").read().split("\n")
    out = []
    for line in lines:
        if line.startswith("//!"):
            out.append(line)
            continue
        if re.match(r"^\s*(///|#\[doc)", line):
            continue
        line = re.sub(r"^(\s*)pub fn ", r"\1pub(super) fn ", line)
        out.append(line)
    open(path, "w", encoding="utf-8").write("\n".join(out))
