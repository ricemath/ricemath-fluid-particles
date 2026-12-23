using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.FluidParticles;

/// <summary>Finds the C library: the environment variable, the package, then the system.</summary>
internal static class NativeLoader
{
    internal const string Variable = "RICEMATH_FLUID_PARTICLES_LIB";

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_fluid_particles_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_fluid_particles_capi.dylib"
        : "libricemath_fluid_particles_capi.so";

    private static string Family =>
        OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";

    internal static void Install()
    {
        NativeLibrary.SetDllImportResolver(typeof(NativeLoader).Assembly, Resolve);
    }

    internal static IntPtr Load(string? variable, string baseDirectory, Assembly assembly,
        DllImportSearchPath? path)
    {
        if (!string.IsNullOrEmpty(variable))
        {
            if (NativeLibrary.TryLoad(variable, out var named))
            {
                return named;
            }

            throw Missing("the file named by " + Variable + " (" + variable + ") could not be loaded");
        }

        string arch = RuntimeInformation.ProcessArchitecture.ToString().ToLowerInvariant();
        string[] folders =
        [
            Path.Combine(baseDirectory, "runtimes", Family + "-" + arch, "native"),
            Path.Combine(baseDirectory, "runtimes", RuntimeInformation.RuntimeIdentifier, "native"),
            baseDirectory,
        ];
        foreach (string folder in folders)
        {
            string file = Path.Combine(folder, FileName);
            if (File.Exists(file) && NativeLibrary.TryLoad(file, out var packaged))
            {
                return packaged;
            }
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out var system))
        {
            return system;
        }

        throw Missing("no library was found in the package or on the system search path");
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        return name == Native.Library
            ? Load(Environment.GetEnvironmentVariable(Variable), AppContext.BaseDirectory, assembly, path)
            : IntPtr.Zero;
    }

    private static DllNotFoundException Missing(string why)
    {
        return new DllNotFoundException(
            "Cannot load the C library: " + why + ". Set the environment variable " + Variable +
            " to the full path of the file " + FileName + ".");
    }
}
