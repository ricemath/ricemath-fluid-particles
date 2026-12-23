"""Write csharp/README.md: the function sections come from java/README.md (same plain words).

Run: python3 -I csharp/tools/gen_readme.py
"""

import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
OLD = (
    "[C# and .NET (under construction)](https://github.com/ricemath/ricemath-fluid-particles/"
    "blob/main/docs/pages/under-construction.md#csharp)"
)
NEW = "[C# and .NET](https://github.com/ricemath/ricemath-fluid-particles/blob/main/csharp/README.md)"
j = (ROOT / "java/README.md").read_text()
lang = j.split("\n")[2].replace(OLD, NEW)
foot = j[j.index("---\n**[justanyone") :]
fs = j[j.index("### `particleReynoldsNumber`") : j.index("## Release notes")]
fs = re.sub(r"### `errorKind`.*", "", fs, flags=re.DOTALL).rstrip() + "\n"
fs = re.sub(r"^### `(\w)(\w*)`", lambda m: "### " + m.group(1).upper() + m.group(2), fs, flags=re.MULTILINE)
TOP = """This library calculates particle drag, settling speed and pressure loss in packed beds.
It calls the C library and gives the same results in `double` and `float` precision.
Use .NET 10 or newer. No third-party package is needed.

## Install

Build the C library with `cargo build --offline --locked --release -p ricemath-fluid-particles-capi`.
Build the assembly with `dotnet build csharp/src/RiceMath.FluidParticles.csproj` and reference it
from your project. Nullable reference types are on and the assembly uses source-generated P/Invoke.

The loader uses the file named by the environment variable `RICEMATH_FLUID_PARTICLES_LIB` first,
then the library that ships with the package, then the system search path. When none works,
the error message names the variable and the expected file name
(`libricemath_fluid_particles_capi.so`, `libricemath_fluid_particles_capi.dylib` or
`ricemath_fluid_particles_capi.dll`).

## Example

Save this as `Program.cs` in a project that references the assembly:

```csharp
using RiceMath.FluidParticles;

Console.WriteLine(FluidParticles.StokesDragCoefficient(0.5));
try
{
    FluidParticles.StokesDragCoefficient(-1.0);
}
catch (FluidParticlesException error)
{
    Console.WriteLine($"{error.Kind}: {error.Field}");
}
```

Output:

```text
48
InvalidInput: re
```

## Errors

A failed calculation throws `FluidParticlesException`. Read `Kind` for the `ErrorKind` enum.
The other properties hold the fields of the C error detail: the argument position, `Field`,
`Reason`, and the numeric details. A status code of the C library never reaches you as a number.
The process does not stop.

A solver that takes a callback takes a delegate. The callback runs on the calling thread.
If it throws, the solve stops and the same exception is thrown again in C# after the C call
returns. No exception crosses the C call. Calls may run on separate threads.

## Functions

All methods are static members of `FluidParticles`. Use `double` arguments for a `double`
result, or `float` arguments for a `float` result. The `law` input is a `DragLaw` value.
Use one consistent unit system per call. The units below are SI.
Every numeric input must be finite and must meet the limits listed for that function.
An input outside its domain throws `InvalidInput`. A result too large for its number type
throws `NoValue`. Additional failures are listed with each function.
The header has no slice inputs or numerical struct results in this version.

Two functions of the C header have no C# method: `error_kind` and `error_kind_name`. They turn
a status code into a category, and the exception already carries the kind.

Not in this language: batch_kernel, stokes_drag_coefficient_batch, oseen_drag_coefficient_batch, rouse_drag_coefficient_batch.

These four Rust batch helpers have no C entry point. Call the scalar C# methods in a loop.

"""
BOTTOM = """
## F# and Visual Basic

Both languages call the same assembly.

```fsharp
open RiceMath.FluidParticles

printfn "%g" (FluidParticles.StokesDragCoefficient 0.5)
```

```vb
Imports RiceMath.FluidParticles

Module Example
    Sub Main()
        Console.WriteLine(FluidParticles.StokesDragCoefficient(0.5))
    End Sub
End Module
```

Both print `48`.

## Release notes

Version 0.1.2 adds the C# and .NET assembly with both numeric precisions, exceptions that carry
the C error details, callback solvers and native library loading.

More: https://github.com/ricemath/ricemath-fluid-particles/tree/main/csharp

"""
(ROOT / "csharp/README.md").write_text(
    "# C# and .NET: RiceMath.FluidParticles\n\n" + lang + "\n\n" + TOP + fs + BOTTOM + foot
)
