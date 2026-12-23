"""Write csharp/src/Native.g.cs and csharp/src/FluidParticles.g.cs from the C header.

Run: python3 -I csharp/tools/gen_binding.py  (then dotnet format on csharp/).
Standard library only. The output holds one P/Invoke declaration and one public method for each
function of capi/include/ricemath_fluidparticles.h, except the two status-code helpers.
"""

import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
HEADER = (ROOT / "capi/include/ricemath_fluidparticles.h").read_text(encoding="utf-8")
SRC = ROOT / "csharp/src"
SKIP = {"error_kind", "error_kind_name"}
KEYWORDS = {"out", "ref", "in", "params", "event", "object", "string", "base", "lock"}


def pascal(name: str) -> str:
    """Return the PascalCase form of a snake_case name."""
    return "".join(part[:1].upper() + part[1:] for part in name.split("_"))


def camel(name: str) -> str:
    """Return the camelCase form of a snake_case name."""
    text = pascal(name)
    text = text[:1].lower() + text[1:]
    return "@" + text if text in KEYWORDS else text


def parse() -> list[tuple[str, str, list[tuple[str, str]]]]:
    """Return (name, summary, params) for each function with a body of parameters."""
    found = []
    lines = HEADER.splitlines()
    for i, line in enumerate(lines):
        m = re.match(r"^int32_t rm_fluidparticles_(\w+)\((.*)\);$", line)
        if not m or m.group(1) in SKIP:
            continue
        summary = ""
        if i and lines[i - 1].startswith("/* "):
            summary = lines[i - 1][3:].removesuffix(" */").strip()
        params = []
        for part in m.group(2).split(", "):
            kind, _, pname = part.rpartition(" ")
            if pname.startswith("*"):
                pname = pname[1:]
                kind += " *"
            params.append((kind, pname))
        found.append((m.group(1), summary, params))
    return found


def laws() -> list[tuple[str, int]]:
    """Return the drag law names and codes of the header."""
    return [
        (pascal(n.lower()), int(v))
        for n, v in re.findall(r"#define RM_FLUIDPARTICLES_LAW_(\w+) (\d+)", HEADER)
    ]


def native_line(name: str, params: list[tuple[str, str]]) -> str:
    """Return the LibraryImport declaration of one function."""
    args = []
    for kind, pname in params:
        if kind == "rm_fluidparticles_error_detail *":
            args.append("ref NativeErrorDetail detail")
        elif pname == "out":
            args.append(f"out {kind.removesuffix(' *')} result")
        elif kind in ("rm_fluidparticles_drag_fn", "rm_fluidparticles_drag_fn_f32"):
            ft = "double" if kind.endswith("fn") else "float"
            args.append(f"delegate* unmanaged[Cdecl]<{ft}, void*, {ft}> drag")
        elif kind == "void *":
            args.append("void* ctx")
        elif kind == "int32_t":
            args.append(f"int {camel(pname)}")
        else:
            args.append(f"{kind} {camel(pname)}")
    return (
        f'    [LibraryImport(Library, EntryPoint = "rm_fluidparticles_{name}")]\n'
        "    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]\n"
        f"    internal static unsafe partial int {pascal(name)}({', '.join(args)});\n"
    )


def public_method(name: str, summary: str, params: list[tuple[str, str]]) -> str:
    """Return one public method."""
    single = name.endswith("_f32")
    base = name.removesuffix("_f32")
    ftype = "float" if single else "double"
    callback = any(k.startswith("rm_fluidparticles_drag_fn") for k, _ in params)
    sig, call, docs = [], [], []
    for kind, pname in params:
        if kind == "rm_fluidparticles_error_detail *" or pname == "out":
            continue
        if kind.startswith("rm_fluidparticles_drag_fn"):
            dt = "DragFunctionF32" if single else "DragFunction"
            sig.append(f"{dt} drag")
            docs.append("drag|The drag coefficient as a function of the Reynolds number.")
        elif kind == "void *":
            continue
        elif pname == "law":
            sig.append("DragLaw law")
            call.append("(int)law")
            docs.append("law|The drag law.")
        else:
            sig.append(f"{ftype} {camel(pname)}")
            call.append(camel(pname))
            docs.append(f"{camel(pname)}|The input {pname} in SI units, or no unit.")
    doc = f"    /// <summary>{summary or 'Calls ' + base + '.'}</summary>\n"
    for d in docs:
        a, b = d.split("|")
        doc += f'    /// <param name="{a}">{b}</param>\n'
    doc += f"    /// <returns>The result as a <c>{ftype}</c>.</returns>\n"
    doc += (
        "    /// <exception cref=\"FluidParticlesException\">The library rejects the input or finds"
        " no result.</exception>\n"
    )
    head = f"    public static {ftype} {pascal(base)}({', '.join(sig)})\n    {{\n"
    if callback:
        ft = "float" if single else "double"
        body = (
            "        using var state = new CallbackState(drag);\n"
            "        var detail = default(NativeErrorDetail);\n"
            f"        int status;\n        {ft} result;\n"
            "        unsafe\n        {\n"
            f"            status = Native.{pascal(name)}(&Callbacks.Drag{'F32' if single else ''},"
            f" state.Pointer, {', '.join(call)}, out result, ref detail);\n"
            "        }\n\n"
            "        state.Rethrow();\n"
            "        return Check(status, in detail, result);\n"
        )
        return doc + head + body + "    }\n"
    body = (
        "        var detail = default(NativeErrorDetail);\n"
        f"        int status = Native.{pascal(name)}({', '.join(call + ['out var result', 'ref detail'])});\n"
        "        return Check(status, in detail, result);\n"
    )
    return doc + head + body + "    }\n"


def main() -> None:
    """Write the two generated files."""
    funcs = parse()
    native = (
        "// <auto-generated>Written by csharp/tools/gen_binding.py. Do not edit.</auto-generated>\n"
        "using System.Runtime.CompilerServices;\n"
        "using System.Runtime.InteropServices;\n\n"
        "namespace RiceMath.FluidParticles;\n\n"
        "internal static unsafe partial class Native\n{\n"
        '    internal const string Library = "ricemath_fluid_particles_capi";\n\n'
        + '    [LibraryImport(Library, EntryPoint = "rm_fluidparticles_version")]\n'
        "    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]\n"
        "    internal static partial IntPtr VersionPointer();\n\n"
        + "\n".join(native_line(n, p) for n, _, p in funcs)
        + "}\n"
    )
    enum = "".join(
        f"    /// <summary>The {n} drag law.</summary>\n    {n} = {v},\n" for n, v in laws()
    )
    pub = (
        "// <auto-generated>Written by csharp/tools/gen_binding.py. Do not edit.</auto-generated>\n"
        "namespace RiceMath.FluidParticles;\n\n"
        "/// <summary>The drag laws that the C library selects by code.</summary>\n"
        f"public enum DragLaw\n{{\n{enum}}}\n\n"
        "public static partial class FluidParticles\n{\n"
        + "\n".join(public_method(n, s, p) for n, s, p in funcs)
        + "}\n"
    )
    (SRC / "Native.g.cs").write_text(native, encoding="utf-8")
    (SRC / "FluidParticles.g.cs").write_text(pub, encoding="utf-8")


main()
