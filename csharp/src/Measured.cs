namespace RiceMath.FluidParticles;

/// <summary>A measured input: a nominal value and its standard deviation (zero for an exact input).</summary>
/// <param name="Value">The nominal value, in the unit of the plain argument.</param>
/// <param name="StdDev">The standard deviation, finite and not negative, in the same unit.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Gets the standard deviation. A negative, infinite or NaN value throws.</summary>
    public double StdDev { get; init; } = Check(StdDev);

    /// <summary>Makes an input with no uncertainty.</summary>
    /// <param name="x">The value.</param>
    /// <returns>The value with a standard deviation of zero.</returns>
    public static Measured Exact(double x)
    {
        return new Measured(x, 0.0);
    }

    private static double Check(double stdDev)
    {
        return stdDev >= 0.0 && double.IsFinite(stdDev)
            ? stdDev
            : throw FluidParticlesException.Create(ErrorKind.BadStdDev, "std_dev",
                "standard deviation must be finite and not negative");
    }
}
