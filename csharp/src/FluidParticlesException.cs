using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.FluidParticles;

/// <summary>The C error detail, as the library fills it in.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeErrorDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}

/// <summary>Thrown when the C library rejects an input or finds no result.</summary>
public sealed class FluidParticlesException : Exception
{
    internal FluidParticlesException(string message, ErrorKind kind, int? position, string field,
        string reason, uint set, ulong expected, ulong found, ulong index, double expectedValue,
        double foundValue)
        : base(message)
    {
        Kind = kind;
        Position = position;
        Field = field;
        Reason = reason;
        FieldsSet = set;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }

    /// <summary>Gets the error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the zero-based position of the input that caused the error, or null.</summary>
    public int? Position { get; }

    /// <summary>Gets the name of the input field, or an empty string.</summary>
    public string Field { get; }

    /// <summary>Gets the reason text of the library, or an empty string.</summary>
    public string Reason { get; }

    /// <summary>Gets the bit mask of the detail fields that the library set.</summary>
    public uint FieldsSet { get; }

    /// <summary>Gets the expected count or length, when set.</summary>
    public ulong Expected { get; }

    /// <summary>Gets the found count or length, when set.</summary>
    public ulong Found { get; }

    /// <summary>Gets the index of the item at fault, when set.</summary>
    public ulong Index { get; }

    /// <summary>Gets the expected value, when set.</summary>
    public double ExpectedValue { get; }

    /// <summary>Gets the value that was found, when set.</summary>
    public double FoundValue { get; }

    internal static FluidParticlesException Create(ErrorKind kind, string field, string reason, int? position = null)
    {
        string where = position is null ? string.Empty : $" at input {position}";
        return new FluidParticlesException($"{kind}{where} ({field}): {reason}", kind, position, field, reason,
            0, 0, 0, 0, 0, 0);
    }

    internal static unsafe FluidParticlesException From(int status, in NativeErrorDetail detail)
    {
        int raw = status & 255;
        var kind = Enum.IsDefined((ErrorKind)raw) ? (ErrorKind)raw : ErrorKind.UnknownError;
        int? position = (status >> 8) > 0 ? (status >> 8) - 1 : null;
        string field;
        string reason;
        fixed (NativeErrorDetail* d = &detail)
        {
            field = Text(d->Field, 32);
            reason = Text(d->Reason, 128);
        }

        string where = position is null ? string.Empty : $" at input {position}";
        string named = field.Length == 0 ? string.Empty : $" ({field})";
        string why = reason.Length == 0 ? string.Empty : $": {reason}";
        return new FluidParticlesException($"{kind}{where}{named}{why}", kind, position, field,
            reason, detail.Set, detail.Expected, detail.Found, detail.Index, detail.ExpectedValue,
            detail.FoundValue);
    }

    private static unsafe string Text(byte* start, int length)
    {
        int end = 0;
        while (end < length && start[end] != 0)
        {
            end++;
        }

        return Encoding.UTF8.GetString(start, end);
    }
}
