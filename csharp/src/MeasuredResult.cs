namespace RiceMath.FluidParticles;

/// <summary>The result of an uncertain call: value, standard deviation, gradient and warnings.</summary>
public sealed record MeasuredResult
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;

    internal MeasuredResult(string name, double value, double stdDev, double[] gradient,
        IReadOnlyList<string> warnings, string? reason)
    {
        Name = name;
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        Warnings = warnings;
        Reason = reason;
    }

    /// <summary>Gets the name of the function that made the result.</summary>
    public string Name { get; }

    /// <summary>Gets the warnings, each naming its input. The list is empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Gets the reason why the output is unavailable, or null when it is available.</summary>
    public string? Reason { get; }

    /// <summary>Gets a value that tells whether the output has a value.</summary>
    public bool IsAvailable => Reason is null;

    /// <summary>Gets the nominal value. It has the same bits as the plain result.</summary>
    /// <exception cref="FluidParticlesException">The output is unavailable.</exception>
    public double Value => Require(value);

    /// <summary>Gets the standard deviation of the result.</summary>
    /// <exception cref="FluidParticlesException">The output is unavailable.</exception>
    public double StdDev => Require(stdDev);

    /// <summary>Gets the partial derivatives of the result with respect to the inputs, in plain order.</summary>
    /// <exception cref="FluidParticlesException">The output is unavailable.</exception>
    public IReadOnlyList<double> Gradient => Require(gradient);

    /// <inheritdoc />
    public override string ToString()
    {
        if (!IsAvailable)
        {
            return $"{Name} unavailable: {Reason}";
        }

        string text = FormattableString.Invariant($"{Name} = {value:R} +/- {stdDev:R}");
        return Warnings.Count == 0 ? text : text + " [" + string.Join("; ", Warnings) + "]";
    }

    private T Require<T>(T item)
    {
        return Reason is null
            ? item
            : throw FluidParticlesException.Create(ErrorKind.Unavailable, Name, Reason);
    }
}
