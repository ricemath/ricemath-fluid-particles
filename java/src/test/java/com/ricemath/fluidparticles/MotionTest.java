package com.ricemath.fluidparticles;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;

/** Given the generated motion rows, both precisions replay history and trajectories. */
public final class MotionTest {
    private MotionTest() {}
    private static void close(double got, double want, double tolerance) {
        BindingTest.check(Math.abs(got - want) <= tolerance * Math.max(Math.abs(want), 1e-12),
            "motion result " + got + " expected " + want);
    }

    /** Replay and reject malformed inputs. @param args unused @throws Exception on failure */
    public static void main(String[] args) throws Exception {
        int histories = 0, paths = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/x34.tsv"))) {
            String[] cells = line.split("\t");
            if (!cells[0].equals("basset") && !cells[0].equals("path")) continue;
            double[] a = Arrays.stream(cells[1].split(",")).mapToDouble(Double::parseDouble).toArray();
            float[] f = new float[a.length];
            for (int i = 0; i < a.length; i++) f[i] = (float) a[i];
            if (cells[0].equals("basset")) {
                double[] history = Arrays.copyOfRange(a, 4, a.length);
                double[] saved = history.clone();
                double want = Double.parseDouble(cells[2]);
                close(FluidParticles.bassetHistoryForce(history, a[0], a[1], a[2], a[3]), want, 1e-13);
                close(FluidParticles.bassetHistoryForce(Arrays.copyOfRange(f, 4, f.length), f[0], f[1], f[2], f[3]), want, 3e-5);
                BindingTest.check(Arrays.equals(history, saved), "history changed");
                histories++;
            } else {
                double[] state = new double[4];
                float[] small = new float[4];
                for (int i = 0; i < 2000; i++) {
                    double[] previous = state.clone();
                    double[] input = state;
                    state = FluidParticles.particleTrajectoryStep(FluidParticles::schillerNaumannDragCoefficient,
                        state, a[0], a[1], a[2], a[3], a[4], new double[]{a[5], a[6]}, a[7] / 2000);
                    BindingTest.check(Arrays.equals(input, previous), "state changed");
                    small = FluidParticles.particleTrajectoryStep(FluidParticles::schillerNaumannDragCoefficient,
                        small, f[0], f[1], f[2], f[3], f[4], new float[]{f[5], f[6]}, f[7] / 2000);
                }
                for (int i = 0; i < 4; i++) {
                    double want = Double.parseDouble(cells[i + 2]);
                    close(state[i], want, 1e-8); close(small[i], want, 2e-3);
                }
                paths++;
            }
        }
        BindingTest.check(histories == 3 && paths == 2, "motion rows omitted");
        try {
            FluidParticles.bassetHistoryForce(new double[]{0}, 1, 1, 1, 1);
            throw new AssertionError("short history accepted");
        } catch (FluidParticlesException expected) { BindingTest.check(expected.getMessage().contains("relative_velocity"), "history detail"); }
        try {
            FluidParticles.bassetHistoryForce(new float[]{0, Float.NaN, 0}, 1, 1, 1, 1);
            throw new AssertionError("NaN history accepted");
        } catch (FluidParticlesException expected) { BindingTest.check(expected.getMessage().contains("relative_velocity"), "NaN detail"); }
        try {
            FluidParticles.particleTrajectoryStep((FluidParticles.DragFunction) re -> 1,
                new double[3], 1, 1, 1, 1, 1, new double[2], 1);
            throw new AssertionError("short state accepted");
        } catch (IllegalArgumentException expected) { BindingTest.check(expected.getMessage().contains("state"), "shape detail"); }
        var sentinel = new IllegalStateException("motion callback");
        try {
            FluidParticles.particleTrajectoryStep((FluidParticles.DragFunction) re -> { throw sentinel; },
                new double[4], 1, 2, 1, 1, 1, new double[]{1, 0}, 0.1);
            throw new AssertionError("callback exception lost");
        } catch (IllegalStateException expected) { BindingTest.check(expected == sentinel, "exception identity"); }
        System.out.println("motion: 3 histories, 2 trajectories, both precisions, input shapes and callback errors");
    }
}
