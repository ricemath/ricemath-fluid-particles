package com.ricemath.fluidparticles;

import java.util.List;

/** Acceptance checks for the measured input and result types. */
public final class MeasuredTest {
    private MeasuredTest() {}

    // Given a valid standard deviation, when Measured is built, then both arguments are kept.
    static void construct() {
        var m = new Measured(2.5, 0.5);
        BindingTest.check(m.value() == 2.5 && m.stdDev() == 0.5, "record keeps arguments");
        var e = Measured.exact(3.0);
        BindingTest.check(e.value() == 3.0 && e.stdDev() == 0.0, "exact has zero std_dev");
    }

    // Given a bad standard deviation, when Measured is built, then the exception names std_dev.
    static void reject() {
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            try {
                new Measured(1.0, bad);
                throw new AssertionError("accepted " + bad);
            } catch (FluidParticlesException ex) {
                BindingTest.check(ex.kind() == FluidParticlesException.Kind.BAD_STD_DEV, "kind");
                BindingTest.check(ex.detail().field().equals("std_dev"), "field");
            }
        }
    }

    // Given an available result with a warning, when read, then accessors and text name the input.
    static void available() {
        var r = MeasuredResult.of("cd", 1.5, 0.1, new double[] {0.2, 0.3},
            List.of(new MeasuredResult.Warning("near_limit", "reynolds")));
        BindingTest.check(r.isAvailable() && r.getValue() == 1.5 && r.getStdDev() == 0.1, "values");
        BindingTest.check(r.getGradient().length == 2, "gradient");
        BindingTest.check(r.warnings().get(0).toString().contains("reynolds"), "warning names input");
        BindingTest.check(r.toString().contains("near_limit") && r.toString().contains("reynolds"), "text");
    }

    // Given an unavailable output, when read, then the exception carries the name and reason.
    static void unavailable() {
        var r = MeasuredResult.unavailable("cd", "jump at seam");
        BindingTest.check(!r.isAvailable(), "not available");
        try {
            r.getValue();
            throw new AssertionError("read succeeded");
        } catch (FluidParticlesException ex) {
            BindingTest.check(ex.kind() == FluidParticlesException.Kind.UNAVAILABLE, "kind");
            BindingTest.check(ex.detail().field().equals("cd") && ex.detail().reason().equals("jump at seam"), "detail");
        }
    }

    /** Run the checks. @param args unused */
    public static void main(String[] args) {
        construct();
        reject();
        available();
        unavailable();
        System.out.println("measured: ok");
    }
}
