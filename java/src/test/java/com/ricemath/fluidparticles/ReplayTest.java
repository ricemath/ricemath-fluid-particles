package com.ricemath.fluidparticles;

import java.lang.foreign.*;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.*;
import java.util.concurrent.*;
import java.util.regex.Pattern;
import static java.lang.foreign.ValueLayout.*;

/** Fixture replay, native parity, error, callback and thread acceptance checks. */
public final class ReplayTest {
    private ReplayTest() {}

    private static Object call(String name, boolean single, double[] inputs) throws Exception {
        boolean callback = name.equals("terminal_velocity") || name.equals("terminal_reynolds_number");
        var values = new ArrayList<Object>();
        var types = new ArrayList<Class<?>>();
        int start = 0;
        if (callback) {
            int law = (int) inputs[0];
            if (single) {
                float shape = (float) inputs[1];
                values.add((FluidParticles.DragFunctionF32) re -> FluidParticles.dragCoefficient(law, shape, re));
                types.add(FluidParticles.DragFunctionF32.class);
            } else {
                double shape = inputs[1];
                values.add((FluidParticles.DragFunction) re -> FluidParticles.dragCoefficient(law, shape, re));
                types.add(FluidParticles.DragFunction.class);
            }
            start = 2;
        }
        for (int i = start; i < inputs.length; i++) {
            if (i == 0 && (name.equals("drag_coefficient") || name.equals("settling_velocity"))) {
                values.add((int) inputs[i]); types.add(int.class);
            } else if (single) {
                values.add((float) inputs[i]); types.add(float.class);
            } else {
                values.add(inputs[i]); types.add(double.class);
            }
        }
        try {
            return FluidParticles.class.getMethod(BindingTest.camel(name), types.toArray(Class<?>[]::new))
                .invoke(null, values.toArray());
        } catch (InvocationTargetException failure) {
            if (failure.getCause() instanceof RuntimeException error) throw error;
            if (failure.getCause() instanceof Error error) throw error;
            throw failure;
        }
    }

    // Given native reference rows, when Java replays them, then bits, statuses and fields agree.
    static void replay(Path file) throws Exception {
        int count = 0;
        int end = -1;
        var seen = new HashSet<String>();
        for (String line : Files.readAllLines(file)) {
            BindingTest.check(end < 0, "record after END");
            if (line.startsWith("END ")) { end = Integer.parseInt(line.substring(4)); continue; }
            String[] row = line.split("\t");
            BindingTest.check(row.length == 8 && row[0].equals("R"), "invalid reference row");
            boolean single = row[1].equals("f32");
            BindingTest.check(single || row[1].equals("f64"), "unknown precision");
            double[] inputs = Arrays.stream(row[4].split(","))
                .mapToDouble(bits -> Double.longBitsToDouble(Long.parseUnsignedLong(bits, 16))).toArray();
            int expectedStatus = Integer.parseInt(row[5]);
            try {
                double value = ((Number) call(row[2], single, inputs)).doubleValue();
                BindingTest.check(expectedStatus == 0, "missing error: " + line);
                BindingTest.check(Double.doubleToRawLongBits(value) == Long.parseUnsignedLong(row[6], 16), "result bits: " + line);
            } catch (FluidParticlesException error) {
                BindingTest.check(error.detail().code() == expectedStatus, "error code: " + line + " got " + error);
                BindingTest.check(error.detail().field().equals(row[7].equals("-") ? "" : row[7]), "error field: " + line);
            }
            count++;
            seen.add(row[1] + ":" + row[2]);
        }
        BindingTest.check(count == end && count == 4822 && seen.size() == 130, "incomplete reference replay");
        System.out.println("replay: " + count + " rows, identical bits and error fields");
    }

    // Given every scalar ABI entry, when called directly and through Java, then results agree.
    // This also exercises later functions absent from the native fixture result stream.
    @SuppressWarnings("restricted") // Test-only independent FFM calls use header-derived layouts.
    static void nativeParity() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_fluidparticles.h"));
        var matcher = Pattern.compile("(?m)^int32_t rm_fluidparticles_(\\w+)\\((.*)\\);").matcher(header);
        SymbolLookup symbols = Native.LIBRARY;
        int count = 0;
        while (matcher.find()) {
            String name = matcher.group(1), params = matcher.group(2);
            if (!params.endsWith("*detail") || params.contains("drag_fn") || params.contains("const double *") || params.contains("const float *")) continue;
            // The forms of this language come with its own task: skip the ratio and integer forms.
            if (name.endsWith("_ratio") || name.endsWith("_i64") || params.contains("rm_ratio") || params.contains("int64_t")) continue;
            boolean single = name.endsWith("_f32");
            String base = name.replaceFirst("_f32$", "");
            var layouts = new ArrayList<MemoryLayout>();
            var args = new ArrayList<Object>();
            var types = new ArrayList<Class<?>>();
            for (String part : params.split(",")) {
                part = part.trim();
                if (part.contains("*out") || part.contains("*detail")) break;
                String field = part.substring(part.lastIndexOf(' ') + 1);
                double value = switch (field) {
                    case "law" -> 0;
                    case "re", "ar", "wall_ratio", "velocity", "v0", "v_terminal" -> 0.1;
                    case "diameter", "curvature_radius" -> 0.0001;
                    case "rho_particle" -> 2650;
                    case "rho_fluid" -> 1000;
                    case "mu", "mu_particle", "consistency" -> 0.001;
                    case "g" -> 9.81;
                    case "voidage", "voidage0" -> 0.4;
                    case "surface_tension" -> 0.07;
                    case "sphericity", "crosswise_sphericity", "circularity", "diameter_ratio" -> 0.8;
                    default -> 1;
                };
                if (part.startsWith("int32_t")) { layouts.add(JAVA_INT); args.add((int) value); types.add(int.class); }
                else if (single) { layouts.add(JAVA_FLOAT); args.add((float) value); types.add(float.class); }
                else { layouts.add(JAVA_DOUBLE); args.add(value); types.add(double.class); }
            }
            Method method = FluidParticles.class.getMethod(BindingTest.camel(base), types.toArray(Class<?>[]::new));
            Object[] javaArgs = args.toArray();
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment output = arena.allocate(single ? JAVA_FLOAT : JAVA_DOUBLE);
                MemorySegment detail = arena.allocate(208, 8);
                layouts.add(ADDRESS); layouts.add(ADDRESS); args.add(output); args.add(detail);
                var handle = Linker.nativeLinker().downcallHandle(symbols.find("rm_fluidparticles_" + name).orElseThrow(),
                    FunctionDescriptor.of(JAVA_INT, layouts.toArray(MemoryLayout[]::new)));
                int status;
                try { status = (Integer) handle.invokeWithArguments(args); }
                catch (Throwable failure) { throw new AssertionError(name, failure); }
                try {
                    double actual = ((Number) method.invoke(null, javaArgs)).doubleValue();
                    double expected = single ? output.get(JAVA_FLOAT, 0) : output.get(JAVA_DOUBLE, 0);
                    BindingTest.check(status == 0 && Double.doubleToRawLongBits(actual) == Double.doubleToRawLongBits(expected), name);
                } catch (InvocationTargetException failure) {
                    BindingTest.check(failure.getCause() instanceof FluidParticlesException, name + ": " + failure);
                    var error = (FluidParticlesException) failure.getCause();
                    BindingTest.check(status != 0 && error.detail().code() == status, name + " status");
                }
            }
            count++;
        }
        BindingTest.check(count > 100, "empty native parity check");
        System.out.println("native parity: " + count + " scalar entry points");
    }

    // Given rejected inputs, when called, then complete error detail survives arena closure.
    static void errors() {
        try { FluidParticles.stokesDragCoefficient(-1.0); throw new AssertionError("missing invalid-input error"); }
        catch (FluidParticlesException error) {
            BindingTest.check(error.kind() == FluidParticlesException.Kind.INVALID_INPUT && error.position() == 0, "kind/position");
            var d = error.detail();
            BindingTest.check(d.field().equals("re") && !d.reason().isEmpty() && error.getMessage().contains(d.reason()), "texts");
            BindingTest.check(d.set() == 0 && d.expected() == 0 && d.found() == 0 && d.index() == 0
                && d.expectedValue() == 0 && d.foundValue() == 0, "numeric details");
        }
        try { FluidParticles.stokesDragCoefficient(2.0f); throw new AssertionError("missing range error"); }
        catch (FluidParticlesException error) { BindingTest.check(error.kind() == FluidParticlesException.Kind.OUT_OF_RANGE, "range kind"); }
        BindingTest.check(FluidParticles.stokesDragCoefficient(0.5) == 48.0, "process remains usable");
        BindingTest.check(FluidParticles.errorKind(257) == FluidParticlesException.Kind.INVALID_INPUT
            && FluidParticles.errorKindName(257).equals("invalid_input"), "status utilities");
        System.out.println("errors: complete details and continued execution");
    }

    // Given failing callbacks, when solving, then the same exception returns only in Java.
    static void callbacks() {
        var marker = new IllegalArgumentException("callback marker");
        int[] calls = {0};
        FluidParticles.DragFunction broken = re -> { calls[0]++; throw marker; };
        try { FluidParticles.terminalReynoldsNumber(broken, 1.0, 1.0); throw new AssertionError("callback swallowed"); }
        catch (IllegalArgumentException error) { BindingTest.check(error == marker && calls[0] == 1, "callback identity/count"); }
        FluidParticles.DragFunctionF32 brokenFloat = re -> { throw marker; };
        try { FluidParticles.terminalVelocity(brokenFloat, 0.0001f, 2650f, 1000f, 0.001f, 9.81f, 1f); throw new AssertionError("float callback swallowed"); }
        catch (IllegalArgumentException error) { BindingTest.check(error == marker, "float callback identity"); }
        try { FluidParticles.terminalReynoldsNumber(brokenFloat, 1.0f, 1.0f); throw new AssertionError("float Reynolds callback swallowed"); }
        catch (IllegalArgumentException error) { BindingTest.check(error == marker, "float Reynolds callback identity"); }
        try { FluidParticles.terminalVelocity(broken, 0.0001, 2650.0, 1000.0, 0.001, 9.81, 1.0); throw new AssertionError("double velocity callback swallowed"); }
        catch (IllegalArgumentException error) { BindingTest.check(error == marker, "double velocity callback identity"); }
        try { FluidParticles.terminalReynoldsNumber((FluidParticles.DragFunction) r -> Double.POSITIVE_INFINITY, 1.0, 1.0); throw new AssertionError("nonfinite callback accepted"); }
        catch (FluidParticlesException error) { BindingTest.check(error.kind() == FluidParticlesException.Kind.NO_VALUE, "nonfinite callback kind"); }
        var fatal = new AssertionError("callback error marker");
        try { FluidParticles.terminalReynoldsNumber((FluidParticles.DragFunction) r -> { throw fatal; }, 1.0, 1.0); throw new AssertionError("callback Error swallowed"); }
        catch (AssertionError error) { BindingTest.check(error == fatal, "callback Error identity"); }
        double re = FluidParticles.terminalReynoldsNumber((FluidParticles.DragFunction) r -> 24 / r, 1.0, 1.0);
        BindingTest.check(Math.abs(re - 1.0 / 18) < 1e-14, "successful callback");
        System.out.println("callbacks: successful solve and exception containment");
    }

    // Given four threads, when callbacks and failures overlap, then call state stays separate.
    static void threads() throws Exception {
        try (ExecutorService executor = Executors.newFixedThreadPool(4)) {
            var barrier = new CyclicBarrier(4);
            var futures = new ArrayList<Future<?>>();
            for (int i = 0; i < 4; i++) {
                int which = i;
                futures.add(executor.submit(() -> {
                try {
                    barrier.await(5, TimeUnit.SECONDS);
                    for (int j = 0; j < 30; j++) {
                        BindingTest.check(FluidParticles.stokesDragCoefficient(0.5) == 48, "thread value");
                        String field = switch (which) { case 0 -> "re"; case 1 -> "sphericity"; case 2 -> "mu"; default -> "diameter"; };
                        try {
                            switch (which) {
                                case 0 -> FluidParticles.stokesDragCoefficient(-1.0);
                                case 1 -> FluidParticles.ganserDragCoefficient(1.0, 1.5);
                                case 2 -> FluidParticles.archimedesNumber(1.0, 2.0, 1.0, 0.0, 9.81);
                                default -> FluidParticles.particleReynoldsNumber(1.0, 0.0, 1.0, 1.0);
                            }
                            throw new AssertionError("thread error missing");
                        } catch (FluidParticlesException error) {
                            BindingTest.check(error.detail().field().equals(field), "thread field: " + field);
                        }
                        FluidParticles.terminalReynoldsNumber((FluidParticles.DragFunction) r -> 24 / r, 1.0, 1.0);
                    }
                } catch (Exception failure) { throw new AssertionError(failure); }
                }));
            }
            for (Future<?> future : futures) future.get(15, TimeUnit.SECONDS);
        }
        System.out.println("threads: 4 concurrent callers");
    }

    /** Run all runtime checks. @param args native reference stream path @throws Exception on failure */
    public static void main(String[] args) throws Exception {
        errors(); callbacks(); threads(); replay(Path.of(args[0])); nativeParity();
    }
}
