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
    private static final SymbolLookup LIBRARY = load();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static final String PROPERTY = "ricemath.fluid-particles.lib";
    private static final String BASENAME = "ricemath_fluid_particles_capi";

    private Native() {}

    private static SymbolLookup load() {
        String file = System.mapLibraryName(BASENAME);
        // Constants used here are literals because static initialization calls load first.
        String chosen = System.getProperty("ricemath.fluid-particles.lib");
        if (chosen == null || chosen.isBlank()) chosen = System.getenv("RICEMATH_FLUID_PARTICLES_LIB");
        try {
            if (chosen != null && !chosen.isBlank()) {
                System.load(Path.of(chosen).toAbsolutePath().toString());
            } else {
                String platform = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT)
                    .replaceAll("[^a-z0-9]", "") + "-" + System.getProperty("os.arch");
                boolean packed = false;
                for (String resource : List.of("/native/" + platform + "/" + file, "/" + file)) {
                    try (var input = Native.class.getResourceAsStream(resource)) {
                        if (input == null) continue;
                        Path extracted = Files.createTempFile("ricemath-fluidparticles-", "-" + file);
                        extracted.toFile().deleteOnExit();
                        Files.copy(input, extracted, java.nio.file.StandardCopyOption.REPLACE_EXISTING);
                        System.load(extracted.toAbsolutePath().toString());
                        packed = true;
                        break;
                    }
                }
                if (!packed) System.loadLibrary(BASENAME);
            }
            return SymbolLookup.loaderLookup();
        } catch (IOException | UnsatisfiedLinkError | RuntimeException failure) {
            var error = new UnsatisfiedLinkError("Cannot load " + file + "; set -D" + PROPERTY
                + "=/absolute/path/" + file + " or RICEMATH_FLUID_PARTICLES_LIB. " + failure.getMessage());
            error.initCause(failure);
            throw error;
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

    // C returns static NUL-terminated strings; reinterpret is needed to read them.
    @SuppressWarnings("restricted")
    static String text(String name, Object... args) {
        MemoryLayout[] layouts = new MemoryLayout[args.length];
        java.util.Arrays.fill(layouts, JAVA_INT);
        MemorySegment value = (MemorySegment) invoke(handle(name, ADDRESS, layouts), List.of(args));
        return value.reinterpret(4096).getString(0);
    }
}
