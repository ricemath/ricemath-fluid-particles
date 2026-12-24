package com.ricemath.fluidparticles;

import java.util.List;

/** An uncertainty result: nominal value, standard deviation, gradient and warnings, or an unavailable output.
 * @param name the output name
 * @param value the nominal value, NaN when unavailable
 * @param stdDev the standard deviation, NaN when unavailable
 * @param gradient the derivatives with respect to the inputs
 * @param warnings the warnings, each naming its input or seam
 * @param reason why the output is unavailable, or null when available */
public record MeasuredResult(String name, double value, double stdDev, double[] gradient,
                             List<Warning> warnings, String reason) {
    /** One warning.
     * @param kind the warning kind, such as near_limit
     * @param where the affected input or seam */
    public record Warning(String kind, String where) {
        @Override public String toString() { return kind + " at " + where; }
    }

    /** Copy the mutable parts. */
    public MeasuredResult {
        gradient = gradient == null ? new double[0] : gradient.clone();
        warnings = warnings == null ? List.of() : List.copyOf(warnings);
    }

    /** An available result.
     * @param name output name
     * @param value nominal value
     * @param stdDev standard deviation
     * @param gradient derivatives
     * @param warnings warnings
     * @return the result */
    public static MeasuredResult of(String name, double value, double stdDev, double[] gradient, List<Warning> warnings) {
        return new MeasuredResult(name, value, stdDev, gradient, warnings, null);
    }

    /** An unavailable output.
     * @param name output name
     * @param reason why no value exists
     * @return the result */
    public static MeasuredResult unavailable(String name, String reason) {
        return new MeasuredResult(name, Double.NaN, Double.NaN, null, null, reason);
    }

    /** Whether the output has a value.
     * @return true when available */
    public boolean isAvailable() { return reason == null; }

    private void require() {
        if (!isAvailable()) {
            throw new FluidParticlesException(FluidParticlesException.Kind.UNAVAILABLE, name, reason);
        }
    }

    /** The nominal value.
     * @return the value, or throws when unavailable */
    public double getValue() { require(); return value; }
    /** The standard deviation.
     * @return the standard deviation, or throws when unavailable */
    public double getStdDev() { require(); return stdDev; }
    /** The gradient.
     * @return a copy, or throws when unavailable */
    public double[] getGradient() { require(); return gradient.clone(); }

    /** The gradient.
     * @return a copy */
    @Override public double[] gradient() { return gradient.clone(); }

    @Override public String toString() {
        if (!isAvailable()) return name + " unavailable: " + reason;
        return name + "=" + value + " +/- " + stdDev + " gradient=" + java.util.Arrays.toString(gradient)
            + " warnings=" + warnings;
    }
}
