using System.Runtime.CompilerServices;
using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;

namespace RiceMath.FluidParticles;

/// <summary>A drag coefficient as a function of the Reynolds number (double precision).</summary>
/// <param name="re">The particle Reynolds number.</param>
/// <returns>The drag coefficient.</returns>
public delegate double DragFunction(double re);

/// <summary>A drag coefficient as a function of the Reynolds number (single precision).</summary>
/// <param name="re">The particle Reynolds number.</param>
/// <returns>The drag coefficient.</returns>
public delegate float DragFunctionF32(float re);

/// <summary>Holds a callback and an exception that it threw, so none crosses the C call.</summary>
internal sealed class CallbackState : IDisposable
{
    private readonly GCHandle handle;

    internal CallbackState(Delegate callback)
    {
        Callback = callback;
        handle = GCHandle.Alloc(this);
    }

    internal Delegate Callback { get; }

    internal ExceptionDispatchInfo? Failure { get; set; }

    internal unsafe void* Pointer => (void*)GCHandle.ToIntPtr(handle);

    internal void Rethrow()
    {
        Failure?.Throw();
    }

    public void Dispose()
    {
        handle.Free();
    }
}

/// <summary>The functions that the C library calls back.</summary>
internal static unsafe class Callbacks
{
    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    internal static double Drag(double re, void* context)
    {
        var state = (CallbackState)GCHandle.FromIntPtr((IntPtr)context).Target!;
        if (state.Failure is not null)
        {
            return double.NaN;
        }

        try
        {
            return ((DragFunction)state.Callback)(re);
        }
        catch (Exception error)
        {
            state.Failure = ExceptionDispatchInfo.Capture(error);
            return double.NaN;
        }
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    internal static float DragF32(float re, void* context)
    {
        var state = (CallbackState)GCHandle.FromIntPtr((IntPtr)context).Target!;
        if (state.Failure is not null)
        {
            return float.NaN;
        }

        try
        {
            return ((DragFunctionF32)state.Callback)(re);
        }
        catch (Exception error)
        {
            state.Failure = ExceptionDispatchInfo.Capture(error);
            return float.NaN;
        }
    }
}
