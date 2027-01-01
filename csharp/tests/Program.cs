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
            ("plain calls keep compiling", PlainCalls),
            ("uncertain reference table", () => UncertainReference(root)),
            ("uncertain rules", UncertainRules),
            ("uncertain page example", () => UncertainPage(root)),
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

    private delegate MeasuredResult PropagateFn(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation);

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

            // The forms of this language come with its own task: skip the ratio and integer forms.
            if (name.EndsWith("_ratio", StringComparison.Ordinal) || name.EndsWith("_i64", StringComparison.Ordinal))
            {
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
            if (name.StartsWith("particle_trajectory_step", StringComparison.Ordinal))
            {
                want += "[]";
            }

            bool found = type.GetMethods(BindingFlags.Public | BindingFlags.Static)
                .Any(x => x.Name == baseName && x.ReturnType.FullName == want);
            Check(found, "no C# method for " + name);
        }

        Check(count == 161, "header function count changed: " + count);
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
            if (name.EndsWith("_f32", StringComparison.Ordinal) || name.EndsWith("_ratio", StringComparison.Ordinal)
                || name.EndsWith("_i64", StringComparison.Ordinal) || NoMethod.Contains(name))
            {
                continue;
            }

            Check(readme.Contains("### " + Pascal(name), StringComparison.Ordinal), "README lacks " + Pascal(name));
        }
    }

    // Given plain calls with double and float arguments, when they are compiled and run, then no
    // overload is ambiguous and the results keep their bits.
    private static void PlainCalls()
    {
        double d = FluidParticles.StokesDragCoefficient(0.5);
        float f = FluidParticles.StokesDragCoefficient(0.5f);
        double mixed = FluidParticles.ParticleReynoldsNumber(1.0, 1e-3, 1000.0, 1e-3);
        float single = FluidParticles.ParticleReynoldsNumber(1.0f, 1e-3f, 1000.0f, 1e-3f);
        Check(BitConverter.DoubleToUInt64Bits(d) == BitConverter.DoubleToUInt64Bits(48.0), "double bits");
        Check(f == 48.0f, "float value");
        Check(Math.Abs(mixed - 1000.0) < 1e-9 && Math.Abs(single - 1000.0f) < 1e-3f, "Reynolds number");
        Check(typeof(FluidParticles).GetMethod("StokesDragCoefficient", [typeof(double)])!.ReturnType == typeof(double), "double type");
        Check(typeof(FluidParticles).GetMethod("StokesDragCoefficient", [typeof(float)])!.ReturnType == typeof(float), "float type");
    }

    private static double[] Numbers(string text)
    {
        return text.Split(',').Select(t => double.Parse(t, CultureInfo.InvariantCulture)).ToArray();
    }

    private static void Near(double got, double want, string what)
    {
        Check(Math.Abs(got - want) <= 1e-9 * Math.Abs(want) + 1e-300, $"{what}: got {got}, want {want}");
    }

    // Given the reference table, when the overloads run, then Value, StdDev and gradient agree with it,
    // and Value has the bits of the plain result.
    private static void UncertainReference(string root)
    {
        int rows = 0;
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests/data/uncertain_reference.tsv")))
        {
            if (line.StartsWith('#'))
            {
                continue;
            }

            var cell = line.Split('\t');
            double[] values = Numbers(cell[1]);
            double[] devs = Numbers(cell[2]);
            bool viaSpans = cell[0].EndsWith("_propagate", StringComparison.Ordinal);
            string name = cell[0][..cell[0].LastIndexOf('_')];
            MeasuredResult result;
            if (viaSpans)
            {
                var method = typeof(FluidParticles).GetMethod(Pascal(name) + "Propagate")
                    ?? throw new InvalidOperationException("no Propagate for " + name);
                result = method.CreateDelegate<PropagateFn>()(values, devs, null);
            }
            else
            {
                var method = typeof(FluidParticles).GetMethods()
                    .Single(x => x.Name == Pascal(name) && x.ReturnType == typeof(MeasuredResult));
                var args = values.Select((v, i) => (object)new Measured(v, devs[i])).ToArray();
                result = (MeasuredResult)method.Invoke(null, args)!;
            }

            Near(result.Value, double.Parse(cell[3], CultureInfo.InvariantCulture), cell[0] + " value");
            Near(result.StdDev, double.Parse(cell[5], CultureInfo.InvariantCulture), cell[0] + " std_dev");
            double[] gradient = Numbers(cell[4]);
            Check(result.Gradient.Count == gradient.Length, cell[0] + " gradient length");
            for (int i = 0; i < gradient.Length; i++)
            {
                Near(result.Gradient[i], gradient[i], cell[0] + " gradient " + i);
            }

            double plain = Convert.ToDouble(Call(name, false, values), CultureInfo.InvariantCulture);
            Check(BitConverter.DoubleToUInt64Bits(plain) == BitConverter.DoubleToUInt64Bits(result.Value),
                cell[0] + " value bits differ from the plain call");
            rows++;
        }

        Check(rows >= 100, "rows " + rows);
    }

    // Given exact inputs, a bad std_dev, a nominal value near a limit and a correlation, when the
    // overloads run, then the rules of the task hold.
    private static void UncertainRules()
    {
        var exact = FluidParticles.StokesDragCoefficient(Measured.Exact(0.5));
        Check(exact.StdDev == 0.0 && exact.Value == 48.0 && exact.Warnings.Count == 0, "exact input");
        foreach (double bad in new[] { -1.0, double.PositiveInfinity, double.NaN })
        {
            var error = Assert<FluidParticlesException>(() => { _ = new Measured(0.5, bad); });
            Check(error.Kind == ErrorKind.BadStdDev && error.Field == "std_dev", "bad std_dev " + bad);
            var viaDefault = Assert<FluidParticlesException>(() => FluidParticles.StokesDragCoefficientPropagate([0.5], [bad]));
            Check(viaDefault.Kind == ErrorKind.BadStdDev, "native bad std_dev " + bad);
        }

        var near = FluidParticles.StokesDragCoefficient(new Measured(0.99, 0.01));
        Check(near.Warnings.Count == 1 && near.Warnings[0] == "near_limit at re", "near_limit warning");
        Check(near.ToString().Contains("near_limit at re", StringComparison.Ordinal), "ToString shows the warning");
        var outside = Assert<FluidParticlesException>(() => FluidParticles.StokesDragCoefficient(new Measured(1.5, 0.01)));
        Check(outside.Kind == ErrorKind.OutOfRange, "nominal outside the range " + outside.Kind);

        double[,] identity = { { 1, 0, 0, 0 }, { 0, 1, 0, 0 }, { 0, 0, 1, 0 }, { 0, 0, 0, 1 } };
        double[] v = [1.0, 1e-3, 1000.0, 1e-3];
        double[] u = [0.01, 1e-5, 10.0, 1e-5];
        var independent = FluidParticles.ParticleReynoldsNumberPropagate(v, u);
        var withIdentity = FluidParticles.ParticleReynoldsNumberPropagate(v, u, identity);
        Check(independent.StdDev == withIdentity.StdDev, "identity correlation");
        double[,] linked = { { 1, 0, 0, 0 }, { 0, 1, 0, 0 }, { 0, 0, 1, -0.9 }, { 0, 0, -0.9, 1 } };
        Check(FluidParticles.ParticleReynoldsNumberPropagate(v, u, linked).StdDev != independent.StdDev, "linked inputs");
        var shape = Assert<FluidParticlesException>(() => FluidParticles.ParticleReynoldsNumberPropagate(v, u, new double[2, 2]));
        Check(shape.Kind == ErrorKind.BadCorrelation, "correlation shape");
#if !PACKAGE_REPLAY
        var unavailable = new MeasuredResult("x", double.NaN, double.NaN, [], [], "jump");
        Check(!unavailable.IsAvailable, "IsAvailable");
        var read = Assert<FluidParticlesException>(() => { _ = unavailable.Value; });
        Check(read.Kind == ErrorKind.Unavailable && read.Reason == "jump", "unavailable read");
#endif
    }

    internal static string[] UncertainExample()
    {
        double plain = FluidParticles.StokesDragCoefficient(0.5);
        var uncertain = FluidParticles.StokesDragCoefficient(new Measured(0.5, 0.005));
        var near = FluidParticles.StokesDragCoefficient(new Measured(0.99, 0.01));
        return [plain.ToString(CultureInfo.InvariantCulture), uncertain.ToString(), near.ToString()];
    }

    // Given csharp/README.md, when the example runs, then its output equals the page.
    private static void UncertainPage(string root)
    {
        string readme = File.ReadAllText(Path.Combine(root, "csharp/README.md"));
        int start = readme.IndexOf("## Numbers with an uncertainty", StringComparison.Ordinal);
        Check(start >= 0, "README lacks the uncertainty section");
        Check(readme.IndexOf("## Functions", StringComparison.Ordinal) < start, "plain calls must come first");
        string part = readme[start..];
        int output = part.IndexOf("Output:", StringComparison.Ordinal);
        int open = part.IndexOf("```text\n", output, StringComparison.Ordinal) + 8;
        int close = part.IndexOf("\n```", open, StringComparison.Ordinal);
        Check(part[open..close] == string.Join("\n", UncertainExample()), "output differs: " + part[open..close] + " <> " + string.Join("|", UncertainExample()));
        Check(part.Contains("Plain calls do not change.", StringComparison.Ordinal), "sentence missing");
    }
}
