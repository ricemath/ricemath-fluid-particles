using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.FluidParticles;

// Console test program: no test package is needed. It returns a non-zero exit code on a failure.
// Usage: dotnet run -- <results.tsv>  (the file of reference rows made by the native fixture example).
// Set RICEMATH_FLUID_PARTICLES_LIB to the full path of the C library.
return Checks.Run(args);

internal static class Checks
{
    // The functions of the header that have no C# method: the status code never reaches the caller.
    private static readonly string[] NoMethod = ["error_kind", "error_kind_name"];

    private static int failures;

    internal static int Run(string[] args)
    {
        string root = FindRoot();
        string tsv = args.Length > 0 ? args[0] : Path.Combine(root, "target/java/fixture_results.tsv");
        var tests = new (string Name, Action Body)[]
        {
            ("header coverage", () => Coverage(root)),
            ("replay of the reference rows", () => Replay(tsv, 1)),
            ("replay on four threads", () => Replay(tsv, 4)),
            ("rejected input", Errors),
            ("callbacks", Callback),
            ("loader message", Loader),
            ("page", () => Page(root)),
        };
        foreach (var (name, body) in tests)
        {
            try
            {
                body();
                Console.WriteLine("ok: " + name);
            }
            catch (Exception error)
            {
                failures++;
                Console.Error.WriteLine("FAIL: " + name + ": " + error);
            }
        }

        Console.WriteLine(failures == 0 ? "all C# checks passed" : failures + " C# checks failed");
        return failures == 0 ? 0 : 1;
    }

    private static void Check(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string FindRoot()
    {
        var dir = new DirectoryInfo(AppContext.BaseDirectory);
        while (dir is not null && !File.Exists(Path.Combine(dir.FullName, "capi/include/ricemath_fluidparticles.h")))
        {
            dir = dir.Parent;
        }

        return dir?.FullName ?? throw new InvalidOperationException("repository root not found");
    }

    private static string Pascal(string name)
    {
        return string.Concat(name.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));
    }

    // Given each function of the header, when the coverage test runs, then it has a method or a
    // named reason in the README.
    private static void Coverage(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi/include/ricemath_fluidparticles.h"));
        string readme = File.ReadAllText(Path.Combine(root, "csharp/README.md"));
        var type = typeof(FluidParticles);
        int count = 0;
        foreach (Match m in Regex.Matches(header, @"(?m)^(?:int32_t|const char \*) rm_fluidparticles_(\w+)\((.*)\);"))
        {
            string name = m.Groups[1].Value;
            if (name == "version")
            {
                Check(type.GetMethod("Version", Type.EmptyTypes) is not null, "Version");
                continue;
            }

            count++;
            if (NoMethod.Contains(name))
            {
                Check(readme.Contains(name, StringComparison.Ordinal), "README does not name " + name);
                continue;
            }

            string baseName = Pascal(name.EndsWith("_f32", StringComparison.Ordinal) ? name[..^4] : name);
            bool single = name.EndsWith("_f32", StringComparison.Ordinal);
            string want = single ? "System.Single" : "System.Double";
            bool found = type.GetMethods(BindingFlags.Public | BindingFlags.Static)
                .Any(x => x.Name == baseName && x.ReturnType.FullName == want);
            Check(found, "no C# method for " + name);
        }

        Check(count == 157, "header function count changed: " + count);
    }

    private static MethodInfo Find(string name, bool single)
    {
        string want = single ? "System.Single" : "System.Double";
        return typeof(FluidParticles).GetMethods(BindingFlags.Public | BindingFlags.Static)
            .Single(x => x.Name == Pascal(name) && x.ReturnType.FullName == want);
    }

    private static object? Call(string name, bool single, double[] inputs)
    {
        var method = Find(name, single);
        var args = new List<object>();
        int next = 0;
        double law = 0;
        double shape = 0;
        bool callback = false;
        foreach (var p in method.GetParameters())
        {
            if (p.ParameterType == typeof(DragLaw))
            {
                args.Add((DragLaw)(int)inputs[next++]);
            }
            else if (p.ParameterType == typeof(DragFunction) || p.ParameterType == typeof(DragFunctionF32))
            {
                callback = true;
                law = inputs[next++];
                shape = inputs[next++];
                var chosen = (DragLaw)(int)law;
                args.Add(single
                    ? new DragFunctionF32(re => FluidParticles.DragCoefficient(chosen, (float)shape, re))
                    : new DragFunction(re => FluidParticles.DragCoefficient(chosen, shape, re)));
            }
            else
            {
                args.Add(single ? (object)(float)inputs[next++] : (object)inputs[next++]);
            }
        }

        Check(next == inputs.Length, "argument count of " + name + (callback ? " (callback)" : string.Empty));
        try
        {
            return method.Invoke(null, args.ToArray());
        }
        catch (TargetInvocationException error) when (error.InnerException is not null)
        {
            System.Runtime.ExceptionServices.ExceptionDispatchInfo.Capture(error.InnerException).Throw();
            throw;
        }
    }

    // Given the reference rows, when each is replayed, then the result bits or the error agree.
    private static void Replay(string tsv, int threads)
    {
        var rows = File.ReadAllLines(tsv).Where(l => l.StartsWith("R\t", StringComparison.Ordinal)).ToArray();
        Check(rows.Length == 4822, "row count " + rows.Length);
        var faults = new System.Collections.Concurrent.ConcurrentBag<string>();
        var workers = Enumerable.Range(0, threads).Select(t => new Thread(() =>
        {
            for (int i = t; i < rows.Length; i += threads)
            {
                try
                {
                    ReplayRow(rows[i]);
                }
                catch (Exception error)
                {
                    faults.Add(rows[i] + " -> " + error.Message);
                }
            }
        })).ToArray();
        foreach (var w in workers)
        {
            w.Start();
        }

        foreach (var w in workers)
        {
            w.Join();
        }

        Check(faults.IsEmpty, faults.Count + " rows differ; first: " + faults.FirstOrDefault());
    }

    private static void ReplayRow(string line)
    {
        var row = line.Split('\t');
        bool single = row[1] == "f32";
        var inputs = row[4].Split(',')
            .Select(h => BitConverter.UInt64BitsToDouble(ulong.Parse(h, NumberStyles.HexNumber, CultureInfo.InvariantCulture)))
            .ToArray();
        int status = int.Parse(row[5], CultureInfo.InvariantCulture);
        try
        {
            double value = Convert.ToDouble(Call(row[2], single, inputs), CultureInfo.InvariantCulture);
            Check(status == 0, "missing error");
            ulong want = ulong.Parse(row[6], NumberStyles.HexNumber, CultureInfo.InvariantCulture);
            Check(BitConverter.DoubleToUInt64Bits(value) == want, "result bits differ");
        }
        catch (FluidParticlesException error)
        {
            Check(status != 0, "unexpected error " + error.Message);
            Check((int)error.Kind == (status & 255), "error kind");
            int? wantPosition = (status >> 8) == 0 ? null : (status >> 8) - 1;
            Check(error.Position == wantPosition, "error position");
            Check(error.Field == (row[7] == "-" ? string.Empty : row[7]), "error field");
        }
    }

    // Given input that the library rejects, when a method is called, then the exception names the
    // kind and fields and the process goes on.
    private static void Errors()
    {
        var error = Assert<FluidParticlesException>(() => FluidParticles.ParticleReynoldsNumber(double.NaN, 1e-3, 1000, 1e-3));
        Check(error.Kind == ErrorKind.InvalidInput, "kind " + error.Kind);
        Check(error.Position == 0, "position");
        Check(error.Field == "velocity", "field " + error.Field);
        Check(error.Message.Contains("InvalidInput", StringComparison.Ordinal), "message");
        var single = Assert<FluidParticlesException>(() => FluidParticles.ParticleReynoldsNumber(float.NaN, 1e-3f, 1000f, 1e-3f));
        Check(single.Kind == ErrorKind.InvalidInput, "f32 kind");
        double ok = FluidParticles.StokesDragCoefficient(1.0);
        Check(Math.Abs(ok - 24.0) < 1e-12, "Stokes drag " + ok);
        Check(FluidParticles.Version().Length > 0, "version");
    }

    private static T Assert<T>(Action action)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T error)
        {
            return error;
        }

        throw new InvalidOperationException("no " + typeof(T).Name);
    }

    private sealed class Marker : Exception
    {
    }

    // Given a callback that throws, when the solver runs, then the same exception comes out of C#.
    private static void Callback()
    {
        var thrown = new Marker();
        int calls = 0;
        var caught = Assert<Marker>(() => FluidParticles.TerminalVelocity(
            re => { calls++; throw thrown; }, 1e-3, 2500, 1000, 1e-3, 9.81, 1e4));
        Check(ReferenceEquals(caught, thrown) && calls >= 1, "callback exception");
        var caughtF32 = Assert<Marker>(() => FluidParticles.TerminalVelocity(
            re => throw thrown, 1e-3f, 2500f, 1000f, 1e-3f, 9.81f, 1e4f));
        Check(ReferenceEquals(caughtF32, thrown), "f32 callback exception");
        double v = FluidParticles.TerminalVelocity(re => FluidParticles.DragCoefficient(DragLaw.SchillerNaumann, 1.0, re), 1e-3, 2500, 1000, 1e-3, 9.81, 1e4);
        Check(v > 0 && double.IsFinite(v), "terminal velocity");
    }

    // Given a missing library file, when it is loaded, then the message names the variable and file.
    private static void Loader()
    {
#if !PACKAGE_REPLAY
        var error = Assert<DllNotFoundException>(() => RiceMath.FluidParticles.NativeLoader.Load(
            "/nonexistent/none.so", AppContext.BaseDirectory, typeof(FluidParticles).Assembly, null));
        Check(error.Message.Contains("RICEMATH_FLUID_PARTICLES_LIB", StringComparison.Ordinal), "variable");
        Check(error.Message.Contains(RiceMath.FluidParticles.NativeLoader.FileName, StringComparison.Ordinal), "file");
#endif
    }

    // Given the README, when it is read, then it has an example, its output, an error example and
    // a section for each function.
    private static void Page(string root)
    {
        string readme = File.ReadAllText(Path.Combine(root, "csharp/README.md"));
        foreach (string part in new[] { "## Install", "## Example", "Output:", "## Errors", "## Release notes", "<!-- user-page -->", "F#", "Visual Basic" })
        {
            Check(readme.Contains(part, StringComparison.Ordinal), "README lacks " + part);
        }

        string header = File.ReadAllText(Path.Combine(root, "capi/include/ricemath_fluidparticles.h"));
        foreach (Match m in Regex.Matches(header, @"(?m)^int32_t rm_fluidparticles_(\w+)\("))
        {
            string name = m.Groups[1].Value;
            if (name.EndsWith("_f32", StringComparison.Ordinal) || NoMethod.Contains(name))
            {
                continue;
            }

            Check(readme.Contains("### " + Pascal(name), StringComparison.Ordinal), "README lacks " + Pascal(name));
        }
    }
}
