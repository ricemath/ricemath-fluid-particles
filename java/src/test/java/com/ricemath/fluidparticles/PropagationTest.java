package com.ricemath.fluidparticles;

import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;

/** Acceptance checks for the Java Propagate methods. */
public final class PropagationTest {
    private PropagationTest() {}

    private static final double[] V = {2.0, 0.01, 1000.0, 0.001};

    // Given exact and independent inputs, when propagation runs, then the standard deviation follows the gradient.
    static void independentAndExact() {
        double[] u = {0.1, 0.0001, 10.0, 0.00001};
        var r = Propagation.particleReynoldsNumberPropagate(V, u, null);
        double nominal = FluidParticles.particleReynoldsNumber(V[0], V[1], V[2], V[3]);
        BindingTest.check(r.getValue() == nominal, "nominal equals plain call");
        double[] g = r.getGradient();
        BindingTest.check(g.length == 4 && Math.abs(g[0] - nominal / V[0]) < 1e-9 * nominal, "gradient order");
        BindingTest.check(Math.abs(g[3] + nominal / V[3]) < 1e-9 * nominal / V[3], "gradient sign");
        double sum = 0;
        for (int i = 0; i < 4; i++) sum += g[i] * g[i] * u[i] * u[i];
        BindingTest.check(Math.abs(r.getStdDev() - Math.sqrt(sum)) <= 1e-9 * r.getStdDev(), "independent variance");
        double[][] identity = new double[4][4];
        for (int i = 0; i < 4; i++) identity[i][i] = 1.0;
        var same = Propagation.particleReynoldsNumberPropagate(V, u, identity);
        BindingTest.check(same.getStdDev() == r.getStdDev(), "omitted matrix is the identity");
        var exact = Propagation.particleReynoldsNumberPropagate(V, new double[4], null);
        BindingTest.check(exact.getStdDev() == 0.0, "all exact gives zero deviation");
        var one = Propagation.particleReynoldsNumberPropagate(V, new double[] {0.1, 0, 0, 0}, null);
        BindingTest.check(Math.abs(one.getStdDev() - Math.abs(g[0]) * 0.1) <= 1e-9 * one.getStdDev(), "zeros add nothing");
    }

    // Given correlated inputs, when propagation runs, then the variance has the cross terms.
    static void correlated() {
        double[] u = {0.1, 0.0001, 10.0, 0.00001};
        double[][] r = {{1, 0.5, 0, 0}, {0.5, 1, 0, -0.3}, {0, 0, 1, 0}, {0, -0.3, 0, 1}};
        var res = Propagation.particleReynoldsNumberPropagate(V, u, r);
        double[] g = res.getGradient();
        double sum = 0;
        for (int i = 0; i < 4; i++) for (int j = 0; j < 4; j++) sum += g[i] * g[j] * u[i] * u[j] * r[i][j];
        BindingTest.check(Math.abs(res.getStdDev() - Math.sqrt(sum)) <= 1e-9 * res.getStdDev(), "correlated variance");
    }

    static final class Count extends Handler {
        final List<LogRecord> records = new ArrayList<>();
        @Override public void publish(LogRecord record) { if (record.getLevel() == Level.WARNING) records.add(record); }
        @Override public void flush() {}
        @Override public void close() {}
    }

    // Given an input near its limit, when propagation runs, then the result is full, names the input and logs once.
    static void nearLimit() {
        var logger = java.util.logging.Logger.getLogger("com.ricemath.fluidparticles");
        var count = new Count();
        logger.addHandler(count);
        var r = Propagation.stokesDragCoefficientPropagate(new double[] {0.9}, new double[] {0.1}, null);
        logger.removeHandler(count);
        BindingTest.check(r.isAvailable() && r.getStdDev() > 0, "full result");
        BindingTest.check(r.warnings().size() == 1 && r.warnings().get(0).kind().equals("near_limit")
            && r.warnings().get(0).where().equals("re"), "warning names the input");
        BindingTest.check(r.toString().contains("near_limit") && r.toString().contains("re"), "toString names it");
        BindingTest.check(count.records.size() == 1, "exactly one WARNING, saw " + count.records.size());
        logger.addHandler(count);
        var plain = Propagation.stokesDragCoefficientPropagate(new double[] {0.5}, new double[] {0.01}, null);
        logger.removeHandler(count);
        BindingTest.check(plain.warnings().isEmpty() && count.records.size() == 1, "no log without warning");
        BindingTest.check(plain.getValue() == FluidParticles.stokesDragCoefficient(0.5), "plain call unchanged");
    }

    static void expect(FluidParticlesException.Kind kind, Runnable call, String what) {
        try {
            call.run();
        } catch (FluidParticlesException ex) {
            BindingTest.check(ex.kind() == kind, what + ": kind " + ex.kind());
            return;
        }
        throw new AssertionError(what + ": no exception");
    }

    // Given invalid inputs, when propagation runs, then the binding exception has the matching kind.
    static void errors() {
        expect(FluidParticlesException.Kind.OUT_OF_RANGE,
            () -> Propagation.stokesDragCoefficientPropagate(new double[] {2.0}, new double[] {0.1}, null), "range");
        expect(FluidParticlesException.Kind.BAD_STD_DEV,
            () -> Propagation.stokesDragCoefficientPropagate(new double[] {0.5}, new double[] {-1.0}, null), "std dev");
        expect(FluidParticlesException.Kind.BAD_CORRELATION,
            () -> Propagation.stokesDragCoefficientPropagate(new double[] {0.5}, new double[] {0.1}, new double[][] {{2.0}}),
            "correlation");
        expect(FluidParticlesException.Kind.BAD_CORRELATION,
            () -> Propagation.stokesDragCoefficientPropagate(new double[] {0.5}, new double[] {0.1}, new double[2][2]),
            "shape");
        expect(FluidParticlesException.Kind.INVALID_INPUT,
            () -> Propagation.stokesDragCoefficientPropagate(new double[] {0.5, 1.0}, new double[] {0.1}, null), "length");
    }

    /** Run the checks. @param args unused */
    public static void main(String[] args) {
        independentAndExact();
        correlated();
        nearLimit();
        errors();
        System.out.println("propagation: ok");
    }
}
