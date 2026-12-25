using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.FluidParticles;

// Written by hand: these functions take arrays, which csharp/tools/gen_binding.py does not write.
internal static unsafe partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_fluidparticles_basset_history_force"), UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int BassetHistoryForce(double* relativeVelocity, nuint n, double dt, double diameter, double rhoFluid, double mu, out double result, ref NativeErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_fluidparticles_basset_history_force_f32"), UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int BassetHistoryForceF32(float* relativeVelocity, nuint n, float dt, float diameter, float rhoFluid, float mu, out float result, ref NativeErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_fluidparticles_particle_trajectory_step"), UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int ParticleTrajectoryStep(delegate* unmanaged[Cdecl]<double, void*, double> drag, void* ctx, double* state, double diameter, double rhoParticle, double rhoFluid, double mu, double g, double* fluidVelocity, double dt, double* result, ref NativeErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_fluidparticles_particle_trajectory_step_f32"), UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int ParticleTrajectoryStepF32(delegate* unmanaged[Cdecl]<float, void*, float> drag, void* ctx, float* state, float diameter, float rhoParticle, float rhoFluid, float mu, float g, float* fluidVelocity, float dt, float* result, ref NativeErrorDetail detail);
}
