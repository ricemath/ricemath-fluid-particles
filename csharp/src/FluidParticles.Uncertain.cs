using System.Collections.Concurrent;
using System.Runtime.InteropServices;

namespace RiceMath.FluidParticles;

[StructLayout(LayoutKind.Sequential)]
internal struct NativeMeasuredOut
{
    public double Value;
    public double StdDev;
    public int Note;
}

public static partial class FluidParticles
{
    private const int NoteNearLimit = 1;
    private const int NoteUnavailable = 2;
    private static readonly ConcurrentDictionary<string, IntPtr> Exports = new();
    private static readonly Lazy<IntPtr> Handle = new(() =>
        NativeLoader.Load(Environment.GetEnvironmentVariable(NativeLoader.Variable), AppContext.BaseDirectory,
            typeof(FluidParticles).Assembly, null));

    private static IntPtr Export(string symbol)
    {
        return Exports.GetOrAdd(symbol, key => NativeLibrary.GetExport(Handle.Value, "rm_fluidparticles_" + key));
    }

    private static unsafe MeasuredResult Propagate(string name, ReadOnlySpan<string> inputs,
        ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        int n = inputs.Length;
        if (values.Length != n || stdDevs.Length != n)
        {
            throw FluidParticlesException.Create(ErrorKind.InvalidInput, values.Length != n ? "values" : "std_devs",
                $"expected {n} entries");
        }

        double[]? flat = null;
        if (correlation is not null)
        {
            if (correlation.GetLength(0) != n || correlation.GetLength(1) != n)
            {
                throw FluidParticlesException.Create(ErrorKind.BadCorrelation, "correlation",
                    $"expected a {n} by {n} matrix");
            }

            flat = new double[n * n];
            Buffer.BlockCopy(correlation, 0, flat, 0, flat.Length * sizeof(double));
        }

        var gradient = new double[n];
        var detail = default(NativeErrorDetail);
        var output = default(NativeMeasuredOut);
        int status;
        var call = (delegate* unmanaged[Cdecl]<double*, double*, double*, NativeMeasuredOut*, double*,
            NativeErrorDetail*, int>)Export(name + "_propagate");
        fixed (double* v = values, s = stdDevs, g = gradient)
        fixed (double* c = flat)
        {
            status = call(v, s, c, &output, g, &detail);
        }

        if (status != 0)
        {
            throw FluidParticlesException.From(status, in detail);
        }

        var warnings = new List<string>();
        int kind = output.Note & 255;
        int at = (output.Note >> 8) - 1;
        string where = at >= 0 && at < n ? inputs[at] : "the seam of " + name;
        if (kind == NoteNearLimit)
        {
            warnings.Add("near_limit at " + where);
        }

        if (kind == NoteUnavailable)
        {
            var text = (delegate* unmanaged[Cdecl]<int, byte*>)Export("note_text");
            string reason = Marshal.PtrToStringUTF8((IntPtr)text(output.Note)) ?? "unavailable";
            return new MeasuredResult(name, double.NaN, double.NaN, gradient, warnings, reason);
        }

        return new MeasuredResult(name, output.Value, output.StdDev, gradient, warnings, null);
    }
}
