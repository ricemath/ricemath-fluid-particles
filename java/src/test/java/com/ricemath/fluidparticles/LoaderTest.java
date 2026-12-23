package com.ricemath.fluidparticles;

import java.io.File;
import java.nio.file.*;
import java.util.*;
import java.util.jar.*;
import java.util.concurrent.TimeUnit;

/** Fresh-process checks for the native library search order and useful failure messages. */
public final class LoaderTest {
    private LoaderTest() {}

    private static void run(String classpath, String libraryPath, String property, String environment,
                            boolean success, String... probeArgs) throws Exception {
        Path temporary = Files.createTempDirectory(Path.of("target/java"), "loader-private-");
        var command = new ArrayList<>(List.of(Path.of(System.getProperty("java.home"), "bin", "java").toString(),
            "--enable-native-access=ALL-UNNAMED", "-XX:-UsePerfData", "-Djava.library.path=" + libraryPath));
        command.add("-Djava.io.tmpdir=" + temporary.toAbsolutePath());
        if (property != null) command.add("-Dricemath.fluid-particles.lib=" + property);
        command.addAll(List.of("-cp", classpath, LoaderTest.class.getName(), "probe"));
        command.addAll(List.of(probeArgs));
        var builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_FLUID_PARTICLES_LIB");
        if (environment != null) builder.environment().put("RICEMATH_FLUID_PARTICLES_LIB", environment);
        Process process = builder.start();
        BindingTest.check(process.waitFor(10, TimeUnit.SECONDS), "loader probe timed out");
        try (var remaining = Files.list(temporary)) {
            BindingTest.check(remaining.findAny().isEmpty(), "extracted library was not removed");
        }
        Files.delete(temporary);
        String text = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        BindingTest.check((process.exitValue() == 0) == success, "loader outcome: " + text);
        if (success) BindingTest.check(text.contains("loaded: "), "version missing");
        if (probeArgs.length > 0) BindingTest.check(text.contains("linux-missing"), "platform missing: " + text);
        else if (!success) BindingTest.check(text.contains("ricemath.fluid-particles.lib")
            && text.contains(System.mapLibraryName("ricemath_fluid_particles_capi")), "loader diagnostic: " + text);
    }

    /** Check explicit paths, packed libraries and system lookup.
     * @param args probe mode or the native library path
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        if (args[0].equals("platform")) {
            System.out.println(Native.platform());
            return;
        }
        if (args[0].equals("probe")) {
            if (args.length > 1) {
                java.lang.foreign.Linker.nativeLinker();
                System.setProperty("os.name", "Linux");
                System.setProperty("os.arch", "missing");
            }
            System.out.println("loaded: " + FluidParticles.version());
            try (var directories = Files.list(Path.of(System.getProperty("java.io.tmpdir")))) {
                for (Path directory : directories.toList()) {
                    if (Files.getFileStore(directory).supportsFileAttributeView("posix")) {
                        BindingTest.check(Files.getPosixFilePermissions(directory).equals(
                            java.nio.file.attribute.PosixFilePermissions.fromString("rwx------")), "private directory permissions");
                    }
                }
            }
            return;
        }
        String library = Path.of(args[0]).toAbsolutePath().toString();
        String classes = System.getProperty("java.class.path");
        String absent = Path.of("target/java/no-library").toAbsolutePath().toString();
        run(classes, absent, library, absent, true); // property has precedence over environment
        run(classes, absent, null, library, true);
        run(classes, Path.of(library).getParent().toString(), null, null, true);
        run(classes, absent, absent, library, false); // explicit bad paths fail clearly
        run(classes, absent, null, null, false);
        Path jar = Path.of("target/java/loader-test.jar");
        try (var output = new JarOutputStream(Files.newOutputStream(jar));
             var files = Files.walk(Path.of(classes))) {
            for (Path file : files.filter(Files::isRegularFile).toList()) {
                output.putNextEntry(new JarEntry(Path.of(classes).relativize(file).toString().replace(File.separatorChar, '/')));
                Files.copy(file, output);
                output.closeEntry();
            }
            String os = System.getProperty("os.name").toLowerCase(Locale.ROOT);
            os = os.startsWith("windows") ? "windows" : os.startsWith("mac") ? "macos" : "linux";
            String arch = System.getProperty("os.arch");
            arch = arch.equals("amd64") ? "x86_64" : arch.equals("arm64") ? "aarch64" : arch;
            output.putNextEntry(new JarEntry("native/" + os + "-" + arch + "/"
                + System.mapLibraryName("ricemath_fluid_particles_capi")));
            Files.copy(Path.of(library), output);
            output.closeEntry();
        }
        run(jar.toString(), absent, null, null, true);
        // Given an absent architecture, when the jar loads, then its diagnostic names it and the property.
        run(jar.toString(), absent, null, null, false, "missing");
        // An explicit property also takes precedence over the packed library.
        run(jar.toString(), absent, absent, null, false);
        System.out.println("loader: property, environment, packed jar, system path and diagnostics");
    }
}
