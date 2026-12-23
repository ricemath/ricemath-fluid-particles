namespace RiceMath.FluidParticles;

/// <summary>The kind of an error that the C library reports.</summary>
public enum ErrorKind
{
    /// <summary>An input is invalid.</summary>
    InvalidInput = 1,

    /// <summary>An input is outside the range of the correlation.</summary>
    OutOfRange = 2,

    /// <summary>No finite result exists.</summary>
    NoValue = 3,

    /// <summary>The solver did not converge.</summary>
    NoConvergence = 4,

    /// <summary>An output pointer was null.</summary>
    NullPointer = 5,

    /// <summary>The library caught an internal failure.</summary>
    Panic = 6,

    /// <summary>An error kind that this version does not know.</summary>
    UnknownError = 7,
}
