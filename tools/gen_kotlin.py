"""Generate the Kotlin package files from the Java sources and the page tables of kotlin/README.md.

The Kotlin package is a thin layer over the Java classes. This tool reads the public methods of
`FluidParticles.java` and `Propagation.java`, and writes:

- `Types.kt` and `Functions.kt` in `kotlin/src/main/kotlin/com/ricemath/fluidparticles/kotlin/`;
- `kotlin/not-in-this-package.tsv`: each C function that the Java package does not have;
- the function table and the function sections of `kotlin/README.md`, between marker comments.

Use `--check` to compare the files without writing them. Standard library only.
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from gen_java_propagate import camel

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/fluidparticles"
HEADERS = (
    ROOT / "capi/include/ricemath_fluidparticles.h",
    ROOT / "capi/include/ricemath_fluid_particles_uncertain.h",
)
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/fluidparticles/kotlin"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
PAGE = ROOT / "kotlin/README.md"
JAVA_PAGE = ROOT / "java/README.md"
PACKAGE = "package com.ricemath.fluidparticles.kotlin"
BANNER = "// DO NOT EDIT: written by python3 -I tools/gen_kotlin.py from the Java sources."
TABLE_MARK = ("<!-- function-table:begin -->", "<!-- function-table:end -->")
SECTION_MARK = ("<!-- function-sections:begin -->", "<!-- function-sections:end -->")
HEADER_FN = re.compile(r"(?m)^(?:int32_t\s+|const char \*)rm_fluidparticles_(\w+)\(")
METHOD = re.compile(
    r"/\*\*((?:(?!\*/).)*)\*/(?:\s*//[^\n]*|\s*@\w+(?:\([^)]*\))?)*"
    r"\s*public static (\S+) (\w+)\(([^)]*)\) \{",
    re.DOTALL,
)
PROPAGATE = re.compile(
    r"public static MeasuredResult (\w+)Propagate\([^)]*\)\s*\{\s*return Native\.propagate"
    r'\("(\w+)", new String\[\] \{([^}]*)\}',
    re.DOTALL,
)
HARD_KEYWORDS = {
    "as", "break", "class", "continue", "do", "else", "false", "for", "fun", "if", "in",
    "interface", "is", "null", "object", "package", "return", "super", "this", "throw",
    "true", "try", "typealias", "typeof", "val", "var", "when", "while",
}  # fmt: skip
DEFAULTS = {("dragCoefficient", "sphericity"), ("settlingVelocity", "sphericity")}
SCALAR_TYPES = {
    "int": "Int", "double": "Double", "float": "Float",
    "double[]": "DoubleArray", "float[]": "FloatArray",
}
RESULTS = {
    "double": "Double",
    "float": "Float",
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "String": "String",
    "MeasuredResult": "UncertainResult",
    "FluidParticlesException.Kind": "ErrorKind",
}
BATCH = (
    "batch_kernel",
    "stokes_drag_coefficient_batch",
    "oseen_drag_coefficient_batch",
    "rouse_drag_coefficient_batch",
)
NOT_JAVA = "the Java package has no method for this function"
REASONS = {
    "_ratio": "the forms of this language come with its own task",
    "_i64": "the forms of this language come with its own task",
    "_propagate_f32": "the Java package has only the double precision propagate call",
    "_f32_u": "the Java package calls the propagate function for a Measured input",
    "_u": "the Java package calls the propagate function for a Measured input",
    "note_text": "the Java package reads the note in the propagate result",
}


def clean_doc(text: str) -> str:
    """Turn a Javadoc text into a KDoc text."""
    text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
    text = re.sub(r"\{@link ([^}]*)\}", r"\1", text)
    return re.sub(r"[ \t]+", " ", text).strip()


def doc_parts(raw: str) -> tuple[str, dict[str, str], str]:
    """Split a Javadoc into the summary, the @param texts and the @return text."""
    body = "\n".join(line.strip().lstrip("*").strip() for line in raw.strip().splitlines())
    summary, *tags = re.split(r"(?m)^@", body)
    params = {}
    result = ""
    for tag in tags:
        word, _, rest = tag.partition(" ")
        if word == "param":
            pname, _, ptext = rest.partition(" ")
            params[pname] = clean_doc(ptext.replace("\n", " "))
        elif word == "return":
            result = clean_doc(rest.replace("\n", " "))
    return clean_doc(summary.replace("\n", " ")), params, result


class Method:
    """One public static Java method, with its parameters and its documentation."""

    def __init__(self, match: re.Match[str]) -> None:
        """Read the parts of a regular expression match of METHOD."""
        self.summary, self.docs, self.result_doc = doc_parts(match.group(1))
        self.returns = match.group(2)
        self.name = match.group(3)
        self.params = [tuple(p.strip().rsplit(" ", 1)) for p in match.group(4).split(",") if p]

    def kind(self) -> str:
        """Return `float`, `double`, `plain` or `measured` for the precision of the call."""
        types = {ptype for ptype, _ in self.params}
        if "Measured" in types:
            return "measured"
        if "DragFunctionF32" in types or types.intersection({"float", "float[]"}):
            return "float"
        return "double" if types.intersection({"double", "double[]"}) else "plain"


def read_methods() -> list[Method]:
    """Read the public static methods of FluidParticles.java."""
    text = (JAVA / "FluidParticles.java").read_text(encoding="utf-8")
    return [Method(m) for m in METHOD.finditer(text)]


def read_propagate() -> list[tuple[str, str, list[str]]]:
    """Read the Propagation methods: Java name, C name and input names."""
    text = (JAVA / "Propagation.java").read_text(encoding="utf-8")
    rows = []
    for match in PROPAGATE.finditer(text):
        inputs = re.findall(r'"(\w+)"', match.group(3))
        rows.append((match.group(1), match.group(2), inputs))
    return rows


def header_names() -> list[str]:
    """Read the C function names from the headers (without the rm_fluidparticles_ prefix)."""
    names: list[str] = []
    for header in HEADERS:
        names += HEADER_FN.findall(header.read_text(encoding="utf-8"))
    return names


def kname(name: str) -> str:
    """Return a Kotlin identifier."""
    return f"`{name}`" if name in HARD_KEYWORDS else name


def ktype(jtype: str) -> str:
    """Map a Java parameter type to the Kotlin type."""
    if jtype == "DragFunction":
        return "(Double) -> Double"
    if jtype == "DragFunctionF32":
        return "(Float) -> Float"
    return SCALAR_TYPES.get(jtype, jtype)


def kdoc(summary: str, params: list[tuple[str, str]], result: str, c_name: str) -> list[str]:
    """Build the KDoc lines of one public name."""
    lines = ["/**", f" * {summary}", f" * C function: `rm_fluidparticles_{c_name}`."]
    lines += [f" * @param {name} {text}" for name, text in params]
    if result:
        lines.append(f" * @return {result}")
    return [*lines, " */"]


def c_name_of(method: Method) -> str:
    """Return the C function name that a Java method calls."""
    base = re.sub(r"(?<!^)(?=[A-Z])", "_", method.name).lower()
    suffix = {"float": "_f32", "measured": "_propagate"}.get(method.kind(), "")
    return base + suffix


def render_function(method: Method) -> list[str]:
    """Render the Kotlin wrapper of one Java method."""
    kind = method.kind()
    params, args = [], []
    for ptype, pname in method.params:
        default = ""
        if (method.name, pname) in DEFAULTS:
            default = " = Float.NaN" if kind == "float" else " = Double.NaN"
        params.append(f"{kname(pname)}: {ktype(ptype)}{default}")
        if ptype.startswith("DragFunction"):
            args.append(f"FluidParticles.{ptype} {{ {pname}(it) }}")
        else:
            args.append(kname(pname))
    result = RESULTS[method.returns]
    call = f"FluidParticles.{method.name}({', '.join(args)})"
    call += ".toKotlin()" if method.returns == "MeasuredResult" else ""
    pairs = [(n, method.docs.get(n, n)) for _, n in method.params]
    lines = kdoc(method.summary, pairs, method.result_doc, c_name_of(method))
    if any(ptype == "DragFunctionF32" for ptype, _ in method.params):
        lines.append(f'@JvmName("{method.name}F32")')
    lines.extend((f"fun {method.name}({', '.join(params)}): {result} =", f"    {call}"))
    return [*lines, ""]


def render_propagate(row: tuple[str, str, list[str]]) -> list[str]:
    """Render the Kotlin wrapper of one Propagation method."""
    jname, c_name, inputs = row
    summary = f"Propagate uncertainty through {c_name}. Inputs, in order: {', '.join(inputs)}."
    pairs = [
        ("values", "nominal values"),
        ("stdDevs", "standard deviations"),
        ("correlation", "square correlation matrix, or null for independent inputs"),
    ]
    lines = kdoc(summary, pairs, "the value, the deviation and the gradient", c_name + "_propagate")
    lines += [
        f"fun {jname}Propagate(",
        "    values: DoubleArray,",
        "    stdDevs: DoubleArray,",
        "    correlation: Array<DoubleArray>? = null,",
        "): UncertainResult =",
        f"    Propagation.{jname}Propagate(values, stdDevs, correlation).toKotlin()",
    ]
    return [*lines, ""]


def render_functions() -> str:
    """Build the text of Functions.kt."""
    lines = [
        BANNER,
        '@file:JvmName("Functions")',
        "",
        PACKAGE,
        "",
        "import com.ricemath.fluidparticles.FluidParticles",
        "import com.ricemath.fluidparticles.Propagation",
        "",
    ]
    for method in read_methods():
        lines += render_function(method)
    for row in read_propagate():
        lines += render_propagate(row)
    return "\n".join(lines)


def render_types() -> str:
    """Build the text of Types.kt."""
    return TYPES_TEXT


TYPES_TEXT = f"""{BANNER}
// This file holds the names of the Java classes and the result type of the Kotlin package.

{PACKAGE}

import com.ricemath.fluidparticles.FluidParticlesException as JavaException
import com.ricemath.fluidparticles.Measured as JavaMeasured
import com.ricemath.fluidparticles.MeasuredResult

/** A rejected call. Read `kind()` and `detail()` for the C error fields. */
typealias FluidParticlesException = JavaException

/** The error category of a [FluidParticlesException]. */
typealias ErrorKind = JavaException.Kind

/** An input with a value and a standard deviation. */
typealias Measured = JavaMeasured

/**
 * One warning of an uncertainty result.
 * @property kind the warning kind, such as `near_limit`
 * @property at the input or the seam that the warning names
 */
data class UncertainWarning(val kind: String, val at: String)

/**
 * The result of a call with a measured input.
 * @property name the output name
 * @property value the nominal value, NaN when the output is not available
 * @property stdDev the standard deviation, NaN when the output is not available
 * @property gradient the derivatives of the result with respect to the inputs
 * @property warnings the warnings of the result
 * @property reason why the output is not available, or null when it is available
 */
data class UncertainResult(
    val name: String,
    val value: Double,
    val stdDev: Double,
    val gradient: List<Double>,
    val warnings: List<UncertainWarning>,
    val reason: String?,
) {{
    /** True when the output has a value. */
    val isAvailable: Boolean
        get() = reason == null
}}

internal fun MeasuredResult.toKotlin(): UncertainResult =
    UncertainResult(
        name(),
        value(),
        stdDev(),
        gradient().toList(),
        warnings().map {{ UncertainWarning(it.kind(), it.where()) }},
        reason(),
    )
"""


def tsv_reason(name: str, scalar: set[tuple[str, str]], propagate: set[str]) -> str | None:
    """Return why the Java package lacks a C function, or None when it has it."""
    for suffix, reason in REASONS.items():
        if name.endswith(suffix):
            return reason
    if name.endswith("_propagate"):
        return None if name[: -len("_propagate")] in propagate else NOT_JAVA
    single = name.endswith("_f32")
    key = (camel(re.sub(r"_f32$", "", name)), "float" if single else "double")
    return None if key in scalar else NOT_JAVA


def tsv_rows() -> list[tuple[str, str]]:
    """Return one (function, reason) row for each C function that the Java package lacks."""
    scalar = {(m.name, "float" if m.kind() == "float" else "double") for m in read_methods()}
    propagate = {c for _, c, _ in read_propagate()}
    rows = [(n, tsv_reason(n, scalar, propagate)) for n in header_names()]
    return [(name, reason) for name, reason in rows if reason is not None]


def render_tsv() -> str:
    """Build the text of kotlin/not-in-this-package.tsv."""
    return "".join(f"{name}\t{reason}\n" for name, reason in tsv_rows())


def java_sections() -> dict[str, str]:
    """Read the `### ` sections of the Java page, by Java method name."""
    text = JAVA_PAGE.read_text(encoding="utf-8")
    body = text.split("\n## Functions\n", 1)[1].split("\n## Release notes", 1)[0]
    found = {}
    for part in re.split(r"(?m)^### ", body)[1:]:
        head, _, rest = part.partition("\n")
        found[head.strip("`")] = rest.strip("\n")
    return found


def unit_of(line: str) -> str:
    """Return the unit of one bullet of an Inputs list."""
    unit = re.search(r"\((no unit)\)", line) or re.search(r", in ([^.;]+?)(?:[.;]| \()", line)
    return unit.group(1) if unit else "no unit"


def table_row(name: str, section: str, kinds: list[str]) -> str:
    """Build one line of the function table."""
    inputs = re.findall(r"(?m)^- `(\w+)`: (.*)$", section.split("**Result:**", maxsplit=1)[0])
    parts = [f"`{n}` ({unit_of(text)})" for n, text in inputs]
    result = re.search(r"\*\*Result:\*\* (.*)", section)
    text = result.group(1) if result else section.split("\n", maxsplit=1)[0]
    inline = re.search(r"\*\*Inputs:\*\* (.+)", section)
    if not parts and inline:
        parts = [inline.group(1).rstrip(".")]
    return f"| `{name}` | {', '.join(kinds)} | {', '.join(parts) or 'none'} | {text} |"


def render_table() -> str:
    """Build the function table of the page."""
    sections = java_sections()
    kinds: dict[str, list[str]] = {}
    for method in read_methods():
        label = {"plain": "plain", "double": "Double", "float": "Float", "measured": "Measured"}[
            method.kind()
        ]
        kinds.setdefault(method.name, [])
        if label not in kinds[method.name]:
            kinds[method.name].append(label)
    lines = ["| Function | Forms | Inputs with units | Result with unit |", "|---|---|---|---|"]
    for name, forms in kinds.items():
        lines.append(table_row(name, sections.get(name, ""), [f"`{f}`" for f in forms]))
    sections_by_c = {camel(c): sections.get(camel(c), "") for _, c, _ in read_propagate()}
    for jname, c_name, _ in read_propagate():
        section = sections_by_c[camel(c_name)]
        row = table_row(f"{jname}Propagate", section, ["`DoubleArray`"])
        cells = row.split(" | ")
        cells[2] = "arrays `values` and `stdDevs` in this order: " + cells[2]
        cells[3] = "an `UncertainResult` with the unit of the plain result |"
        lines.append(" | ".join(cells))
    lines.extend(
        f"| `{name}` | none | none | not in this package: no C function |" for name in BATCH
    )
    return "\n".join(lines)


def render_sections() -> str:
    """Build the function sections of the page, copied from the Java page."""
    kotlin_names = {m.name for m in read_methods()}
    parts = [
        f"### `{name}`\n\n{rest}\n"
        for name, rest in java_sections().items()
        if name in kotlin_names
    ]
    return "\n".join(parts)


def replace_between(text: str, marks: tuple[str, str], body: str) -> str:
    """Return the text with the lines between two marker comments replaced."""
    start, end = marks
    head, found, rest = text.partition(start)
    if not found or end not in rest:
        message = f"kotlin/README.md has no marker pair {start}"
        raise SystemExit(message)
    tail = rest.split(end, 1)[1]
    return f"{head}{start}\n\n{body}\n\n{end}{tail}"


def render_page() -> str:
    """Build the text of kotlin/README.md with fresh generated parts."""
    text = PAGE.read_text(encoding="utf-8")
    text = replace_between(text, TABLE_MARK, render_table())
    return replace_between(text, SECTION_MARK, render_sections())


def outputs() -> dict[Path, str]:
    """Return each generated file with its text."""
    return {
        OUT / "Types.kt": render_types(),
        OUT / "Functions.kt": render_functions(),
        TSV: render_tsv(),
        PAGE: render_page(),
    }


def main() -> None:
    """Write the generated files, or with --check compare them."""
    check = "--check" in sys.argv
    stale = []
    for path, text in outputs().items():
        old = path.read_text(encoding="utf-8") if path.is_file() else None
        if old != text:
            stale.append(str(path.relative_to(ROOT)))
            if not check:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
    if check and stale:
        sys.stderr.write("gen_kotlin: out of date, run python3 -I tools/gen_kotlin.py: ")
        sys.stderr.write(", ".join(stale) + "\n")
        sys.exit(1)
    sys.stdout.write("gen_kotlin ok\n")


if __name__ == "__main__":
    main()
