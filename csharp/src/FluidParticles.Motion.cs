namespace RiceMath.FluidParticles;

// Written by hand: these functions take arrays, which csharp/tools/gen_binding.py does not write.
public static partial class FluidParticles
{
    /// <summary>Computes the Basset history force (N).</summary>
    /// <param name="relativeVelocity">The samples of the relative velocity (m/s).</param>
    /// <param name="dt">The time step (s).</param>
    /// <param name="diameter">The particle diameter (m).</param>
    /// <param name="rhoFluid">The fluid density (kg/m3).</param>
    /// <param name="mu">The fluid viscosity (Pa s).</param>
    /// <returns>The force.</returns>
    public static double BassetHistoryForce(ReadOnlySpan<double> relativeVelocity, double dt, double diameter, double rhoFluid, double mu)
    {
        var detail = default(NativeErrorDetail);
        int status;
        double result;
        unsafe
        {
            fixed (double* p = relativeVelocity)
            {
                status = Native.BassetHistoryForce(p, (nuint)relativeVelocity.Length, dt, diameter, rhoFluid, mu, out result, ref detail);
            }
        }

        return Check(status, in detail, result);
    }

    /// <summary>Calls basset_history_force.</summary>
    /// <param name="relativeVelocity">The samples of the relative velocity (m/s).</param>
    /// <param name="dt">The time step (s).</param>
    /// <param name="diameter">The particle diameter (m).</param>
    /// <param name="rhoFluid">The fluid density (kg/m3).</param>
    /// <param name="mu">The fluid viscosity (Pa s).</param>
    /// <returns>The force.</returns>
    public static float BassetHistoryForce(ReadOnlySpan<float> relativeVelocity, float dt, float diameter, float rhoFluid, float mu)
    {
        var detail = default(NativeErrorDetail);
        int status;
        float result;
        unsafe
        {
            fixed (float* p = relativeVelocity)
            {
                status = Native.BassetHistoryForceF32(p, (nuint)relativeVelocity.Length, dt, diameter, rhoFluid, mu, out result, ref detail);
            }
        }

        return Check(status, in detail, result);
    }

    /// <summary>Advances the state [x, y, vx, vy] by one step with a drag callback.</summary>
    /// <param name="drag">The drag coefficient as a function of the Reynolds number.</param>
    /// <param name="state">The four values x, y, vx, vy.</param>
    /// <param name="diameter">The particle diameter (m).</param>
    /// <param name="rhoParticle">The particle density (kg/m3).</param>
    /// <param name="rhoFluid">The fluid density (kg/m3).</param>
    /// <param name="mu">The fluid viscosity (Pa s).</param>
    /// <param name="g">The gravity (m/s2).</param>
    /// <param name="fluidVelocity">The two values of the fluid velocity.</param>
    /// <param name="dt">The time step (s).</param>
    /// <returns>The new state, four values.</returns>
    public static double[] ParticleTrajectoryStep(DragFunction drag, ReadOnlySpan<double> state, double diameter, double rhoParticle, double rhoFluid, double mu, double g, ReadOnlySpan<double> fluidVelocity, double dt)
    {
        using var cb = new CallbackState(drag);
        var detail = default(NativeErrorDetail);
        var result = new double[4];
        int status;
        unsafe
        {
            fixed (double* ps = state)
            fixed (double* pf = fluidVelocity)
            fixed (double* po = result)
            {
                status = (state.Length == 4 && fluidVelocity.Length == 2)
                    ? Native.ParticleTrajectoryStep(&Callbacks.Drag, cb.Pointer, ps, diameter, rhoParticle, rhoFluid, mu, g, pf, dt, po, ref detail)
                    : -1;
            }
        }

        cb.Rethrow();
        CheckLengths(status, state.Length, fluidVelocity.Length);
        return Check(status, in detail, result);
    }

    /// <summary>Calls particle_trajectory_step.</summary>
    /// <param name="drag">The drag coefficient as a function of the Reynolds number.</param>
    /// <param name="state">The four values x, y, vx, vy.</param>
    /// <param name="diameter">The particle diameter (m).</param>
    /// <param name="rhoParticle">The particle density (kg/m3).</param>
    /// <param name="rhoFluid">The fluid density (kg/m3).</param>
    /// <param name="mu">The fluid viscosity (Pa s).</param>
    /// <param name="g">The gravity (m/s2).</param>
    /// <param name="fluidVelocity">The two values of the fluid velocity.</param>
    /// <param name="dt">The time step (s).</param>
    /// <returns>The new state, four values.</returns>
    public static float[] ParticleTrajectoryStep(DragFunctionF32 drag, ReadOnlySpan<float> state, float diameter, float rhoParticle, float rhoFluid, float mu, float g, ReadOnlySpan<float> fluidVelocity, float dt)
    {
        using var cb = new CallbackState(drag);
        var detail = default(NativeErrorDetail);
        var result = new float[4];
        int status;
        unsafe
        {
            fixed (float* ps = state)
            fixed (float* pf = fluidVelocity)
            fixed (float* po = result)
            {
                status = (state.Length == 4 && fluidVelocity.Length == 2)
                    ? Native.ParticleTrajectoryStepF32(&Callbacks.DragF32, cb.Pointer, ps, diameter, rhoParticle, rhoFluid, mu, g, pf, dt, po, ref detail)
                    : -1;
            }
        }

        cb.Rethrow();
        CheckLengths(status, state.Length, fluidVelocity.Length);
        return Check(status, in detail, result);
    }

    private static void CheckLengths(int status, int stateLength, int fluidLength)
    {
        if (status == -1 && (stateLength != 4 || fluidLength != 2))
        {
            throw new ArgumentException("state needs 4 values and fluidVelocity needs 2 values");
        }
    }
}
