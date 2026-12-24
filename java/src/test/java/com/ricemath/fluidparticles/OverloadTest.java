package com.ricemath.fluidparticles;

import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;

/** Acceptance checks for the Measured overloads of the plain methods. */
public final class OverloadTest {
    private OverloadTest() {}

    private static double[] numbers(String cell) {
        return Arrays.stream(cell.split(",")).mapToDouble(Double::parseDouble).toArray();
    }

    private static boolean near(double got, double want) {
        return Math.abs(got - want) <= 1e-9 * Math.max(Math.abs(want), 1e-300) + 1e-300;
    }

    // Given the reference table, when each overload runs, then value, deviation and gradient agree and the
    // nominal value has the bits of the plain call.
    static void replay(String table) throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of(table))) {
            if (line.startsWith("#")) continue;
            String[] c = line.split("\t");
            if (!c[0].endsWith("_propagate")) continue;
            double[] v = numbers(c[1]);
            double[] u = numbers(c[2]);
            String name = BindingTest.camel(c[0].substring(0, c[0].length() - "_propagate".length()));
            Class<?>[] measured = new Class<?>[v.length];
            Class<?>[] plain = new Class<?>[v.length];
            Object[] margs = new Object[v.length];
            Object[] pargs = new Object[v.length];
            Arrays.fill(measured, Measured.class);
            Arrays.fill(plain, double.class);
            for (int i = 0; i < v.length; i++) {
                margs[i] = new Measured(v[i], u[i]);
                pargs[i] = v[i];
            }
            Method m = FluidParticles.class.getMethod(name, measured);
            Method p = FluidParticles.class.getMethod(name, plain);
            BindingTest.check(m.getReturnType() == MeasuredResult.class && p.getReturnType() == double.class,
                "return types of " + name);
            var r = (MeasuredResult) m.invoke(null, margs);
            BindingTest.check(r.isAvailable(), name + " unavailable");
            BindingTest.check(near(r.getValue(), Double.parseDouble(c[3])), name + " value");
            BindingTest.check(near(r.getStdDev(), Double.parseDouble(c[5])), name + " stdDev");
            double[] g = numbers(c[4]);
            BindingTest.check(r.getGradient().length == g.length, name + " gradient length");
            for (int i = 0; i < g.length; i++) BindingTest.check(near(r.getGradient()[i], g[i]), name + " gradient " + i);
            double nominal = (Double) p.invoke(null, pargs);
            BindingTest.check(Double.doubleToRawLongBits(nominal) == Double.doubleToRawLongBits(r.getValue()),
                name + " nominal bits");
            rows++;
        }
        BindingTest.check(rows > 0, "no reference rows");
        System.out.println("overloads: replayed " + rows + " rows");
    }

    // Given plain double, float and mixed callers, when they compile, then no cast is needed and the types stay.
    static void plainCallers() {
        double d = FluidParticles.particleReynoldsNumber(2.0, 0.01, 1000.0, 0.001);
        float f = FluidParticles.particleReynoldsNumber(2.0f, 0.01f, 1000.0f, 0.001f);
        double mixed = FluidParticles.particleReynoldsNumber(2, 0.01f, 1000.0, 0.001);
        BindingTest.check(d > 0 && f > 0 && mixed > 0, "plain callers");
        BindingTest.check(Double.doubleToRawLongBits(mixed)
            == Double.doubleToRawLongBits(FluidParticles.particleReynoldsNumber(2.0, (double) 0.01f, 1000.0, 0.001)),
            "mixed widening unchanged");
        var exact = FluidParticles.particleReynoldsNumber(Measured.exact(2.0), Measured.exact(0.01),
            Measured.exact(1000.0), Measured.exact(0.001));
        BindingTest.check(exact.getValue() == d && exact.getStdDev() == 0.0, "exact input gives plain value, zero deviation");
    }

    // Given an input near its limit or out of range, when the overload runs, then the warning or exception follows.
    static void warningsAndErrors() {
        var r = FluidParticles.stokesDragCoefficient(new Measured(0.9, 0.1));
        BindingTest.check(r.warnings().size() == 1 && r.warnings().get(0).kind().equals("near_limit")
            && r.warnings().get(0).where().equals("re"), "near_limit names the input");
        PropagationTest.expect(FluidParticlesException.Kind.OUT_OF_RANGE,
            () -> FluidParticles.stokesDragCoefficient(Measured.exact(2.0)), "range");
        PropagationTest.expect(FluidParticlesException.Kind.BAD_STD_DEV,
            () -> FluidParticles.stokesDragCoefficient(new Measured(0.5, -1.0)), "std dev");
    }

    /** Run the checks.
     * @param args the reference table path
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        plainCallers();
        warningsAndErrors();
        replay(args.length > 0 ? args[0] : "tests/data/uncertain_reference.tsv");
        System.out.println("overloads: ok");
    }
}
