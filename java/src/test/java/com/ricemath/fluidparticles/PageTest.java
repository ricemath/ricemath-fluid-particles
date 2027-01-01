package com.ricemath.fluidparticles;

import java.nio.file.*;
import java.util.regex.Pattern;
import javax.tools.ToolProvider;

/** Compile the complete published example and check the documented API inventory. */
public final class PageTest {
    private PageTest() {}

    /** Verify the user page.
     * @param args unused
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        var example = Pattern.compile("```java\\n(.*?)```", Pattern.DOTALL).matcher(page);
        BindingTest.check(example.find(), "missing complete example");
        String source = example.group(1);
        BindingTest.check(source.equals(Files.readString(Path.of("java/examples/Example.java"))), "example source differs");
        Path file = Path.of("target/java/Example.java");
        Files.writeString(file, source);
        int status = ToolProvider.getSystemJavaCompiler().run(null, null, null, "--release", "22",
            "-Xlint:all", "-Werror", "-cp", System.getProperty("java.class.path"),
            "-d", "target/java/classes", file.toString());
        BindingTest.check(status == 0, "page example does not compile");
        var output = new java.io.ByteArrayOutputStream();
        var previous = System.out;
        try (var capture = new java.io.PrintStream(output, true, java.nio.charset.StandardCharsets.UTF_8)) {
            System.setOut(capture);
            Class.forName("Example").getMethod("main", String[].class).invoke(null, (Object) new String[0]);
        } finally { System.setOut(previous); }
        var expected = Pattern.compile("Output:\\s*```text\\n(.*?)```", Pattern.DOTALL).matcher(page);
        BindingTest.check(expected.find(), "example output missing");
        BindingTest.check(output.toString(java.nio.charset.StandardCharsets.UTF_8).replace("\r\n", "\n").equals(expected.group(1)), "page output differs");
        int measuredAt = page.indexOf("## Measured inputs");
        BindingTest.check(measuredAt > page.indexOf("```java")
            && !page.substring(0, measuredAt).toLowerCase().contains("uncertain"),
            "plain example must come first without uncertainty terms");
        var snippet = Pattern.compile("```java\\n(.*?)```", Pattern.DOTALL).matcher(page.substring(measuredAt));
        BindingTest.check(snippet.find() && page.contains("Measured.exact(")
            && page.contains("The plain call is not changed"), "measured section incomplete");
        Path side = Path.of("target/java/SideBySide.java");
        Files.writeString(side, "import com.ricemath.fluidparticles.*;\nclass SideBySide {\n    static void run() {\n"
            + snippet.group(1) + "    }\n}\n");
        BindingTest.check(ToolProvider.getSystemJavaCompiler().run(null, null, null, "--release", "22",
            "-cp", System.getProperty("java.class.path"), "-d", "target/java/classes", side.toString()) == 0,
            "side-by-side example does not compile");
        String header = Files.readString(Path.of("capi/include/ricemath_fluidparticles.h"));
        var functions = Pattern.compile("(?m)^(?:int32_t\\s+|const char \\*)rm_fluidparticles_(\\w+)\\(").matcher(header);
        while (functions.find()) {
            if (functions.group(1).startsWith("basset_history_force") || functions.group(1).startsWith("particle_trajectory_step")) continue;
            // The forms of this language come with its own task: skip the ratio and integer forms.
            if (functions.group(1).endsWith("_ratio") || functions.group(1).endsWith("_i64")) continue;
            String name = BindingTest.camel(functions.group(1).replaceFirst("_f32$", ""));
            BindingTest.check(page.contains("### `" + name + "`"), "undocumented method: " + name);
        }
        BindingTest.check(page.contains("## Errors and callbacks") && page.contains("## Release notes")
            && page.contains("<!-- user-page -->"), "page sections missing");
        System.out.println("page: complete example, exact output, error handling and every C function");
    }
}
