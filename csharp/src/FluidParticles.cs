using System.Runtime.InteropServices;

namespace RiceMath.FluidParticles;

/// <summary>Particle drag, settling speed and pressure loss in packed beds.</summary>
public static partial class FluidParticles
{
    static FluidParticles()
    {
        NativeLoader.Install();
    }

    /// <summary>Gets the version text of the C library.</summary>
    /// <returns>The version, for example <c>0.1.2</c>.</returns>
    public static string Version()
    {
        unsafe
        {
            return Marshal.PtrToStringUTF8((IntPtr)Native.VersionPointer()) ?? string.Empty;
        }
    }

    private static T Check<T>(int status, in NativeErrorDetail detail, T result)
    {
        return status == 0 ? result : throw FluidParticlesException.From(status, in detail);
    }
}
