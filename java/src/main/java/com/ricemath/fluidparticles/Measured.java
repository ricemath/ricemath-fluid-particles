package com.ricemath.fluidparticles;

/** A measured input: a value and its standard deviation.
 * @param value the nominal value
 * @param stdDev the standard deviation, finite and not negative */
public record Measured(double value, double stdDev) {
    /** Check the standard deviation. */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw new FluidParticlesException(FluidParticlesException.Kind.BAD_STD_DEV, "std_dev",
                "standard deviation must be finite and not negative");
        }
    }

    /** An input with no uncertainty.
     * @param x the value
     * @return the value with zero standard deviation */
    public static Measured exact(double x) { return new Measured(x, 0.0); }
}
