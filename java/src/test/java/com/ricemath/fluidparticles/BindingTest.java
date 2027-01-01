package com.ricemath.fluidparticles;

import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.regex.Pattern;

/** Plain Java acceptance checks, with assertions independent of -ea. */
public final class BindingTest {
    private BindingTest() {}

    static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    static String camel(String name) {
        var result = new StringBuilder();
        boolean upper = false;
        for (char c : name.toCharArray()) {
            if (c == '_') upper = true;
            else {
                result.append(upper ? Character.toUpperCase(c) : c);
                upper = false;
            }
        }
        return result.toString();
    }

    // Given the C header, when reflected, then every function has its typed Java method.
    static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_fluidparticles.h"));
        var pattern = Pattern.compile("(?m)^(?:int32_t\\s+|const char \\*)rm_fluidparticles_(\\w+)\\((.*)\\);");
        var matcher = pattern.matcher(header);
        int count = 0;
        while (matcher.find()) {
            String name = matcher.group(1);
            // The forms of this language come with its own task: skip the ratio and integer forms.
            if (name.endsWith("_ratio") || name.endsWith("_i64") || matcher.group(2).contains("rm_ratio")
                || matcher.group(2).contains("int64_t")) continue;
            if (name.startsWith("basset_history_force") || name.startsWith("particle_trajectory_step")) {
                boolean singleMotion = name.endsWith("_f32");
                Class<?> number = singleMotion ? float.class : double.class;
                Class<?> array = singleMotion ? float[].class : double[].class;
                Class<?>[] motionTypes = name.startsWith("basset")
                    ? new Class<?>[]{array, number, number, number, number}
                    : new Class<?>[]{singleMotion ? FluidParticles.DragFunctionF32.class : FluidParticles.DragFunction.class,
                        array, number, number, number, number, number, array, number};
                Method motion = FluidParticles.class.getMethod(camel(name.replace("_f32", "")), motionTypes);
                check(motion.getReturnType() == (name.startsWith("basset") ? number : array), name);
                count++;
                continue;
            }
            boolean single = name.endsWith("_f32");
            String base = single ? name.substring(0, name.length() - 4) : name;
            var types = new java.util.ArrayList<Class<?>>();
            for (String part : matcher.group(2).split(",")) {
                part = part.trim();
                if (part.equals("void") || part.contains("*out") || part.contains("*detail") || part.contains("*ctx")) continue;
                if (part.startsWith("int32_t")) types.add(int.class);
                else if (part.startsWith("double")) types.add(double.class);
                else if (part.startsWith("float")) types.add(float.class);
                else if (part.startsWith("rm_fluidparticles_drag_fn"))
                    types.add(single ? FluidParticles.DragFunctionF32.class : FluidParticles.DragFunction.class);
                else throw new AssertionError("unrecognized C input: " + part);
            }
            Method method = FluidParticles.class.getMethod(camel(base), types.toArray(Class<?>[]::new));
            Class<?> resultType = switch (base) {
                case "version", "error_kind_name" -> String.class;
                case "error_kind" -> FluidParticlesException.Kind.class;
                default -> single ? float.class : double.class;
            };
            check(method.getReturnType() == resultType, name + " result type");
            count++;
        }
        check(count > 100, "header coverage is unexpectedly empty");
        System.out.println("coverage: " + count + " C functions");
    }

    /** Run the binding checks. @param args unused @throws Exception on failure */
    public static void main(String[] args) throws Exception {
        coverage();
        MotionTest.main(args);
        MeasuredTest.main(args);
        PropagationTest.main(args);
    }
}
