package com.ricemath.fluidparticles;

import java.io.IOException;
import java.lang.foreign.*;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.ConcurrentHashMap;
import static java.lang.foreign.ValueLayout.*;

/** Internal native loader and confined-call machinery. */
final class Native {
    static final Linker LINKER = Linker.nativeLinker();
    static final SymbolLookup LIBRARY = load();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static final String PROPERTY = "ricemath.fluid-particles.lib";
    private static final String BASENAME = "ricemath_fluid_particles_capi";

    private Native() {}

    private static SymbolLookup load() {
        String file = System.mapLibraryName(BASENAME);
        String chosen = System.getProperty(PROPERTY);
        if (chosen == null || chosen.isBlank()) chosen = System.getenv("RICEMATH_FLUID_PARTICLES_LIB");
        try {
            if (chosen != null && !chosen.isBlank()) {
                System.load(Path.of(chosen).toAbsolutePath().toString());
            } else {
                String platform = platform();
                try (var input = Native.class.getResourceAsStream("/native/" + platform + "/" + file)) {
                    if (input != null) {
                        Path directory = Files.createTempDirectory("ricemath-fluidparticles-");
                        // POSIX uses owner-only access; other platforms inherit the user's private temp ACL.
                        if (Files.getFileStore(directory).supportsFileAttributeView("posix")) {
                            Files.setPosixFilePermissions(directory,
                                java.nio.file.attribute.PosixFilePermissions.fromString("rwx------"));
                        }
                        Path extracted = directory.resolve(file);
                        Arena lifetime = Arena.ofShared();
                        try {
                            Files.copy(input, extracted);
                            SymbolLookup lookup = packedLookup(extracted, lifetime);
                            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                                lifetime.close(); // Unload before deletion, including on Windows.
                                cleanup(extracted, directory);
                            }, "ricemath-native-cleanup"));
                            return lookup;
                        } catch (IOException | RuntimeException | Error failure) {
                            lifetime.close();
                            cleanup(extracted, directory);
                            throw failure;
                        }
                    }
                }
                System.loadLibrary(BASENAME);
            }
            return SymbolLookup.loaderLookup();
        } catch (IOException | UnsatisfiedLinkError | RuntimeException failure) {
            var error = new UnsatisfiedLinkError("Cannot load " + file + " for " + platform() + "; set -D" + PROPERTY
                + "=/absolute/path/" + file + " or RICEMATH_FLUID_PARTICLES_LIB. " + failure.getMessage());
            error.initCause(failure);
            throw error;
        }
    }

    static String platform() {
        String os = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT);
        os = os.startsWith("windows") ? "windows"
            : os.startsWith("mac") || os.equals("darwin") ? "macos"
            : os.startsWith("linux") ? "linux" : os.replaceAll("[^a-z0-9]", "");
        String arch = System.getProperty("os.arch").toLowerCase(java.util.Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch;
        };
        return os + "-" + arch;
    }

    @SuppressWarnings("restricted") // The packed C library has the same ABI as the explicit override.
    private static SymbolLookup packedLookup(Path file, Arena lifetime) {
        return SymbolLookup.libraryLookup(file, lifetime);
    }

    private static void cleanup(Path file, Path directory) {
        try {
            Files.deleteIfExists(file);
            Files.deleteIfExists(directory);
        } catch (IOException failure) {
            directory.toFile().deleteOnExit();
            file.toFile().deleteOnExit();
        }
    }

    // FFM requires restricted downcalls; layouts are fixed by the typed wrappers.
    @SuppressWarnings("restricted")
    static MethodHandle handle(String name, MemoryLayout result, MemoryLayout... inputs) {
        return HANDLES.computeIfAbsent(name, key -> LINKER.downcallHandle(
            LIBRARY.find("rm_fluidparticles_" + key).orElseThrow(
                () -> new UnsatisfiedLinkError("Missing C symbol: " + key)),
            FunctionDescriptor.of(result, inputs)));
    }

    static Object invoke(MethodHandle handle, List<Object> args) {
        try {
            return handle.invokeWithArguments(args);
        } catch (RuntimeException | Error failure) {
            throw failure;
        } catch (Throwable failure) {
            throw new IllegalStateException("Cannot invoke native function", failure);
        }
    }

    static Number scalar(String name, boolean single, Object... args) {
        try (Arena arena = Arena.ofConfined()) {
            return scalarIn(arena, name, single, args);
        }
    }

    static Number scalarIn(Arena arena, String name, boolean single, Object... args) {
        MemoryLayout numeric = single ? JAVA_FLOAT : JAVA_DOUBLE;
        MemorySegment out = arena.allocate(numeric);
        MemorySegment detail = arena.allocate(208, 8);
        var values = new ArrayList<Object>(List.of(args));
        var layouts = new ArrayList<MemoryLayout>();
        for (Object arg : args) {
            layouts.add(arg instanceof Integer ? JAVA_INT : arg instanceof Float ? JAVA_FLOAT
                : arg instanceof Double ? JAVA_DOUBLE : ADDRESS);
        }
        values.add(out);
        values.add(detail);
        layouts.add(ADDRESS);
        layouts.add(ADDRESS);
        int status = (Integer) invoke(handle(name, JAVA_INT, layouts.toArray(MemoryLayout[]::new)), values);
        if (status != 0) throw new FluidParticlesException(detail);
        // Separate returns avoid Java's conditional numeric promotion of Float to Double.
        if (single) return out.get(JAVA_FLOAT, 0);
        return out.get(JAVA_DOUBLE, 0);
    }

    static Object motionIn(Arena arena, String name, boolean single, Object... inputs) {
        var args = new ArrayList<Object>();
        var layouts = new ArrayList<MemoryLayout>();
        for (Object input : inputs) {
            if (input instanceof double[] values) {
                args.add(arena.allocateFrom(JAVA_DOUBLE, values)); layouts.add(ADDRESS);
            } else if (input instanceof float[] values) {
                args.add(arena.allocateFrom(JAVA_FLOAT, values)); layouts.add(ADDRESS);
            } else {
                args.add(input);
                layouts.add(input instanceof Long ? JAVA_LONG : input instanceof Float ? JAVA_FLOAT
                    : input instanceof Double ? JAVA_DOUBLE : ADDRESS);
            }
        }
        boolean vector = name.startsWith("particle_trajectory_step");
        MemorySegment out = arena.allocate(single ? JAVA_FLOAT : JAVA_DOUBLE, vector ? 4 : 1);
        MemorySegment detail = arena.allocate(208, 8);
        args.add(out); args.add(detail); layouts.add(ADDRESS); layouts.add(ADDRESS);
        int status = (Integer) invoke(handle(name, JAVA_INT, layouts.toArray(MemoryLayout[]::new)), args);
        if (status != 0) throw new FluidParticlesException(detail);
        if (vector) return single ? out.toArray(JAVA_FLOAT) : out.toArray(JAVA_DOUBLE);
        if (single) return out.get(JAVA_FLOAT, 0);
        return out.get(JAVA_DOUBLE, 0);
    }

    private static final System.Logger LOG = System.getLogger("com.ricemath.fluidparticles");

    /** Call one C `_propagate` function; one WARNING is logged when the result has a near_limit note. */
    static MeasuredResult propagate(String name, String[] inputs, double[] values, double[] stdDevs,
                                    double[][] correlation) {
        int n = inputs.length;
        if (values == null || stdDevs == null || values.length != n || stdDevs.length != n) {
            throw new FluidParticlesException(FluidParticlesException.Kind.INVALID_INPUT,
                values == null || values.length != n ? "values" : "std_devs", "expected " + n + " entries");
        }
        if (correlation != null) {
            boolean square = correlation.length == n;
            for (int i = 0; square && i < n; i++) square = correlation[i] != null && correlation[i].length == n;
            if (!square) {
                throw new FluidParticlesException(FluidParticlesException.Kind.BAD_CORRELATION, "correlation",
                    "expected a " + n + " by " + n + " matrix");
            }
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment v = arena.allocateFrom(JAVA_DOUBLE, values);
            MemorySegment s = arena.allocateFrom(JAVA_DOUBLE, stdDevs);
            MemorySegment c = MemorySegment.NULL;
            if (correlation != null) {
                c = arena.allocate(JAVA_DOUBLE, (long) n * n);
                for (int i = 0; i < n; i++) {
                    for (int j = 0; j < n; j++) c.setAtIndex(JAVA_DOUBLE, (long) i * n + j, correlation[i][j]);
                }
            }
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment gradient = arena.allocate(JAVA_DOUBLE, n);
            MemorySegment detail = arena.allocate(208, 8);
            int status = (Integer) invoke(handle(name + "_propagate", JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS,
                ADDRESS, ADDRESS), List.of(v, s, c, out, gradient, detail));
            if (status != 0) throw new FluidParticlesException(detail);
            int note = out.get(JAVA_INT, 16);
            var warnings = new ArrayList<MeasuredResult.Warning>();
            if ((note & 255) == 1) {
                int at = (note >>> 8) - 1;
                warnings.add(new MeasuredResult.Warning("near_limit", at >= 0 && at < n ? inputs[at] : name));
            }
            MeasuredResult result = MeasuredResult.of(name, out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8),
                gradient.toArray(JAVA_DOUBLE), warnings);
            if (!warnings.isEmpty()) LOG.log(System.Logger.Level.WARNING, "{0}: {1}", name, warnings.get(0));
            return result;
        }
    }

    // C returns static NUL-terminated strings; reinterpret is needed to read them.
    @SuppressWarnings("restricted")
    static String text(String name, Object... args) {
        MemoryLayout[] layouts = new MemoryLayout[args.length];
        java.util.Arrays.fill(layouts, JAVA_INT);
        MemorySegment value = (MemorySegment) invoke(handle(name, ADDRESS, layouts), List.of(args));
        return value.reinterpret(4096).getString(0);
    }
}
