"""Add the uncertainty overloads to wasm/js/fluid-particles.d.ts.

The plain signature of each function stays first. Each function that has a row in
wasm/src/propagate_table.rs gets a second overload that accepts numbers or { value, stdDev }
records and returns an uncertain result. The script is idempotent; `--check` compares only.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DTS = ROOT / "wasm/js/fluid-particles.d.ts"
TABLE = ROOT / "wasm/src/propagate_table.rs"
PLAIN = re.compile(r"^  (\w+)\((.*)\): number;$")
OVERLOAD = re.compile(r"^  \w+\(.*\): Uncertain;$")
TYPES = """/** A measured input: a nominal value and its standard deviation. */
export interface Measured {
  value: number;
  stdDev: number;
}
/** A near_limit warning that names the input whose interval reaches a limit or a corner. */
export interface UncertainWarning {
  kind: 'near_limit';
  input: string;
  position: number;
  message: string;
}
/** Result of an uncertain call: gradient follows the plain argument order. */
export interface Uncertain {
  value: number;
  stdDev: number;
  gradient: number[];
  warnings: UncertainWarning[];
  /** Outputs without a finite uncertainty, with a reason; a single-output call throws. */
  unavailable: Array<{ output: string; reason: string }>;
}

"""
PROPAGATE = (
    "  propagate(name: string, values: number[], stdDevs: number[], "
    "correlation?: number[][] | null): Uncertain;"
)


def camel(name: str) -> str:
    """Return the JavaScript member name of a snake_case function name."""
    return re.sub(r"_([a-z])", lambda m: m.group(1).upper(), name)


def render(text: str) -> str:
    """Rewrite the declaration text with the overloads."""
    supported = {
        camel(m.group(1))
        for line in TABLE.read_text(encoding="utf-8").splitlines()
        if (m := re.match(r"^    (\w+), rm_", line))
    }
    text = text.replace(TYPES, "")
    lines = [
        line for line in text.splitlines()
        if not OVERLOAD.match(line) and not line.startswith("  propagate(")
    ]
    out = []
    for line in lines:
        if line == "export interface Ratio {" or (
            line == "export interface Functions {" and "export interface Ratio {" not in text
        ):
            out.extend((TYPES.rstrip("\n"), ""))
        out.append(line)
        match = PLAIN.match(line)
        if match and match.group(1) in supported:
            params = match.group(2).replace(": number", ": number | Measured")
            out.append(f"  {match.group(1)}({params}): Uncertain;")
        if line.startswith("  call(name: string"):
            out.append(PROPAGATE)
    return "\n".join(out) + "\n"


def main() -> int:
    """Write the declarations, or with --check compare them."""
    text = render(DTS.read_text(encoding="utf-8"))
    if "--check" in sys.argv[1:]:
        if DTS.read_text(encoding="utf-8") != text:
            print(f"{DTS.relative_to(ROOT)} is not current; run tools/gen_wasm_dts.py")
            return 1
        return 0
    DTS.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
