package com.ricemath.fluidparticles;

import java.lang.foreign.*;
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;
import java.util.Objects;
import static java.lang.foreign.ValueLayout.*;

/** Particle drag, settling and packed-bed calculations through the C library.
 * Inputs use a consistent unit system; SI units are listed in the user page.
 * Calls use separate confined arenas and may run concurrently.
 */
public final class FluidParticles {
    private FluidParticles() {}

    /** Double precision drag callback; exceptions are rethrown after native return. */
    @FunctionalInterface
    public interface DragFunction {
        /** Compute a drag coefficient.
     * @param re Reynolds number
     * @return dimensionless drag */
        double apply(double re);
    }

    /** Single precision drag callback; exceptions are rethrown after native return. */
    @FunctionalInterface
    public interface DragFunctionF32 {
        /** Compute a drag coefficient.
     * @param re Reynolds number
     * @return dimensionless drag */
        float apply(float re);
    }

    /** Library version.
     * @return native semantic version */
    public static String version() { return Native.text("version"); }

    /** Decode an encoded native status.
     * @param code native status
     * @return category enum */
    public static FluidParticlesException.Kind errorKind(int code) {
        int kind = (Integer) Native.invoke(Native.handle("error_kind", JAVA_INT, JAVA_INT), java.util.List.of(code));
        return FluidParticlesException.Kind.of(kind);
    }

    /** Name a native error category.
     * @param code native status
     * @return category name */
    public static String errorKindName(int code) { return Native.text("error_kind_name", code); }

    private static final class Callback {
        private final DragFunction doubleFunction;
        private final DragFunctionF32 floatFunction;
        private Throwable failure;

        Callback(DragFunction function) {
            doubleFunction = Objects.requireNonNull(function);
            floatFunction = null;
        }

        Callback(DragFunctionF32 function) {
            doubleFunction = null;
            floatFunction = Objects.requireNonNull(function);
        }

        double callDouble(double re, MemorySegment context) {
            if (failure != null) return Double.NaN;
            try { return doubleFunction.apply(re); }
            catch (Throwable caught) { failure = caught; return Double.NaN; }
        }

        float callFloat(float re, MemorySegment context) {
            if (failure != null) return Float.NaN;
            try { return floatFunction.apply(re); }
            catch (Throwable caught) { failure = caught; return Float.NaN; }
        }

        // FFM upcalls are restricted by design; the stub and its arena live through the downcall.
        @SuppressWarnings("restricted")
        Number solve(String name, boolean single, Object... inputs) {
            try (Arena arena = Arena.ofConfined()) {
                Class<?> type = single ? float.class : double.class;
                MemoryLayout layout = single ? JAVA_FLOAT : JAVA_DOUBLE;
                var method = MethodHandles.lookup().findVirtual(Callback.class,
                    single ? "callFloat" : "callDouble", MethodType.methodType(type, type, MemorySegment.class));
                MemorySegment stub = Native.LINKER.upcallStub(method.bindTo(this),
                    FunctionDescriptor.of(layout, layout, ADDRESS), arena);
                Object[] args = new Object[inputs.length + 2];
                args[0] = stub;
                args[1] = MemorySegment.NULL;
                System.arraycopy(inputs, 0, args, 2, inputs.length);
                try {
                    return Native.scalarIn(arena, name, single, args);
                } finally {
                    if (failure instanceof RuntimeException exception) throw exception;
                    if (failure instanceof Error error) throw error;
                    if (failure != null) throw new IllegalStateException("Drag callback failed", failure);
                }
            } catch (NoSuchMethodException | IllegalAccessException failure) {
                throw new IllegalStateException("Cannot create drag callback", failure);
            }
        }
    }

    /** Compute particle reynolds number in double precision.
     *
     * @param velocity velocity input; see the user page for units and limits
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double particleReynoldsNumber(double velocity, double diameter, double rhoFluid, double mu) {
        return Native.scalar("particle_reynolds_number", false, velocity, diameter, rhoFluid, mu).doubleValue();
    }

    /** Compute particle reynolds number in single precision.
     *
     * @param velocity velocity input; see the user page for units and limits
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float particleReynoldsNumber(float velocity, float diameter, float rhoFluid, float mu) {
        return Native.scalar("particle_reynolds_number_f32", true, velocity, diameter, rhoFluid, mu).floatValue();
    }

    /** Compute packed bed reynolds number in double precision.
     *
     * @param velocity velocity input; see the user page for units and limits
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param voidage voidage input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double packedBedReynoldsNumber(double velocity, double diameter, double rhoFluid, double mu, double voidage) {
        return Native.scalar("packed_bed_reynolds_number", false, velocity, diameter, rhoFluid, mu, voidage).doubleValue();
    }

    /** Compute packed bed reynolds number in single precision.
     *
     * @param velocity velocity input; see the user page for units and limits
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param voidage voidage input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float packedBedReynoldsNumber(float velocity, float diameter, float rhoFluid, float mu, float voidage) {
        return Native.scalar("packed_bed_reynolds_number_f32", true, velocity, diameter, rhoFluid, mu, voidage).floatValue();
    }

    /** Compute archimedes number in double precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double archimedesNumber(double diameter, double rhoParticle, double rhoFluid, double mu, double g) {
        return Native.scalar("archimedes_number", false, diameter, rhoParticle, rhoFluid, mu, g).doubleValue();
    }

    /** Compute archimedes number in single precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float archimedesNumber(float diameter, float rhoParticle, float rhoFluid, float mu, float g) {
        return Native.scalar("archimedes_number_f32", true, diameter, rhoParticle, rhoFluid, mu, g).floatValue();
    }

    /** Compute stokes drag coefficient in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double stokesDragCoefficient(double re) {
        return Native.scalar("stokes_drag_coefficient", false, re).doubleValue();
    }

    /** Compute stokes drag coefficient in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float stokesDragCoefficient(float re) {
        return Native.scalar("stokes_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute oseen drag coefficient in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double oseenDragCoefficient(double re) {
        return Native.scalar("oseen_drag_coefficient", false, re).doubleValue();
    }

    /** Compute oseen drag coefficient in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float oseenDragCoefficient(float re) {
        return Native.scalar("oseen_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute schiller naumann drag coefficient in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double schillerNaumannDragCoefficient(double re) {
        return Native.scalar("schiller_naumann_drag_coefficient", false, re).doubleValue();
    }

    /** Compute schiller naumann drag coefficient in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float schillerNaumannDragCoefficient(float re) {
        return Native.scalar("schiller_naumann_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute clift gauvin drag coefficient in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double cliftGauvinDragCoefficient(double re) {
        return Native.scalar("clift_gauvin_drag_coefficient", false, re).doubleValue();
    }

    /** Compute clift gauvin drag coefficient in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float cliftGauvinDragCoefficient(float re) {
        return Native.scalar("clift_gauvin_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute haider levenspiel drag coefficient in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double haiderLevenspielDragCoefficient(double re) {
        return Native.scalar("haider_levenspiel_drag_coefficient", false, re).doubleValue();
    }

    /** Compute haider levenspiel drag coefficient in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float haiderLevenspielDragCoefficient(float re) {
        return Native.scalar("haider_levenspiel_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute morrison drag coefficient in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double morrisonDragCoefficient(double re) {
        return Native.scalar("morrison_drag_coefficient", false, re).doubleValue();
    }

    /** Compute morrison drag coefficient in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float morrisonDragCoefficient(float re) {
        return Native.scalar("morrison_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute almedeij drag coefficient in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double almedeijDragCoefficient(double re) {
        return Native.scalar("almedeij_drag_coefficient", false, re).doubleValue();
    }

    /** Compute almedeij drag coefficient in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float almedeijDragCoefficient(float re) {
        return Native.scalar("almedeij_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute ceylan drag coefficient in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double ceylanDragCoefficient(double re) {
        return Native.scalar("ceylan_drag_coefficient", false, re).doubleValue();
    }

    /** Compute ceylan drag coefficient in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float ceylanDragCoefficient(float re) {
        return Native.scalar("ceylan_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute cheng drag coefficient in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double chengDragCoefficient(double re) {
        return Native.scalar("cheng_drag_coefficient", false, re).doubleValue();
    }

    /** Compute cheng drag coefficient in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float chengDragCoefficient(float re) {
        return Native.scalar("cheng_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute khan richardson drag coefficient in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double khanRichardsonDragCoefficient(double re) {
        return Native.scalar("khan_richardson_drag_coefficient", false, re).doubleValue();
    }

    /** Compute khan richardson drag coefficient in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float khanRichardsonDragCoefficient(float re) {
        return Native.scalar("khan_richardson_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute swamee ojha drag coefficient in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double swameeOjhaDragCoefficient(double re) {
        return Native.scalar("swamee_ojha_drag_coefficient", false, re).doubleValue();
    }

    /** Compute swamee ojha drag coefficient in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float swameeOjhaDragCoefficient(float re) {
        return Native.scalar("swamee_ojha_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute rouse drag coefficient in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double rouseDragCoefficient(double re) {
        return Native.scalar("rouse_drag_coefficient", false, re).doubleValue();
    }

    /** Compute rouse drag coefficient in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float rouseDragCoefficient(float re) {
        return Native.scalar("rouse_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute engelund hansen drag coefficient in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double engelundHansenDragCoefficient(double re) {
        return Native.scalar("engelund_hansen_drag_coefficient", false, re).doubleValue();
    }

    /** Compute engelund hansen drag coefficient in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float engelundHansenDragCoefficient(float re) {
        return Native.scalar("engelund_hansen_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute graf drag coefficient in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double grafDragCoefficient(double re) {
        return Native.scalar("graf_drag_coefficient", false, re).doubleValue();
    }

    /** Compute graf drag coefficient in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float grafDragCoefficient(float re) {
        return Native.scalar("graf_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute mikhailov freire drag coefficient in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double mikhailovFreireDragCoefficient(double re) {
        return Native.scalar("mikhailov_freire_drag_coefficient", false, re).doubleValue();
    }

    /** Compute mikhailov freire drag coefficient in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float mikhailovFreireDragCoefficient(float re) {
        return Native.scalar("mikhailov_freire_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute haider levenspiel shape drag coefficient in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param sphericity sphericity input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double haiderLevenspielShapeDragCoefficient(double re, double sphericity) {
        return Native.scalar("haider_levenspiel_shape_drag_coefficient", false, re, sphericity).doubleValue();
    }

    /** Compute haider levenspiel shape drag coefficient in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param sphericity sphericity input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float haiderLevenspielShapeDragCoefficient(float re, float sphericity) {
        return Native.scalar("haider_levenspiel_shape_drag_coefficient_f32", true, re, sphericity).floatValue();
    }

    /** Compute ganser drag coefficient in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param sphericity sphericity input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double ganserDragCoefficient(double re, double sphericity) {
        return Native.scalar("ganser_drag_coefficient", false, re, sphericity).doubleValue();
    }

    /** Compute ganser drag coefficient in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param sphericity sphericity input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float ganserDragCoefficient(float re, float sphericity) {
        return Native.scalar("ganser_drag_coefficient_f32", true, re, sphericity).floatValue();
    }

    /** Compute ergun minimum fluidization reynolds in double precision.
     *
     * @param ar ar input; see the user page for units and limits
     *
     * @param voidage voidage input; see the user page for units and limits
     *
     * @param sphericity sphericity input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double ergunMinimumFluidizationReynolds(double ar, double voidage, double sphericity) {
        return Native.scalar("ergun_minimum_fluidization_reynolds", false, ar, voidage, sphericity).doubleValue();
    }

    /** Compute ergun minimum fluidization reynolds in single precision.
     *
     * @param ar ar input; see the user page for units and limits
     *
     * @param voidage voidage input; see the user page for units and limits
     *
     * @param sphericity sphericity input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float ergunMinimumFluidizationReynolds(float ar, float voidage, float sphericity) {
        return Native.scalar("ergun_minimum_fluidization_reynolds_f32", true, ar, voidage, sphericity).floatValue();
    }

    /** Compute wen yu minimum fluidization reynolds in double precision.
     *
     * @param ar ar input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double wenYuMinimumFluidizationReynolds(double ar) {
        return Native.scalar("wen_yu_minimum_fluidization_reynolds", false, ar).doubleValue();
    }

    /** Compute wen yu minimum fluidization reynolds in single precision.
     *
     * @param ar ar input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float wenYuMinimumFluidizationReynolds(float ar) {
        return Native.scalar("wen_yu_minimum_fluidization_reynolds_f32", true, ar).floatValue();
    }

    /** Compute chitester minimum fluidization reynolds in double precision.
     *
     * @param ar ar input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double chitesterMinimumFluidizationReynolds(double ar) {
        return Native.scalar("chitester_minimum_fluidization_reynolds", false, ar).doubleValue();
    }

    /** Compute chitester minimum fluidization reynolds in single precision.
     *
     * @param ar ar input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float chitesterMinimumFluidizationReynolds(float ar) {
        return Native.scalar("chitester_minimum_fluidization_reynolds_f32", true, ar).floatValue();
    }

    /** Compute grace minimum fluidization reynolds in double precision.
     *
     * @param ar ar input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double graceMinimumFluidizationReynolds(double ar) {
        return Native.scalar("grace_minimum_fluidization_reynolds", false, ar).doubleValue();
    }

    /** Compute grace minimum fluidization reynolds in single precision.
     *
     * @param ar ar input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float graceMinimumFluidizationReynolds(float ar) {
        return Native.scalar("grace_minimum_fluidization_reynolds_f32", true, ar).floatValue();
    }

    /** Compute wen yu voidage inertial in double precision.
     *
     * @param sphericity sphericity input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double wenYuVoidageInertial(double sphericity) {
        return Native.scalar("wen_yu_voidage_inertial", false, sphericity).doubleValue();
    }

    /** Compute wen yu voidage inertial in single precision.
     *
     * @param sphericity sphericity input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float wenYuVoidageInertial(float sphericity) {
        return Native.scalar("wen_yu_voidage_inertial_f32", true, sphericity).floatValue();
    }

    /** Compute wen yu voidage viscous in double precision.
     *
     * @param sphericity sphericity input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double wenYuVoidageViscous(double sphericity) {
        return Native.scalar("wen_yu_voidage_viscous", false, sphericity).doubleValue();
    }

    /** Compute wen yu voidage viscous in single precision.
     *
     * @param sphericity sphericity input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float wenYuVoidageViscous(float sphericity) {
        return Native.scalar("wen_yu_voidage_viscous_f32", true, sphericity).floatValue();
    }

    /** Compute richardson zaki exponent in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param wallRatio wallRatio input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double richardsonZakiExponent(double re, double wallRatio) {
        return Native.scalar("richardson_zaki_exponent", false, re, wallRatio).doubleValue();
    }

    /** Compute richardson zaki exponent in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param wallRatio wallRatio input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float richardsonZakiExponent(float re, float wallRatio) {
        return Native.scalar("richardson_zaki_exponent_f32", true, re, wallRatio).floatValue();
    }

    /** Compute garside al dibouni exponent in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double garsideAlDibouniExponent(double re) {
        return Native.scalar("garside_al_dibouni_exponent", false, re).doubleValue();
    }

    /** Compute garside al dibouni exponent in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float garsideAlDibouniExponent(float re) {
        return Native.scalar("garside_al_dibouni_exponent_f32", true, re).floatValue();
    }

    /** Compute rowe exponent in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double roweExponent(double re) {
        return Native.scalar("rowe_exponent", false, re).doubleValue();
    }

    /** Compute rowe exponent in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float roweExponent(float re) {
        return Native.scalar("rowe_exponent_f32", true, re).floatValue();
    }

    /** Compute hindered settling velocity in double precision.
     *
     * @param vTerminal vTerminal input; see the user page for units and limits
     *
     * @param voidage voidage input; see the user page for units and limits
     *
     * @param n n input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double hinderedSettlingVelocity(double vTerminal, double voidage, double n) {
        return Native.scalar("hindered_settling_velocity", false, vTerminal, voidage, n).doubleValue();
    }

    /** Compute hindered settling velocity in single precision.
     *
     * @param vTerminal vTerminal input; see the user page for units and limits
     *
     * @param voidage voidage input; see the user page for units and limits
     *
     * @param n n input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float hinderedSettlingVelocity(float vTerminal, float voidage, float n) {
        return Native.scalar("hindered_settling_velocity_f32", true, vTerminal, voidage, n).floatValue();
    }

    /** Compute expanded bed voidage in double precision.
     *
     * @param velocity velocity input; see the user page for units and limits
     *
     * @param vTerminal vTerminal input; see the user page for units and limits
     *
     * @param n n input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double expandedBedVoidage(double velocity, double vTerminal, double n) {
        return Native.scalar("expanded_bed_voidage", false, velocity, vTerminal, n).doubleValue();
    }

    /** Compute expanded bed voidage in single precision.
     *
     * @param velocity velocity input; see the user page for units and limits
     *
     * @param vTerminal vTerminal input; see the user page for units and limits
     *
     * @param n n input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float expandedBedVoidage(float velocity, float vTerminal, float n) {
        return Native.scalar("expanded_bed_voidage_f32", true, velocity, vTerminal, n).floatValue();
    }

    /** Compute ergun pressure gradient in double precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param voidage voidage input; see the user page for units and limits
     *
     * @param velocity velocity input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double ergunPressureGradient(double diameter, double voidage, double velocity, double rhoFluid, double mu) {
        return Native.scalar("ergun_pressure_gradient", false, diameter, voidage, velocity, rhoFluid, mu).doubleValue();
    }

    /** Compute ergun pressure gradient in single precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param voidage voidage input; see the user page for units and limits
     *
     * @param velocity velocity input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float ergunPressureGradient(float diameter, float voidage, float velocity, float rhoFluid, float mu) {
        return Native.scalar("ergun_pressure_gradient_f32", true, diameter, voidage, velocity, rhoFluid, mu).floatValue();
    }

    /** Compute kta pressure gradient in double precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param voidage voidage input; see the user page for units and limits
     *
     * @param velocity velocity input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double ktaPressureGradient(double diameter, double voidage, double velocity, double rhoFluid, double mu) {
        return Native.scalar("kta_pressure_gradient", false, diameter, voidage, velocity, rhoFluid, mu).doubleValue();
    }

    /** Compute kta pressure gradient in single precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param voidage voidage input; see the user page for units and limits
     *
     * @param velocity velocity input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float ktaPressureGradient(float diameter, float voidage, float velocity, float rhoFluid, float mu) {
        return Native.scalar("kta_pressure_gradient_f32", true, diameter, voidage, velocity, rhoFluid, mu).floatValue();
    }

    /** Compute kozeny carman pressure gradient in double precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param voidage voidage input; see the user page for units and limits
     *
     * @param velocity velocity input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double kozenyCarmanPressureGradient(double diameter, double voidage, double velocity, double rhoFluid, double mu) {
        return Native.scalar("kozeny_carman_pressure_gradient", false, diameter, voidage, velocity, rhoFluid, mu).doubleValue();
    }

    /** Compute kozeny carman pressure gradient in single precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param voidage voidage input; see the user page for units and limits
     *
     * @param velocity velocity input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float kozenyCarmanPressureGradient(float diameter, float voidage, float velocity, float rhoFluid, float mu) {
        return Native.scalar("kozeny_carman_pressure_gradient_f32", true, diameter, voidage, velocity, rhoFluid, mu).floatValue();
    }

    /** Compute ergun superficial velocity in double precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param voidage voidage input; see the user page for units and limits
     *
     * @param gradient gradient input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double ergunSuperficialVelocity(double diameter, double voidage, double gradient, double rhoFluid, double mu) {
        return Native.scalar("ergun_superficial_velocity", false, diameter, voidage, gradient, rhoFluid, mu).doubleValue();
    }

    /** Compute ergun superficial velocity in single precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param voidage voidage input; see the user page for units and limits
     *
     * @param gradient gradient input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float ergunSuperficialVelocity(float diameter, float voidage, float gradient, float rhoFluid, float mu) {
        return Native.scalar("ergun_superficial_velocity_f32", true, diameter, voidage, gradient, rhoFluid, mu).floatValue();
    }

    /** Compute stokes relaxation time in double precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double stokesRelaxationTime(double diameter, double rhoParticle, double mu) {
        return Native.scalar("stokes_relaxation_time", false, diameter, rhoParticle, mu).doubleValue();
    }

    /** Compute stokes relaxation time in single precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float stokesRelaxationTime(float diameter, float rhoParticle, float mu) {
        return Native.scalar("stokes_relaxation_time_f32", true, diameter, rhoParticle, mu).floatValue();
    }

    /** Compute stokes transient velocity in double precision.
     *
     * @param time time input; see the user page for units and limits
     *
     * @param tau tau input; see the user page for units and limits
     *
     * @param v0 v0 input; see the user page for units and limits
     *
     * @param vTerminal vTerminal input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double stokesTransientVelocity(double time, double tau, double v0, double vTerminal) {
        return Native.scalar("stokes_transient_velocity", false, time, tau, v0, vTerminal).doubleValue();
    }

    /** Compute stokes transient velocity in single precision.
     *
     * @param time time input; see the user page for units and limits
     *
     * @param tau tau input; see the user page for units and limits
     *
     * @param v0 v0 input; see the user page for units and limits
     *
     * @param vTerminal vTerminal input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float stokesTransientVelocity(float time, float tau, float v0, float vTerminal) {
        return Native.scalar("stokes_transient_velocity_f32", true, time, tau, v0, vTerminal).floatValue();
    }

    /** Compute stokes transient distance in double precision.
     *
     * @param time time input; see the user page for units and limits
     *
     * @param tau tau input; see the user page for units and limits
     *
     * @param v0 v0 input; see the user page for units and limits
     *
     * @param vTerminal vTerminal input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double stokesTransientDistance(double time, double tau, double v0, double vTerminal) {
        return Native.scalar("stokes_transient_distance", false, time, tau, v0, vTerminal).doubleValue();
    }

    /** Compute stokes transient distance in single precision.
     *
     * @param time time input; see the user page for units and limits
     *
     * @param tau tau input; see the user page for units and limits
     *
     * @param v0 v0 input; see the user page for units and limits
     *
     * @param vTerminal vTerminal input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float stokesTransientDistance(float time, float tau, float v0, float vTerminal) {
        return Native.scalar("stokes_transient_distance_f32", true, time, tau, v0, vTerminal).floatValue();
    }

    /** Compute stokes terminal velocity in double precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double stokesTerminalVelocity(double diameter, double rhoParticle, double rhoFluid, double mu, double g) {
        return Native.scalar("stokes_terminal_velocity", false, diameter, rhoParticle, rhoFluid, mu, g).doubleValue();
    }

    /** Compute stokes terminal velocity in single precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float stokesTerminalVelocity(float diameter, float rhoParticle, float rhoFluid, float mu, float g) {
        return Native.scalar("stokes_terminal_velocity_f32", true, diameter, rhoParticle, rhoFluid, mu, g).floatValue();
    }

    /** Compute fluidized bed pressure drop in double precision.
     *
     * @param height height input; see the user page for units and limits
     *
     * @param voidage voidage input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double fluidizedBedPressureDrop(double height, double voidage, double rhoParticle, double rhoFluid, double g) {
        return Native.scalar("fluidized_bed_pressure_drop", false, height, voidage, rhoParticle, rhoFluid, g).doubleValue();
    }

    /** Compute fluidized bed pressure drop in single precision.
     *
     * @param height height input; see the user page for units and limits
     *
     * @param voidage voidage input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float fluidizedBedPressureDrop(float height, float voidage, float rhoParticle, float rhoFluid, float g) {
        return Native.scalar("fluidized_bed_pressure_drop_f32", true, height, voidage, rhoParticle, rhoFluid, g).floatValue();
    }

    /** Compute bed height at voidage in double precision.
     *
     * @param height0 height0 input; see the user page for units and limits
     *
     * @param voidage0 voidage0 input; see the user page for units and limits
     *
     * @param voidage voidage input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double bedHeightAtVoidage(double height0, double voidage0, double voidage) {
        return Native.scalar("bed_height_at_voidage", false, height0, voidage0, voidage).doubleValue();
    }

    /** Compute bed height at voidage in single precision.
     *
     * @param height0 height0 input; see the user page for units and limits
     *
     * @param voidage0 voidage0 input; see the user page for units and limits
     *
     * @param voidage voidage input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float bedHeightAtVoidage(float height0, float voidage0, float voidage) {
        return Native.scalar("bed_height_at_voidage_f32", true, height0, voidage0, voidage).floatValue();
    }

    /** Compute richardson minimum fluidization reynolds in double precision.
     *
     * @param ar ar input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double richardsonMinimumFluidizationReynolds(double ar) {
        return Native.scalar("richardson_minimum_fluidization_reynolds", false, ar).doubleValue();
    }

    /** Compute richardson minimum fluidization reynolds in single precision.
     *
     * @param ar ar input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float richardsonMinimumFluidizationReynolds(float ar) {
        return Native.scalar("richardson_minimum_fluidization_reynolds_f32", true, ar).floatValue();
    }

    /** Compute saxena vogel minimum fluidization reynolds in double precision.
     *
     * @param ar ar input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double saxenaVogelMinimumFluidizationReynolds(double ar) {
        return Native.scalar("saxena_vogel_minimum_fluidization_reynolds", false, ar).doubleValue();
    }

    /** Compute saxena vogel minimum fluidization reynolds in single precision.
     *
     * @param ar ar input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float saxenaVogelMinimumFluidizationReynolds(float ar) {
        return Native.scalar("saxena_vogel_minimum_fluidization_reynolds_f32", true, ar).floatValue();
    }

    /** Compute babu minimum fluidization reynolds in double precision.
     *
     * @param ar ar input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double babuMinimumFluidizationReynolds(double ar) {
        return Native.scalar("babu_minimum_fluidization_reynolds", false, ar).doubleValue();
    }

    /** Compute babu minimum fluidization reynolds in single precision.
     *
     * @param ar ar input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float babuMinimumFluidizationReynolds(float ar) {
        return Native.scalar("babu_minimum_fluidization_reynolds_f32", true, ar).floatValue();
    }

    /** Compute thonglimp minimum fluidization reynolds in double precision.
     *
     * @param ar ar input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double thonglimpMinimumFluidizationReynolds(double ar) {
        return Native.scalar("thonglimp_minimum_fluidization_reynolds", false, ar).doubleValue();
    }

    /** Compute thonglimp minimum fluidization reynolds in single precision.
     *
     * @param ar ar input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float thonglimpMinimumFluidizationReynolds(float ar) {
        return Native.scalar("thonglimp_minimum_fluidization_reynolds_f32", true, ar).floatValue();
    }

    /** Compute drag coefficient in double precision.
     *
     * @param law law input; see the user page for units and limits
     *
     * @param sphericity sphericity input; see the user page for units and limits
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double dragCoefficient(int law, double sphericity, double re) {
        return Native.scalar("drag_coefficient", false, law, sphericity, re).doubleValue();
    }

    /** Compute drag coefficient in single precision.
     *
     * @param law law input; see the user page for units and limits
     *
     * @param sphericity sphericity input; see the user page for units and limits
     *
     * @param re re input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float dragCoefficient(int law, float sphericity, float re) {
        return Native.scalar("drag_coefficient_f32", true, law, sphericity, re).floatValue();
    }

    /** Compute settling velocity in double precision.
     *
     * @param law law input; see the user page for units and limits
     *
     * @param sphericity sphericity input; see the user page for units and limits
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double settlingVelocity(int law, double sphericity, double diameter, double rhoParticle, double rhoFluid, double mu, double g) {
        return Native.scalar("settling_velocity", false, law, sphericity, diameter, rhoParticle, rhoFluid, mu, g).doubleValue();
    }

    /** Compute settling velocity in single precision.
     *
     * @param law law input; see the user page for units and limits
     *
     * @param sphericity sphericity input; see the user page for units and limits
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float settlingVelocity(int law, float sphericity, float diameter, float rhoParticle, float rhoFluid, float mu, float g) {
        return Native.scalar("settling_velocity_f32", true, law, sphericity, diameter, rhoParticle, rhoFluid, mu, g).floatValue();
    }

    /** Compute terminal reynolds number in double precision.
     *
     * @param drag drag coefficient callback
     *
     * @param ar ar input; see the user page for units and limits
     *
     * @param reMax reMax input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double terminalReynoldsNumber(DragFunction drag, double ar, double reMax) {
        return new Callback(drag).solve("terminal_reynolds_number", false, ar, reMax).doubleValue();
    }

    /** Compute terminal reynolds number in single precision.
     *
     * @param drag drag coefficient callback
     *
     * @param ar ar input; see the user page for units and limits
     *
     * @param reMax reMax input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    // The two precision-specific callback interfaces require an explicit lambda type when ambiguous.
    @SuppressWarnings("overloads")
    public static float terminalReynoldsNumber(DragFunctionF32 drag, float ar, float reMax) {
        return new Callback(drag).solve("terminal_reynolds_number_f32", true, ar, reMax).floatValue();
    }

    /** Compute terminal velocity in double precision.
     *
     * @param drag drag coefficient callback
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @param reMax reMax input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double terminalVelocity(DragFunction drag, double diameter, double rhoParticle, double rhoFluid, double mu, double g, double reMax) {
        return new Callback(drag).solve("terminal_velocity", false, diameter, rhoParticle, rhoFluid, mu, g, reMax).doubleValue();
    }

    /** Compute terminal velocity in single precision.
     *
     * @param drag drag coefficient callback
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @param reMax reMax input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    // The two precision-specific callback interfaces require an explicit lambda type when ambiguous.
    @SuppressWarnings("overloads")
    public static float terminalVelocity(DragFunctionF32 drag, float diameter, float rhoParticle, float rhoFluid, float mu, float g, float reMax) {
        return new Callback(drag).solve("terminal_velocity_f32", true, diameter, rhoParticle, rhoFluid, mu, g, reMax).floatValue();
    }

    /** Compute francis wall factor in double precision.
     *
     * @param wallRatio wallRatio input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double francisWallFactor(double wallRatio) {
        return Native.scalar("francis_wall_factor", false, wallRatio).doubleValue();
    }

    /** Compute francis wall factor in single precision.
     *
     * @param wallRatio wallRatio input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float francisWallFactor(float wallRatio) {
        return Native.scalar("francis_wall_factor_f32", true, wallRatio).floatValue();
    }

    /** Compute haberman sayre wall factor in double precision.
     *
     * @param wallRatio wallRatio input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double habermanSayreWallFactor(double wallRatio) {
        return Native.scalar("haberman_sayre_wall_factor", false, wallRatio).doubleValue();
    }

    /** Compute haberman sayre wall factor in single precision.
     *
     * @param wallRatio wallRatio input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float habermanSayreWallFactor(float wallRatio) {
        return Native.scalar("haberman_sayre_wall_factor_f32", true, wallRatio).floatValue();
    }

    /** Compute munroe wall factor in double precision.
     *
     * @param wallRatio wallRatio input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double munroeWallFactor(double wallRatio) {
        return Native.scalar("munroe_wall_factor", false, wallRatio).doubleValue();
    }

    /** Compute munroe wall factor in single precision.
     *
     * @param wallRatio wallRatio input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float munroeWallFactor(float wallRatio) {
        return Native.scalar("munroe_wall_factor_f32", true, wallRatio).floatValue();
    }

    /** Compute di felice wall factor in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param wallRatio wallRatio input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double diFeliceWallFactor(double re, double wallRatio) {
        return Native.scalar("di_felice_wall_factor", false, re, wallRatio).doubleValue();
    }

    /** Compute di felice wall factor in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param wallRatio wallRatio input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float diFeliceWallFactor(float re, float wallRatio) {
        return Native.scalar("di_felice_wall_factor_f32", true, re, wallRatio).floatValue();
    }

    /** Compute dimensionless diameter in double precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double dimensionlessDiameter(double diameter, double rhoParticle, double rhoFluid, double mu, double g) {
        return Native.scalar("dimensionless_diameter", false, diameter, rhoParticle, rhoFluid, mu, g).doubleValue();
    }

    /** Compute dimensionless diameter in single precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float dimensionlessDiameter(float diameter, float rhoParticle, float rhoFluid, float mu, float g) {
        return Native.scalar("dimensionless_diameter_f32", true, diameter, rhoParticle, rhoFluid, mu, g).floatValue();
    }

    /** Compute dimensionless velocity in double precision.
     *
     * @param velocity velocity input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double dimensionlessVelocity(double velocity, double rhoParticle, double rhoFluid, double mu, double g) {
        return Native.scalar("dimensionless_velocity", false, velocity, rhoParticle, rhoFluid, mu, g).doubleValue();
    }

    /** Compute dimensionless velocity in single precision.
     *
     * @param velocity velocity input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float dimensionlessVelocity(float velocity, float rhoParticle, float rhoFluid, float mu, float g) {
        return Native.scalar("dimensionless_velocity_f32", true, velocity, rhoParticle, rhoFluid, mu, g).floatValue();
    }

    /** Compute stokes number in double precision.
     *
     * @param velocity velocity input; see the user page for units and limits
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param length length input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double stokesNumber(double velocity, double diameter, double rhoParticle, double mu, double length) {
        return Native.scalar("stokes_number", false, velocity, diameter, rhoParticle, mu, length).doubleValue();
    }

    /** Compute stokes number in single precision.
     *
     * @param velocity velocity input; see the user page for units and limits
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param length length input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float stokesNumber(float velocity, float diameter, float rhoParticle, float mu, float length) {
        return Native.scalar("stokes_number_f32", true, velocity, diameter, rhoParticle, mu, length).floatValue();
    }

    /** Compute ferguson church dimensionless velocity in double precision.
     *
     * @param dStar dStar input; see the user page for units and limits
     *
     * @param c1 c1 input; see the user page for units and limits
     *
     * @param c2 c2 input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double fergusonChurchDimensionlessVelocity(double dStar, double c1, double c2) {
        return Native.scalar("ferguson_church_dimensionless_velocity", false, dStar, c1, c2).doubleValue();
    }

    /** Compute ferguson church dimensionless velocity in single precision.
     *
     * @param dStar dStar input; see the user page for units and limits
     *
     * @param c1 c1 input; see the user page for units and limits
     *
     * @param c2 c2 input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float fergusonChurchDimensionlessVelocity(float dStar, float c1, float c2) {
        return Native.scalar("ferguson_church_dimensionless_velocity_f32", true, dStar, c1, c2).floatValue();
    }

    /** Compute hadamard rybczynski factor in double precision.
     *
     * @param viscosityRatio viscosityRatio input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double hadamardRybczynskiFactor(double viscosityRatio) {
        return Native.scalar("hadamard_rybczynski_factor", false, viscosityRatio).doubleValue();
    }

    /** Compute hadamard rybczynski factor in single precision.
     *
     * @param viscosityRatio viscosityRatio input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float hadamardRybczynskiFactor(float viscosityRatio) {
        return Native.scalar("hadamard_rybczynski_factor_f32", true, viscosityRatio).floatValue();
    }

    /** Compute hadamard rybczynski drag coefficient in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param viscosityRatio viscosityRatio input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double hadamardRybczynskiDragCoefficient(double re, double viscosityRatio) {
        return Native.scalar("hadamard_rybczynski_drag_coefficient", false, re, viscosityRatio).doubleValue();
    }

    /** Compute hadamard rybczynski drag coefficient in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param viscosityRatio viscosityRatio input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float hadamardRybczynskiDragCoefficient(float re, float viscosityRatio) {
        return Native.scalar("hadamard_rybczynski_drag_coefficient_f32", true, re, viscosityRatio).floatValue();
    }

    /** Compute hadamard rybczynski terminal velocity in double precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param muParticle muParticle input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double hadamardRybczynskiTerminalVelocity(double diameter, double rhoParticle, double rhoFluid, double mu, double muParticle, double g) {
        return Native.scalar("hadamard_rybczynski_terminal_velocity", false, diameter, rhoParticle, rhoFluid, mu, muParticle, g).doubleValue();
    }

    /** Compute hadamard rybczynski terminal velocity in single precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param muParticle muParticle input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float hadamardRybczynskiTerminalVelocity(float diameter, float rhoParticle, float rhoFluid, float mu, float muParticle, float g) {
        return Native.scalar("hadamard_rybczynski_terminal_velocity_f32", true, diameter, rhoParticle, rhoFluid, mu, muParticle, g).floatValue();
    }

    /** Compute holzer sommerfeld drag coefficient in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param sphericity sphericity input; see the user page for units and limits
     *
     * @param crosswiseSphericity crosswiseSphericity input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double holzerSommerfeldDragCoefficient(double re, double sphericity, double crosswiseSphericity) {
        return Native.scalar("holzer_sommerfeld_drag_coefficient", false, re, sphericity, crosswiseSphericity).doubleValue();
    }

    /** Compute holzer sommerfeld drag coefficient in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param sphericity sphericity input; see the user page for units and limits
     *
     * @param crosswiseSphericity crosswiseSphericity input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float holzerSommerfeldDragCoefficient(float re, float sphericity, float crosswiseSphericity) {
        return Native.scalar("holzer_sommerfeld_drag_coefficient_f32", true, re, sphericity, crosswiseSphericity).floatValue();
    }

    /** Compute tran cong drag coefficient in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param diameterRatio diameterRatio input; see the user page for units and limits
     *
     * @param circularity circularity input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double tranCongDragCoefficient(double re, double diameterRatio, double circularity) {
        return Native.scalar("tran_cong_drag_coefficient", false, re, diameterRatio, circularity).doubleValue();
    }

    /** Compute tran cong drag coefficient in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param diameterRatio diameterRatio input; see the user page for units and limits
     *
     * @param circularity circularity input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float tranCongDragCoefficient(float re, float diameterRatio, float circularity) {
        return Native.scalar("tran_cong_drag_coefficient_f32", true, re, diameterRatio, circularity).floatValue();
    }

    /** Compute power law particle reynolds number in double precision.
     *
     * @param velocity velocity input; see the user page for units and limits
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param consistency consistency input; see the user page for units and limits
     *
     * @param flowIndex flowIndex input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double powerLawParticleReynoldsNumber(double velocity, double diameter, double rhoFluid, double consistency, double flowIndex) {
        return Native.scalar("power_law_particle_reynolds_number", false, velocity, diameter, rhoFluid, consistency, flowIndex).doubleValue();
    }

    /** Compute power law particle reynolds number in single precision.
     *
     * @param velocity velocity input; see the user page for units and limits
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param consistency consistency input; see the user page for units and limits
     *
     * @param flowIndex flowIndex input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float powerLawParticleReynoldsNumber(float velocity, float diameter, float rhoFluid, float consistency, float flowIndex) {
        return Native.scalar("power_law_particle_reynolds_number_f32", true, velocity, diameter, rhoFluid, consistency, flowIndex).floatValue();
    }

    /** Compute power law drag coefficient amu in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param flowIndex flowIndex input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double powerLawDragCoefficientAmu(double re, double flowIndex) {
        return Native.scalar("power_law_drag_coefficient_amu", false, re, flowIndex).doubleValue();
    }

    /** Compute power law drag coefficient amu in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param flowIndex flowIndex input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float powerLawDragCoefficientAmu(float re, float flowIndex) {
        return Native.scalar("power_law_drag_coefficient_amu_f32", true, re, flowIndex).floatValue();
    }

    /** Compute power law drag coefficient kmy in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param flowIndex flowIndex input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double powerLawDragCoefficientKmy(double re, double flowIndex) {
        return Native.scalar("power_law_drag_coefficient_kmy", false, re, flowIndex).doubleValue();
    }

    /** Compute power law drag coefficient kmy in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param flowIndex flowIndex input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float powerLawDragCoefficientKmy(float re, float flowIndex) {
        return Native.scalar("power_law_drag_coefficient_kmy_f32", true, re, flowIndex).floatValue();
    }

    /** Compute power law terminal velocity amu in double precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param consistency consistency input; see the user page for units and limits
     *
     * @param flowIndex flowIndex input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double powerLawTerminalVelocityAmu(double diameter, double rhoParticle, double rhoFluid, double consistency, double flowIndex, double g) {
        return Native.scalar("power_law_terminal_velocity_amu", false, diameter, rhoParticle, rhoFluid, consistency, flowIndex, g).doubleValue();
    }

    /** Compute power law terminal velocity amu in single precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param consistency consistency input; see the user page for units and limits
     *
     * @param flowIndex flowIndex input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float powerLawTerminalVelocityAmu(float diameter, float rhoParticle, float rhoFluid, float consistency, float flowIndex, float g) {
        return Native.scalar("power_law_terminal_velocity_amu_f32", true, diameter, rhoParticle, rhoFluid, consistency, flowIndex, g).floatValue();
    }

    /** Compute power law terminal velocity kmy in double precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param consistency consistency input; see the user page for units and limits
     *
     * @param flowIndex flowIndex input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double powerLawTerminalVelocityKmy(double diameter, double rhoParticle, double rhoFluid, double consistency, double flowIndex, double g) {
        return Native.scalar("power_law_terminal_velocity_kmy", false, diameter, rhoParticle, rhoFluid, consistency, flowIndex, g).doubleValue();
    }

    /** Compute power law terminal velocity kmy in single precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param consistency consistency input; see the user page for units and limits
     *
     * @param flowIndex flowIndex input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float powerLawTerminalVelocityKmy(float diameter, float rhoParticle, float rhoFluid, float consistency, float flowIndex, float g) {
        return Native.scalar("power_law_terminal_velocity_kmy_f32", true, diameter, rhoParticle, rhoFluid, consistency, flowIndex, g).floatValue();
    }

    /** Compute gravity yield number in double precision.
     *
     * @param yieldStress yieldStress input; see the user page for units and limits
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double gravityYieldNumber(double yieldStress, double diameter, double rhoParticle, double rhoFluid, double g) {
        return Native.scalar("gravity_yield_number", false, yieldStress, diameter, rhoParticle, rhoFluid, g).doubleValue();
    }

    /** Compute gravity yield number in single precision.
     *
     * @param yieldStress yieldStress input; see the user page for units and limits
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float gravityYieldNumber(float yieldStress, float diameter, float rhoParticle, float rhoFluid, float g) {
        return Native.scalar("gravity_yield_number_f32", true, yieldStress, diameter, rhoParticle, rhoFluid, g).floatValue();
    }

    /** Compute eotvos number in double precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param surfaceTension surfaceTension input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double eotvosNumber(double diameter, double rhoParticle, double rhoFluid, double surfaceTension, double g) {
        return Native.scalar("eotvos_number", false, diameter, rhoParticle, rhoFluid, surfaceTension, g).doubleValue();
    }

    /** Compute eotvos number in single precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param surfaceTension surfaceTension input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float eotvosNumber(float diameter, float rhoParticle, float rhoFluid, float surfaceTension, float g) {
        return Native.scalar("eotvos_number_f32", true, diameter, rhoParticle, rhoFluid, surfaceTension, g).floatValue();
    }

    /** Compute morton number in double precision.
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param surfaceTension surfaceTension input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double mortonNumber(double rhoParticle, double rhoFluid, double mu, double surfaceTension, double g) {
        return Native.scalar("morton_number", false, rhoParticle, rhoFluid, mu, surfaceTension, g).doubleValue();
    }

    /** Compute morton number in single precision.
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param surfaceTension surfaceTension input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float mortonNumber(float rhoParticle, float rhoFluid, float mu, float surfaceTension, float g) {
        return Native.scalar("morton_number_f32", true, rhoParticle, rhoFluid, mu, surfaceTension, g).floatValue();
    }

    /** Compute mendelson bubble velocity in double precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param surfaceTension surfaceTension input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double mendelsonBubbleVelocity(double diameter, double rhoFluid, double surfaceTension, double g) {
        return Native.scalar("mendelson_bubble_velocity", false, diameter, rhoFluid, surfaceTension, g).doubleValue();
    }

    /** Compute mendelson bubble velocity in single precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param surfaceTension surfaceTension input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float mendelsonBubbleVelocity(float diameter, float rhoFluid, float surfaceTension, float g) {
        return Native.scalar("mendelson_bubble_velocity_f32", true, diameter, rhoFluid, surfaceTension, g).floatValue();
    }

    /** Compute davies taylor bubble velocity in double precision.
     *
     * @param curvatureRadius curvatureRadius input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double daviesTaylorBubbleVelocity(double curvatureRadius, double g) {
        return Native.scalar("davies_taylor_bubble_velocity", false, curvatureRadius, g).doubleValue();
    }

    /** Compute davies taylor bubble velocity in single precision.
     *
     * @param curvatureRadius curvatureRadius input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float daviesTaylorBubbleVelocity(float curvatureRadius, float g) {
        return Native.scalar("davies_taylor_bubble_velocity_f32", true, curvatureRadius, g).floatValue();
    }

    /** Compute bubble drag coefficient tomiyama clean in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param eotvos eotvos input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double bubbleDragCoefficientTomiyamaClean(double re, double eotvos) {
        return Native.scalar("bubble_drag_coefficient_tomiyama_clean", false, re, eotvos).doubleValue();
    }

    /** Compute bubble drag coefficient tomiyama clean in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param eotvos eotvos input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float bubbleDragCoefficientTomiyamaClean(float re, float eotvos) {
        return Native.scalar("bubble_drag_coefficient_tomiyama_clean_f32", true, re, eotvos).floatValue();
    }

    /** Compute bubble drag coefficient tomiyama contaminated in double precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param eotvos eotvos input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double bubbleDragCoefficientTomiyamaContaminated(double re, double eotvos) {
        return Native.scalar("bubble_drag_coefficient_tomiyama_contaminated", false, re, eotvos).doubleValue();
    }

    /** Compute bubble drag coefficient tomiyama contaminated in single precision.
     *
     * @param re re input; see the user page for units and limits
     *
     * @param eotvos eotvos input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float bubbleDragCoefficientTomiyamaContaminated(float re, float eotvos) {
        return Native.scalar("bubble_drag_coefficient_tomiyama_contaminated_f32", true, re, eotvos).floatValue();
    }

    /** Compute distorted drag coefficient ishii zuber in double precision.
     *
     * @param eotvos eotvos input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double distortedDragCoefficientIshiiZuber(double eotvos) {
        return Native.scalar("distorted_drag_coefficient_ishii_zuber", false, eotvos).doubleValue();
    }

    /** Compute distorted drag coefficient ishii zuber in single precision.
     *
     * @param eotvos eotvos input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float distortedDragCoefficientIshiiZuber(float eotvos) {
        return Native.scalar("distorted_drag_coefficient_ishii_zuber_f32", true, eotvos).floatValue();
    }

    /** Compute grace terminal velocity in double precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param surfaceTension surfaceTension input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double graceTerminalVelocity(double diameter, double rhoParticle, double rhoFluid, double mu, double surfaceTension, double g) {
        return Native.scalar("grace_terminal_velocity", false, diameter, rhoParticle, rhoFluid, mu, surfaceTension, g).doubleValue();
    }

    /** Compute grace terminal velocity in single precision.
     *
     * @param diameter diameter input; see the user page for units and limits
     *
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     *
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     *
     * @param mu mu input; see the user page for units and limits
     *
     * @param surfaceTension surfaceTension input; see the user page for units and limits
     *
     * @param g g input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float graceTerminalVelocity(float diameter, float rhoParticle, float rhoFluid, float mu, float surfaceTension, float g) {
        return Native.scalar("grace_terminal_velocity_f32", true, diameter, rhoParticle, rhoFluid, mu, surfaceTension, g).floatValue();
    }

    /** Compute random bed voidage jeschar in double precision.
     *
     * @param diameterRatio diameterRatio input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double randomBedVoidageJeschar(double diameterRatio) {
        return Native.scalar("random_bed_voidage_jeschar", false, diameterRatio).doubleValue();
    }

    /** Compute random bed voidage jeschar in single precision.
     *
     * @param diameterRatio diameterRatio input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float randomBedVoidageJeschar(float diameterRatio) {
        return Native.scalar("random_bed_voidage_jeschar_f32", true, diameterRatio).floatValue();
    }

    /** Compute random bed voidage dixon in double precision.
     *
     * @param diameterRatio diameterRatio input; see the user page for units and limits
     *
     * @return calculated double value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static double randomBedVoidageDixon(double diameterRatio) {
        return Native.scalar("random_bed_voidage_dixon", false, diameterRatio).doubleValue();
    }

    /** Compute random bed voidage dixon in single precision.
     *
     * @param diameterRatio diameterRatio input; see the user page for units and limits
     *
     * @return calculated float value
     *
     * @throws FluidParticlesException if the native library rejects the call
     */
    public static float randomBedVoidageDixon(float diameterRatio) {
        return Native.scalar("random_bed_voidage_dixon_f32", true, diameterRatio).floatValue();
    }
}
