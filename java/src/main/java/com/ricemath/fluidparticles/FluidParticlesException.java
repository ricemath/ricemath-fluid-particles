package com.ricemath.fluidparticles;

import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.*;

/** A rejected native call, with a copy of its caller-owned C error detail. */
public final class FluidParticlesException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** Native error categories, in C ABI order. */
    public enum Kind {
        /** Success. */ OK,
        /** Invalid argument. */ INVALID_INPUT,
        /** Outside the correlation range. */ OUT_OF_RANGE,
        /** No finite result. */ NO_VALUE,
        /** Solver failed. */ NO_CONVERGENCE,
        /** Missing native pointer. */ NULL_POINTER,
        /** Native panic caught at the boundary. */ PANIC,
        /** Unrecognized category. */ UNKNOWN_ERROR,
        /** A standard deviation is negative, infinite or NaN. */ BAD_STD_DEV,
        /** A correlation is not valid. */ BAD_CORRELATION,
        /** No output is available. */ UNAVAILABLE;

        static Kind of(int code) {
            int kind = code & 255;
            return kind < values().length ? values()[kind] : UNKNOWN_ERROR;
        }
    }

    /** A value copy of all C error detail fields. Unsigned counts use Java long bits.
     * @param code encoded native status
     * @param set validity bits (1 expected, 2 found, 4 index, 8 expectedValue, 16 foundValue)
     * @param expected expected count
     * @param found found count
     * @param index failing index
     * @param expectedValue expected numeric value
     * @param foundValue observed numeric value
     * @param field core field name
     * @param reason explanation
     */
    public record Detail(int code, int set, long expected, long found, long index,
                         double expectedValue, double foundValue, String field, String reason) implements java.io.Serializable {}

    /** The detached native error data. */
    private final Detail detail;

    FluidParticlesException(MemorySegment memory) {
        this(new Detail(memory.get(JAVA_INT, 0), memory.get(JAVA_INT, 4),
            memory.get(JAVA_LONG, 8), memory.get(JAVA_LONG, 16), memory.get(JAVA_LONG, 24),
            memory.get(JAVA_DOUBLE, 32), memory.get(JAVA_DOUBLE, 40),
            memory.asSlice(48, 32).getString(0), memory.asSlice(80, 128).getString(0)));
    }

    /** Binding-side error with no native detail.
     * @param kind error category
     * @param field name of the offending input or output
     * @param reason explanation */
    FluidParticlesException(Kind kind, String field, String reason) {
        this(new Detail(kind.ordinal(), 0, 0, 0, 0, 0, 0, field, reason));
    }

    private FluidParticlesException(Detail detail) {
        super(Kind.of(detail.code()) + " at argument " + ((detail.code() >>> 8) - 1)
            + ": " + detail.field() + ": " + detail.reason());
        this.detail = detail;
    }

    /** Error category.
     * @return the native kind */
    public Kind kind() { return Kind.of(detail.code()); }
    /** Error fields copied before the arena closes.
     * @return all native fields */
    public Detail detail() { return detail; }
    /** Zero-based C argument position, or -1 if absent.
     * @return argument position */
    public int position() { return (detail.code() >>> 8) - 1; }
}
