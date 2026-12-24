package com.ricemath.fluidparticles;

import java.lang.foreign.*;
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;
import java.util.Objects;
import static java.lang.foreign.ValueLayout.*;

/** Particle drag, settling and packed-bed calculations through the C library.
 * Inputs use a consistent unit system; SI units are listed in the user page.
 * Calls use separate confined arenas and may run concurrently.
 * Every numerical method throws {@link FluidParticlesException} when the native
 * library rejects its inputs or cannot compute a finite result.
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
     * @param velocity velocity input; see the user page for units and limits
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @return calculated double value
     */
    public static double particleReynoldsNumber(double velocity, double diameter, double rhoFluid, double mu) {
        return Native.scalar("particle_reynolds_number", false, velocity, diameter, rhoFluid, mu).doubleValue();
    }

    /** Compute particle reynolds number in single precision.
     * @param velocity velocity input; see the user page for units and limits
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @return calculated float value
     */
    public static float particleReynoldsNumber(float velocity, float diameter, float rhoFluid, float mu) {
        return Native.scalar("particle_reynolds_number_f32", true, velocity, diameter, rhoFluid, mu).floatValue();
    }

    /** Compute packed bed reynolds number in double precision.
     * @param velocity velocity input; see the user page for units and limits
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param voidage voidage input; see the user page for units and limits
     * @return calculated double value
     */
    public static double packedBedReynoldsNumber(double velocity, double diameter, double rhoFluid, double mu, double voidage) {
        return Native.scalar("packed_bed_reynolds_number", false, velocity, diameter, rhoFluid, mu, voidage).doubleValue();
    }

    /** Compute packed bed reynolds number in single precision.
     * @param velocity velocity input; see the user page for units and limits
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param voidage voidage input; see the user page for units and limits
     * @return calculated float value
     */
    public static float packedBedReynoldsNumber(float velocity, float diameter, float rhoFluid, float mu, float voidage) {
        return Native.scalar("packed_bed_reynolds_number_f32", true, velocity, diameter, rhoFluid, mu, voidage).floatValue();
    }

    /** Compute archimedes number in double precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated double value
     */
    public static double archimedesNumber(double diameter, double rhoParticle, double rhoFluid, double mu, double g) {
        return Native.scalar("archimedes_number", false, diameter, rhoParticle, rhoFluid, mu, g).doubleValue();
    }

    /** Compute archimedes number in single precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated float value
     */
    public static float archimedesNumber(float diameter, float rhoParticle, float rhoFluid, float mu, float g) {
        return Native.scalar("archimedes_number_f32", true, diameter, rhoParticle, rhoFluid, mu, g).floatValue();
    }

    /** Compute stokes drag coefficient in double precision.
     * @param re re input; see the user page for units and limits
     * @return calculated double value
     */
    public static double stokesDragCoefficient(double re) {
        return Native.scalar("stokes_drag_coefficient", false, re).doubleValue();
    }

    /** Compute stokes drag coefficient in single precision.
     * @param re re input; see the user page for units and limits
     * @return calculated float value
     */
    public static float stokesDragCoefficient(float re) {
        return Native.scalar("stokes_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute oseen drag coefficient in double precision.
     * @param re re input; see the user page for units and limits
     * @return calculated double value
     */
    public static double oseenDragCoefficient(double re) {
        return Native.scalar("oseen_drag_coefficient", false, re).doubleValue();
    }

    /** Compute oseen drag coefficient in single precision.
     * @param re re input; see the user page for units and limits
     * @return calculated float value
     */
    public static float oseenDragCoefficient(float re) {
        return Native.scalar("oseen_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute schiller naumann drag coefficient in double precision.
     * @param re re input; see the user page for units and limits
     * @return calculated double value
     */
    public static double schillerNaumannDragCoefficient(double re) {
        return Native.scalar("schiller_naumann_drag_coefficient", false, re).doubleValue();
    }

    /** Compute schiller naumann drag coefficient in single precision.
     * @param re re input; see the user page for units and limits
     * @return calculated float value
     */
    public static float schillerNaumannDragCoefficient(float re) {
        return Native.scalar("schiller_naumann_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute clift gauvin drag coefficient in double precision.
     * @param re re input; see the user page for units and limits
     * @return calculated double value
     */
    public static double cliftGauvinDragCoefficient(double re) {
        return Native.scalar("clift_gauvin_drag_coefficient", false, re).doubleValue();
    }

    /** Compute clift gauvin drag coefficient in single precision.
     * @param re re input; see the user page for units and limits
     * @return calculated float value
     */
    public static float cliftGauvinDragCoefficient(float re) {
        return Native.scalar("clift_gauvin_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute haider levenspiel drag coefficient in double precision.
     * @param re re input; see the user page for units and limits
     * @return calculated double value
     */
    public static double haiderLevenspielDragCoefficient(double re) {
        return Native.scalar("haider_levenspiel_drag_coefficient", false, re).doubleValue();
    }

    /** Compute haider levenspiel drag coefficient in single precision.
     * @param re re input; see the user page for units and limits
     * @return calculated float value
     */
    public static float haiderLevenspielDragCoefficient(float re) {
        return Native.scalar("haider_levenspiel_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute morrison drag coefficient in double precision.
     * @param re re input; see the user page for units and limits
     * @return calculated double value
     */
    public static double morrisonDragCoefficient(double re) {
        return Native.scalar("morrison_drag_coefficient", false, re).doubleValue();
    }

    /** Compute morrison drag coefficient in single precision.
     * @param re re input; see the user page for units and limits
     * @return calculated float value
     */
    public static float morrisonDragCoefficient(float re) {
        return Native.scalar("morrison_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute almedeij drag coefficient in double precision.
     * @param re re input; see the user page for units and limits
     * @return calculated double value
     */
    public static double almedeijDragCoefficient(double re) {
        return Native.scalar("almedeij_drag_coefficient", false, re).doubleValue();
    }

    /** Compute almedeij drag coefficient in single precision.
     * @param re re input; see the user page for units and limits
     * @return calculated float value
     */
    public static float almedeijDragCoefficient(float re) {
        return Native.scalar("almedeij_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute ceylan drag coefficient in double precision.
     * @param re re input; see the user page for units and limits
     * @return calculated double value
     */
    public static double ceylanDragCoefficient(double re) {
        return Native.scalar("ceylan_drag_coefficient", false, re).doubleValue();
    }

    /** Compute ceylan drag coefficient in single precision.
     * @param re re input; see the user page for units and limits
     * @return calculated float value
     */
    public static float ceylanDragCoefficient(float re) {
        return Native.scalar("ceylan_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute cheng drag coefficient in double precision.
     * @param re re input; see the user page for units and limits
     * @return calculated double value
     */
    public static double chengDragCoefficient(double re) {
        return Native.scalar("cheng_drag_coefficient", false, re).doubleValue();
    }

    /** Compute cheng drag coefficient in single precision.
     * @param re re input; see the user page for units and limits
     * @return calculated float value
     */
    public static float chengDragCoefficient(float re) {
        return Native.scalar("cheng_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute khan richardson drag coefficient in double precision.
     * @param re re input; see the user page for units and limits
     * @return calculated double value
     */
    public static double khanRichardsonDragCoefficient(double re) {
        return Native.scalar("khan_richardson_drag_coefficient", false, re).doubleValue();
    }

    /** Compute khan richardson drag coefficient in single precision.
     * @param re re input; see the user page for units and limits
     * @return calculated float value
     */
    public static float khanRichardsonDragCoefficient(float re) {
        return Native.scalar("khan_richardson_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute swamee ojha drag coefficient in double precision.
     * @param re re input; see the user page for units and limits
     * @return calculated double value
     */
    public static double swameeOjhaDragCoefficient(double re) {
        return Native.scalar("swamee_ojha_drag_coefficient", false, re).doubleValue();
    }

    /** Compute swamee ojha drag coefficient in single precision.
     * @param re re input; see the user page for units and limits
     * @return calculated float value
     */
    public static float swameeOjhaDragCoefficient(float re) {
        return Native.scalar("swamee_ojha_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute rouse drag coefficient in double precision.
     * @param re re input; see the user page for units and limits
     * @return calculated double value
     */
    public static double rouseDragCoefficient(double re) {
        return Native.scalar("rouse_drag_coefficient", false, re).doubleValue();
    }

    /** Compute rouse drag coefficient in single precision.
     * @param re re input; see the user page for units and limits
     * @return calculated float value
     */
    public static float rouseDragCoefficient(float re) {
        return Native.scalar("rouse_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute engelund hansen drag coefficient in double precision.
     * @param re re input; see the user page for units and limits
     * @return calculated double value
     */
    public static double engelundHansenDragCoefficient(double re) {
        return Native.scalar("engelund_hansen_drag_coefficient", false, re).doubleValue();
    }

    /** Compute engelund hansen drag coefficient in single precision.
     * @param re re input; see the user page for units and limits
     * @return calculated float value
     */
    public static float engelundHansenDragCoefficient(float re) {
        return Native.scalar("engelund_hansen_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute graf drag coefficient in double precision.
     * @param re re input; see the user page for units and limits
     * @return calculated double value
     */
    public static double grafDragCoefficient(double re) {
        return Native.scalar("graf_drag_coefficient", false, re).doubleValue();
    }

    /** Compute graf drag coefficient in single precision.
     * @param re re input; see the user page for units and limits
     * @return calculated float value
     */
    public static float grafDragCoefficient(float re) {
        return Native.scalar("graf_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute mikhailov freire drag coefficient in double precision.
     * @param re re input; see the user page for units and limits
     * @return calculated double value
     */
    public static double mikhailovFreireDragCoefficient(double re) {
        return Native.scalar("mikhailov_freire_drag_coefficient", false, re).doubleValue();
    }

    /** Compute mikhailov freire drag coefficient in single precision.
     * @param re re input; see the user page for units and limits
     * @return calculated float value
     */
    public static float mikhailovFreireDragCoefficient(float re) {
        return Native.scalar("mikhailov_freire_drag_coefficient_f32", true, re).floatValue();
    }

    /** Compute haider levenspiel shape drag coefficient in double precision.
     * @param re re input; see the user page for units and limits
     * @param sphericity sphericity input; see the user page for units and limits
     * @return calculated double value
     */
    public static double haiderLevenspielShapeDragCoefficient(double re, double sphericity) {
        return Native.scalar("haider_levenspiel_shape_drag_coefficient", false, re, sphericity).doubleValue();
    }

    /** Compute haider levenspiel shape drag coefficient in single precision.
     * @param re re input; see the user page for units and limits
     * @param sphericity sphericity input; see the user page for units and limits
     * @return calculated float value
     */
    public static float haiderLevenspielShapeDragCoefficient(float re, float sphericity) {
        return Native.scalar("haider_levenspiel_shape_drag_coefficient_f32", true, re, sphericity).floatValue();
    }

    /** Compute ganser drag coefficient in double precision.
     * @param re re input; see the user page for units and limits
     * @param sphericity sphericity input; see the user page for units and limits
     * @return calculated double value
     */
    public static double ganserDragCoefficient(double re, double sphericity) {
        return Native.scalar("ganser_drag_coefficient", false, re, sphericity).doubleValue();
    }

    /** Compute ganser drag coefficient in single precision.
     * @param re re input; see the user page for units and limits
     * @param sphericity sphericity input; see the user page for units and limits
     * @return calculated float value
     */
    public static float ganserDragCoefficient(float re, float sphericity) {
        return Native.scalar("ganser_drag_coefficient_f32", true, re, sphericity).floatValue();
    }

    /** Compute ergun minimum fluidization reynolds in double precision.
     * @param ar ar input; see the user page for units and limits
     * @param voidage voidage input; see the user page for units and limits
     * @param sphericity sphericity input; see the user page for units and limits
     * @return calculated double value
     */
    public static double ergunMinimumFluidizationReynolds(double ar, double voidage, double sphericity) {
        return Native.scalar("ergun_minimum_fluidization_reynolds", false, ar, voidage, sphericity).doubleValue();
    }

    /** Compute ergun minimum fluidization reynolds in single precision.
     * @param ar ar input; see the user page for units and limits
     * @param voidage voidage input; see the user page for units and limits
     * @param sphericity sphericity input; see the user page for units and limits
     * @return calculated float value
     */
    public static float ergunMinimumFluidizationReynolds(float ar, float voidage, float sphericity) {
        return Native.scalar("ergun_minimum_fluidization_reynolds_f32", true, ar, voidage, sphericity).floatValue();
    }

    /** Compute wen yu minimum fluidization reynolds in double precision.
     * @param ar ar input; see the user page for units and limits
     * @return calculated double value
     */
    public static double wenYuMinimumFluidizationReynolds(double ar) {
        return Native.scalar("wen_yu_minimum_fluidization_reynolds", false, ar).doubleValue();
    }

    /** Compute wen yu minimum fluidization reynolds in single precision.
     * @param ar ar input; see the user page for units and limits
     * @return calculated float value
     */
    public static float wenYuMinimumFluidizationReynolds(float ar) {
        return Native.scalar("wen_yu_minimum_fluidization_reynolds_f32", true, ar).floatValue();
    }

    /** Compute chitester minimum fluidization reynolds in double precision.
     * @param ar ar input; see the user page for units and limits
     * @return calculated double value
     */
    public static double chitesterMinimumFluidizationReynolds(double ar) {
        return Native.scalar("chitester_minimum_fluidization_reynolds", false, ar).doubleValue();
    }

    /** Compute chitester minimum fluidization reynolds in single precision.
     * @param ar ar input; see the user page for units and limits
     * @return calculated float value
     */
    public static float chitesterMinimumFluidizationReynolds(float ar) {
        return Native.scalar("chitester_minimum_fluidization_reynolds_f32", true, ar).floatValue();
    }

    /** Compute grace minimum fluidization reynolds in double precision.
     * @param ar ar input; see the user page for units and limits
     * @return calculated double value
     */
    public static double graceMinimumFluidizationReynolds(double ar) {
        return Native.scalar("grace_minimum_fluidization_reynolds", false, ar).doubleValue();
    }

    /** Compute grace minimum fluidization reynolds in single precision.
     * @param ar ar input; see the user page for units and limits
     * @return calculated float value
     */
    public static float graceMinimumFluidizationReynolds(float ar) {
        return Native.scalar("grace_minimum_fluidization_reynolds_f32", true, ar).floatValue();
    }

    /** Compute wen yu voidage inertial in double precision.
     * @param sphericity sphericity input; see the user page for units and limits
     * @return calculated double value
     */
    public static double wenYuVoidageInertial(double sphericity) {
        return Native.scalar("wen_yu_voidage_inertial", false, sphericity).doubleValue();
    }

    /** Compute wen yu voidage inertial in single precision.
     * @param sphericity sphericity input; see the user page for units and limits
     * @return calculated float value
     */
    public static float wenYuVoidageInertial(float sphericity) {
        return Native.scalar("wen_yu_voidage_inertial_f32", true, sphericity).floatValue();
    }

    /** Compute wen yu voidage viscous in double precision.
     * @param sphericity sphericity input; see the user page for units and limits
     * @return calculated double value
     */
    public static double wenYuVoidageViscous(double sphericity) {
        return Native.scalar("wen_yu_voidage_viscous", false, sphericity).doubleValue();
    }

    /** Compute wen yu voidage viscous in single precision.
     * @param sphericity sphericity input; see the user page for units and limits
     * @return calculated float value
     */
    public static float wenYuVoidageViscous(float sphericity) {
        return Native.scalar("wen_yu_voidage_viscous_f32", true, sphericity).floatValue();
    }

    /** Compute richardson zaki exponent in double precision.
     * @param re re input; see the user page for units and limits
     * @param wallRatio wallRatio input; see the user page for units and limits
     * @return calculated double value
     */
    public static double richardsonZakiExponent(double re, double wallRatio) {
        return Native.scalar("richardson_zaki_exponent", false, re, wallRatio).doubleValue();
    }

    /** Compute richardson zaki exponent in single precision.
     * @param re re input; see the user page for units and limits
     * @param wallRatio wallRatio input; see the user page for units and limits
     * @return calculated float value
     */
    public static float richardsonZakiExponent(float re, float wallRatio) {
        return Native.scalar("richardson_zaki_exponent_f32", true, re, wallRatio).floatValue();
    }

    /** Compute garside al dibouni exponent in double precision.
     * @param re re input; see the user page for units and limits
     * @return calculated double value
     */
    public static double garsideAlDibouniExponent(double re) {
        return Native.scalar("garside_al_dibouni_exponent", false, re).doubleValue();
    }

    /** Compute garside al dibouni exponent in single precision.
     * @param re re input; see the user page for units and limits
     * @return calculated float value
     */
    public static float garsideAlDibouniExponent(float re) {
        return Native.scalar("garside_al_dibouni_exponent_f32", true, re).floatValue();
    }

    /** Compute rowe exponent in double precision.
     * @param re re input; see the user page for units and limits
     * @return calculated double value
     */
    public static double roweExponent(double re) {
        return Native.scalar("rowe_exponent", false, re).doubleValue();
    }

    /** Compute rowe exponent in single precision.
     * @param re re input; see the user page for units and limits
     * @return calculated float value
     */
    public static float roweExponent(float re) {
        return Native.scalar("rowe_exponent_f32", true, re).floatValue();
    }

    /** Compute hindered settling velocity in double precision.
     * @param vTerminal vTerminal input; see the user page for units and limits
     * @param voidage voidage input; see the user page for units and limits
     * @param n n input; see the user page for units and limits
     * @return calculated double value
     */
    public static double hinderedSettlingVelocity(double vTerminal, double voidage, double n) {
        return Native.scalar("hindered_settling_velocity", false, vTerminal, voidage, n).doubleValue();
    }

    /** Compute hindered settling velocity in single precision.
     * @param vTerminal vTerminal input; see the user page for units and limits
     * @param voidage voidage input; see the user page for units and limits
     * @param n n input; see the user page for units and limits
     * @return calculated float value
     */
    public static float hinderedSettlingVelocity(float vTerminal, float voidage, float n) {
        return Native.scalar("hindered_settling_velocity_f32", true, vTerminal, voidage, n).floatValue();
    }

    /** Compute expanded bed voidage in double precision.
     * @param velocity velocity input; see the user page for units and limits
     * @param vTerminal vTerminal input; see the user page for units and limits
     * @param n n input; see the user page for units and limits
     * @return calculated double value
     */
    public static double expandedBedVoidage(double velocity, double vTerminal, double n) {
        return Native.scalar("expanded_bed_voidage", false, velocity, vTerminal, n).doubleValue();
    }

    /** Compute expanded bed voidage in single precision.
     * @param velocity velocity input; see the user page for units and limits
     * @param vTerminal vTerminal input; see the user page for units and limits
     * @param n n input; see the user page for units and limits
     * @return calculated float value
     */
    public static float expandedBedVoidage(float velocity, float vTerminal, float n) {
        return Native.scalar("expanded_bed_voidage_f32", true, velocity, vTerminal, n).floatValue();
    }

    /** Compute ergun pressure gradient in double precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param voidage voidage input; see the user page for units and limits
     * @param velocity velocity input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @return calculated double value
     */
    public static double ergunPressureGradient(double diameter, double voidage, double velocity, double rhoFluid, double mu) {
        return Native.scalar("ergun_pressure_gradient", false, diameter, voidage, velocity, rhoFluid, mu).doubleValue();
    }

    /** Compute ergun pressure gradient in single precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param voidage voidage input; see the user page for units and limits
     * @param velocity velocity input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @return calculated float value
     */
    public static float ergunPressureGradient(float diameter, float voidage, float velocity, float rhoFluid, float mu) {
        return Native.scalar("ergun_pressure_gradient_f32", true, diameter, voidage, velocity, rhoFluid, mu).floatValue();
    }

    /** Compute kta pressure gradient in double precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param voidage voidage input; see the user page for units and limits
     * @param velocity velocity input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @return calculated double value
     */
    public static double ktaPressureGradient(double diameter, double voidage, double velocity, double rhoFluid, double mu) {
        return Native.scalar("kta_pressure_gradient", false, diameter, voidage, velocity, rhoFluid, mu).doubleValue();
    }

    /** Compute kta pressure gradient in single precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param voidage voidage input; see the user page for units and limits
     * @param velocity velocity input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @return calculated float value
     */
    public static float ktaPressureGradient(float diameter, float voidage, float velocity, float rhoFluid, float mu) {
        return Native.scalar("kta_pressure_gradient_f32", true, diameter, voidage, velocity, rhoFluid, mu).floatValue();
    }

    /** Compute kozeny carman pressure gradient in double precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param voidage voidage input; see the user page for units and limits
     * @param velocity velocity input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @return calculated double value
     */
    public static double kozenyCarmanPressureGradient(double diameter, double voidage, double velocity, double rhoFluid, double mu) {
        return Native.scalar("kozeny_carman_pressure_gradient", false, diameter, voidage, velocity, rhoFluid, mu).doubleValue();
    }

    /** Compute kozeny carman pressure gradient in single precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param voidage voidage input; see the user page for units and limits
     * @param velocity velocity input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @return calculated float value
     */
    public static float kozenyCarmanPressureGradient(float diameter, float voidage, float velocity, float rhoFluid, float mu) {
        return Native.scalar("kozeny_carman_pressure_gradient_f32", true, diameter, voidage, velocity, rhoFluid, mu).floatValue();
    }

    /** Compute ergun superficial velocity in double precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param voidage voidage input; see the user page for units and limits
     * @param gradient gradient input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @return calculated double value
     */
    public static double ergunSuperficialVelocity(double diameter, double voidage, double gradient, double rhoFluid, double mu) {
        return Native.scalar("ergun_superficial_velocity", false, diameter, voidage, gradient, rhoFluid, mu).doubleValue();
    }

    /** Compute ergun superficial velocity in single precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param voidage voidage input; see the user page for units and limits
     * @param gradient gradient input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @return calculated float value
     */
    public static float ergunSuperficialVelocity(float diameter, float voidage, float gradient, float rhoFluid, float mu) {
        return Native.scalar("ergun_superficial_velocity_f32", true, diameter, voidage, gradient, rhoFluid, mu).floatValue();
    }

    /** Compute stokes relaxation time in double precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @return calculated double value
     */
    public static double stokesRelaxationTime(double diameter, double rhoParticle, double mu) {
        return Native.scalar("stokes_relaxation_time", false, diameter, rhoParticle, mu).doubleValue();
    }

    /** Compute stokes relaxation time in single precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @return calculated float value
     */
    public static float stokesRelaxationTime(float diameter, float rhoParticle, float mu) {
        return Native.scalar("stokes_relaxation_time_f32", true, diameter, rhoParticle, mu).floatValue();
    }

    /** Compute stokes transient velocity in double precision.
     * @param time time input; see the user page for units and limits
     * @param tau tau input; see the user page for units and limits
     * @param v0 v0 input; see the user page for units and limits
     * @param vTerminal vTerminal input; see the user page for units and limits
     * @return calculated double value
     */
    public static double stokesTransientVelocity(double time, double tau, double v0, double vTerminal) {
        return Native.scalar("stokes_transient_velocity", false, time, tau, v0, vTerminal).doubleValue();
    }

    /** Compute stokes transient velocity in single precision.
     * @param time time input; see the user page for units and limits
     * @param tau tau input; see the user page for units and limits
     * @param v0 v0 input; see the user page for units and limits
     * @param vTerminal vTerminal input; see the user page for units and limits
     * @return calculated float value
     */
    public static float stokesTransientVelocity(float time, float tau, float v0, float vTerminal) {
        return Native.scalar("stokes_transient_velocity_f32", true, time, tau, v0, vTerminal).floatValue();
    }

    /** Compute stokes transient distance in double precision.
     * @param time time input; see the user page for units and limits
     * @param tau tau input; see the user page for units and limits
     * @param v0 v0 input; see the user page for units and limits
     * @param vTerminal vTerminal input; see the user page for units and limits
     * @return calculated double value
     */
    public static double stokesTransientDistance(double time, double tau, double v0, double vTerminal) {
        return Native.scalar("stokes_transient_distance", false, time, tau, v0, vTerminal).doubleValue();
    }

    /** Compute stokes transient distance in single precision.
     * @param time time input; see the user page for units and limits
     * @param tau tau input; see the user page for units and limits
     * @param v0 v0 input; see the user page for units and limits
     * @param vTerminal vTerminal input; see the user page for units and limits
     * @return calculated float value
     */
    public static float stokesTransientDistance(float time, float tau, float v0, float vTerminal) {
        return Native.scalar("stokes_transient_distance_f32", true, time, tau, v0, vTerminal).floatValue();
    }

    /** Compute stokes terminal velocity in double precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated double value
     */
    public static double stokesTerminalVelocity(double diameter, double rhoParticle, double rhoFluid, double mu, double g) {
        return Native.scalar("stokes_terminal_velocity", false, diameter, rhoParticle, rhoFluid, mu, g).doubleValue();
    }

    /** Compute stokes terminal velocity in single precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated float value
     */
    public static float stokesTerminalVelocity(float diameter, float rhoParticle, float rhoFluid, float mu, float g) {
        return Native.scalar("stokes_terminal_velocity_f32", true, diameter, rhoParticle, rhoFluid, mu, g).floatValue();
    }

    /** Compute fluidized bed pressure drop in double precision.
     * @param height height input; see the user page for units and limits
     * @param voidage voidage input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated double value
     */
    public static double fluidizedBedPressureDrop(double height, double voidage, double rhoParticle, double rhoFluid, double g) {
        return Native.scalar("fluidized_bed_pressure_drop", false, height, voidage, rhoParticle, rhoFluid, g).doubleValue();
    }

    /** Compute fluidized bed pressure drop in single precision.
     * @param height height input; see the user page for units and limits
     * @param voidage voidage input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated float value
     */
    public static float fluidizedBedPressureDrop(float height, float voidage, float rhoParticle, float rhoFluid, float g) {
        return Native.scalar("fluidized_bed_pressure_drop_f32", true, height, voidage, rhoParticle, rhoFluid, g).floatValue();
    }

    /** Compute bed height at voidage in double precision.
     * @param height0 height0 input; see the user page for units and limits
     * @param voidage0 voidage0 input; see the user page for units and limits
     * @param voidage voidage input; see the user page for units and limits
     * @return calculated double value
     */
    public static double bedHeightAtVoidage(double height0, double voidage0, double voidage) {
        return Native.scalar("bed_height_at_voidage", false, height0, voidage0, voidage).doubleValue();
    }

    /** Compute bed height at voidage in single precision.
     * @param height0 height0 input; see the user page for units and limits
     * @param voidage0 voidage0 input; see the user page for units and limits
     * @param voidage voidage input; see the user page for units and limits
     * @return calculated float value
     */
    public static float bedHeightAtVoidage(float height0, float voidage0, float voidage) {
        return Native.scalar("bed_height_at_voidage_f32", true, height0, voidage0, voidage).floatValue();
    }

    /** Compute richardson minimum fluidization reynolds in double precision.
     * @param ar ar input; see the user page for units and limits
     * @return calculated double value
     */
    public static double richardsonMinimumFluidizationReynolds(double ar) {
        return Native.scalar("richardson_minimum_fluidization_reynolds", false, ar).doubleValue();
    }

    /** Compute richardson minimum fluidization reynolds in single precision.
     * @param ar ar input; see the user page for units and limits
     * @return calculated float value
     */
    public static float richardsonMinimumFluidizationReynolds(float ar) {
        return Native.scalar("richardson_minimum_fluidization_reynolds_f32", true, ar).floatValue();
    }

    /** Compute saxena vogel minimum fluidization reynolds in double precision.
     * @param ar ar input; see the user page for units and limits
     * @return calculated double value
     */
    public static double saxenaVogelMinimumFluidizationReynolds(double ar) {
        return Native.scalar("saxena_vogel_minimum_fluidization_reynolds", false, ar).doubleValue();
    }

    /** Compute saxena vogel minimum fluidization reynolds in single precision.
     * @param ar ar input; see the user page for units and limits
     * @return calculated float value
     */
    public static float saxenaVogelMinimumFluidizationReynolds(float ar) {
        return Native.scalar("saxena_vogel_minimum_fluidization_reynolds_f32", true, ar).floatValue();
    }

    /** Compute babu minimum fluidization reynolds in double precision.
     * @param ar ar input; see the user page for units and limits
     * @return calculated double value
     */
    public static double babuMinimumFluidizationReynolds(double ar) {
        return Native.scalar("babu_minimum_fluidization_reynolds", false, ar).doubleValue();
    }

    /** Compute babu minimum fluidization reynolds in single precision.
     * @param ar ar input; see the user page for units and limits
     * @return calculated float value
     */
    public static float babuMinimumFluidizationReynolds(float ar) {
        return Native.scalar("babu_minimum_fluidization_reynolds_f32", true, ar).floatValue();
    }

    /** Compute thonglimp minimum fluidization reynolds in double precision.
     * @param ar ar input; see the user page for units and limits
     * @return calculated double value
     */
    public static double thonglimpMinimumFluidizationReynolds(double ar) {
        return Native.scalar("thonglimp_minimum_fluidization_reynolds", false, ar).doubleValue();
    }

    /** Compute thonglimp minimum fluidization reynolds in single precision.
     * @param ar ar input; see the user page for units and limits
     * @return calculated float value
     */
    public static float thonglimpMinimumFluidizationReynolds(float ar) {
        return Native.scalar("thonglimp_minimum_fluidization_reynolds_f32", true, ar).floatValue();
    }

    /** Compute drag coefficient in double precision.
     * @param law law input; see the user page for units and limits
     * @param sphericity sphericity input; see the user page for units and limits
     * @param re re input; see the user page for units and limits
     * @return calculated double value
     */
    public static double dragCoefficient(int law, double sphericity, double re) {
        return Native.scalar("drag_coefficient", false, law, sphericity, re).doubleValue();
    }

    /** Compute drag coefficient in single precision.
     * @param law law input; see the user page for units and limits
     * @param sphericity sphericity input; see the user page for units and limits
     * @param re re input; see the user page for units and limits
     * @return calculated float value
     */
    public static float dragCoefficient(int law, float sphericity, float re) {
        return Native.scalar("drag_coefficient_f32", true, law, sphericity, re).floatValue();
    }

    /** Compute settling velocity in double precision.
     * @param law law input; see the user page for units and limits
     * @param sphericity sphericity input; see the user page for units and limits
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated double value
     */
    public static double settlingVelocity(int law, double sphericity, double diameter, double rhoParticle, double rhoFluid, double mu, double g) {
        return Native.scalar("settling_velocity", false, law, sphericity, diameter, rhoParticle, rhoFluid, mu, g).doubleValue();
    }

    /** Compute settling velocity in single precision.
     * @param law law input; see the user page for units and limits
     * @param sphericity sphericity input; see the user page for units and limits
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated float value
     */
    public static float settlingVelocity(int law, float sphericity, float diameter, float rhoParticle, float rhoFluid, float mu, float g) {
        return Native.scalar("settling_velocity_f32", true, law, sphericity, diameter, rhoParticle, rhoFluid, mu, g).floatValue();
    }

    /** Compute terminal reynolds number in double precision.
     * @param drag drag coefficient callback
     * @param ar ar input; see the user page for units and limits
     * @param reMax reMax input; see the user page for units and limits
     * @return calculated double value
     */
    public static double terminalReynoldsNumber(DragFunction drag, double ar, double reMax) {
        return new Callback(drag).solve("terminal_reynolds_number", false, ar, reMax).doubleValue();
    }

    /** Compute terminal reynolds number in single precision.
     * @param drag drag coefficient callback
     * @param ar ar input; see the user page for units and limits
     * @param reMax reMax input; see the user page for units and limits
     * @return calculated float value
     */
    // The two precision-specific callback interfaces require an explicit lambda type when ambiguous.
    @SuppressWarnings("overloads")
    public static float terminalReynoldsNumber(DragFunctionF32 drag, float ar, float reMax) {
        return new Callback(drag).solve("terminal_reynolds_number_f32", true, ar, reMax).floatValue();
    }

    /** Compute terminal velocity in double precision.
     * @param drag drag coefficient callback
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @param reMax reMax input; see the user page for units and limits
     * @return calculated double value
     */
    public static double terminalVelocity(DragFunction drag, double diameter, double rhoParticle, double rhoFluid, double mu, double g, double reMax) {
        return new Callback(drag).solve("terminal_velocity", false, diameter, rhoParticle, rhoFluid, mu, g, reMax).doubleValue();
    }

    /** Compute terminal velocity in single precision.
     * @param drag drag coefficient callback
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @param reMax reMax input; see the user page for units and limits
     * @return calculated float value
     */
    // The two precision-specific callback interfaces require an explicit lambda type when ambiguous.
    @SuppressWarnings("overloads")
    public static float terminalVelocity(DragFunctionF32 drag, float diameter, float rhoParticle, float rhoFluid, float mu, float g, float reMax) {
        return new Callback(drag).solve("terminal_velocity_f32", true, diameter, rhoParticle, rhoFluid, mu, g, reMax).floatValue();
    }

    /** Compute francis wall factor in double precision.
     * @param wallRatio wallRatio input; see the user page for units and limits
     * @return calculated double value
     */
    public static double francisWallFactor(double wallRatio) {
        return Native.scalar("francis_wall_factor", false, wallRatio).doubleValue();
    }

    /** Compute francis wall factor in single precision.
     * @param wallRatio wallRatio input; see the user page for units and limits
     * @return calculated float value
     */
    public static float francisWallFactor(float wallRatio) {
        return Native.scalar("francis_wall_factor_f32", true, wallRatio).floatValue();
    }

    /** Compute haberman sayre wall factor in double precision.
     * @param wallRatio wallRatio input; see the user page for units and limits
     * @return calculated double value
     */
    public static double habermanSayreWallFactor(double wallRatio) {
        return Native.scalar("haberman_sayre_wall_factor", false, wallRatio).doubleValue();
    }

    /** Compute haberman sayre wall factor in single precision.
     * @param wallRatio wallRatio input; see the user page for units and limits
     * @return calculated float value
     */
    public static float habermanSayreWallFactor(float wallRatio) {
        return Native.scalar("haberman_sayre_wall_factor_f32", true, wallRatio).floatValue();
    }

    /** Compute munroe wall factor in double precision.
     * @param wallRatio wallRatio input; see the user page for units and limits
     * @return calculated double value
     */
    public static double munroeWallFactor(double wallRatio) {
        return Native.scalar("munroe_wall_factor", false, wallRatio).doubleValue();
    }

    /** Compute munroe wall factor in single precision.
     * @param wallRatio wallRatio input; see the user page for units and limits
     * @return calculated float value
     */
    public static float munroeWallFactor(float wallRatio) {
        return Native.scalar("munroe_wall_factor_f32", true, wallRatio).floatValue();
    }

    /** Compute di felice wall factor in double precision.
     * @param re re input; see the user page for units and limits
     * @param wallRatio wallRatio input; see the user page for units and limits
     * @return calculated double value
     */
    public static double diFeliceWallFactor(double re, double wallRatio) {
        return Native.scalar("di_felice_wall_factor", false, re, wallRatio).doubleValue();
    }

    /** Compute di felice wall factor in single precision.
     * @param re re input; see the user page for units and limits
     * @param wallRatio wallRatio input; see the user page for units and limits
     * @return calculated float value
     */
    public static float diFeliceWallFactor(float re, float wallRatio) {
        return Native.scalar("di_felice_wall_factor_f32", true, re, wallRatio).floatValue();
    }

    /** Compute dimensionless diameter in double precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated double value
     */
    public static double dimensionlessDiameter(double diameter, double rhoParticle, double rhoFluid, double mu, double g) {
        return Native.scalar("dimensionless_diameter", false, diameter, rhoParticle, rhoFluid, mu, g).doubleValue();
    }

    /** Compute dimensionless diameter in single precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated float value
     */
    public static float dimensionlessDiameter(float diameter, float rhoParticle, float rhoFluid, float mu, float g) {
        return Native.scalar("dimensionless_diameter_f32", true, diameter, rhoParticle, rhoFluid, mu, g).floatValue();
    }

    /** Compute dimensionless velocity in double precision.
     * @param velocity velocity input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated double value
     */
    public static double dimensionlessVelocity(double velocity, double rhoParticle, double rhoFluid, double mu, double g) {
        return Native.scalar("dimensionless_velocity", false, velocity, rhoParticle, rhoFluid, mu, g).doubleValue();
    }

    /** Compute dimensionless velocity in single precision.
     * @param velocity velocity input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated float value
     */
    public static float dimensionlessVelocity(float velocity, float rhoParticle, float rhoFluid, float mu, float g) {
        return Native.scalar("dimensionless_velocity_f32", true, velocity, rhoParticle, rhoFluid, mu, g).floatValue();
    }

    /** Compute stokes number in double precision.
     * @param velocity velocity input; see the user page for units and limits
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param length length input; see the user page for units and limits
     * @return calculated double value
     */
    public static double stokesNumber(double velocity, double diameter, double rhoParticle, double mu, double length) {
        return Native.scalar("stokes_number", false, velocity, diameter, rhoParticle, mu, length).doubleValue();
    }

    /** Compute stokes number in single precision.
     * @param velocity velocity input; see the user page for units and limits
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param length length input; see the user page for units and limits
     * @return calculated float value
     */
    public static float stokesNumber(float velocity, float diameter, float rhoParticle, float mu, float length) {
        return Native.scalar("stokes_number_f32", true, velocity, diameter, rhoParticle, mu, length).floatValue();
    }

    /** Compute ferguson church dimensionless velocity in double precision.
     * @param dStar dStar input; see the user page for units and limits
     * @param c1 c1 input; see the user page for units and limits
     * @param c2 c2 input; see the user page for units and limits
     * @return calculated double value
     */
    public static double fergusonChurchDimensionlessVelocity(double dStar, double c1, double c2) {
        return Native.scalar("ferguson_church_dimensionless_velocity", false, dStar, c1, c2).doubleValue();
    }

    /** Compute ferguson church dimensionless velocity in single precision.
     * @param dStar dStar input; see the user page for units and limits
     * @param c1 c1 input; see the user page for units and limits
     * @param c2 c2 input; see the user page for units and limits
     * @return calculated float value
     */
    public static float fergusonChurchDimensionlessVelocity(float dStar, float c1, float c2) {
        return Native.scalar("ferguson_church_dimensionless_velocity_f32", true, dStar, c1, c2).floatValue();
    }

    /** Compute hadamard rybczynski factor in double precision.
     * @param viscosityRatio viscosityRatio input; see the user page for units and limits
     * @return calculated double value
     */
    public static double hadamardRybczynskiFactor(double viscosityRatio) {
        return Native.scalar("hadamard_rybczynski_factor", false, viscosityRatio).doubleValue();
    }

    /** Compute hadamard rybczynski factor in single precision.
     * @param viscosityRatio viscosityRatio input; see the user page for units and limits
     * @return calculated float value
     */
    public static float hadamardRybczynskiFactor(float viscosityRatio) {
        return Native.scalar("hadamard_rybczynski_factor_f32", true, viscosityRatio).floatValue();
    }

    /** Compute hadamard rybczynski drag coefficient in double precision.
     * @param re re input; see the user page for units and limits
     * @param viscosityRatio viscosityRatio input; see the user page for units and limits
     * @return calculated double value
     */
    public static double hadamardRybczynskiDragCoefficient(double re, double viscosityRatio) {
        return Native.scalar("hadamard_rybczynski_drag_coefficient", false, re, viscosityRatio).doubleValue();
    }

    /** Compute hadamard rybczynski drag coefficient in single precision.
     * @param re re input; see the user page for units and limits
     * @param viscosityRatio viscosityRatio input; see the user page for units and limits
     * @return calculated float value
     */
    public static float hadamardRybczynskiDragCoefficient(float re, float viscosityRatio) {
        return Native.scalar("hadamard_rybczynski_drag_coefficient_f32", true, re, viscosityRatio).floatValue();
    }

    /** Compute hadamard rybczynski terminal velocity in double precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param muParticle muParticle input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated double value
     */
    public static double hadamardRybczynskiTerminalVelocity(double diameter, double rhoParticle, double rhoFluid, double mu, double muParticle, double g) {
        return Native.scalar("hadamard_rybczynski_terminal_velocity", false, diameter, rhoParticle, rhoFluid, mu, muParticle, g).doubleValue();
    }

    /** Compute hadamard rybczynski terminal velocity in single precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param muParticle muParticle input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated float value
     */
    public static float hadamardRybczynskiTerminalVelocity(float diameter, float rhoParticle, float rhoFluid, float mu, float muParticle, float g) {
        return Native.scalar("hadamard_rybczynski_terminal_velocity_f32", true, diameter, rhoParticle, rhoFluid, mu, muParticle, g).floatValue();
    }

    /** Compute holzer sommerfeld drag coefficient in double precision.
     * @param re re input; see the user page for units and limits
     * @param sphericity sphericity input; see the user page for units and limits
     * @param crosswiseSphericity crosswiseSphericity input; see the user page for units and limits
     * @return calculated double value
     */
    public static double holzerSommerfeldDragCoefficient(double re, double sphericity, double crosswiseSphericity) {
        return Native.scalar("holzer_sommerfeld_drag_coefficient", false, re, sphericity, crosswiseSphericity).doubleValue();
    }

    /** Compute holzer sommerfeld drag coefficient in single precision.
     * @param re re input; see the user page for units and limits
     * @param sphericity sphericity input; see the user page for units and limits
     * @param crosswiseSphericity crosswiseSphericity input; see the user page for units and limits
     * @return calculated float value
     */
    public static float holzerSommerfeldDragCoefficient(float re, float sphericity, float crosswiseSphericity) {
        return Native.scalar("holzer_sommerfeld_drag_coefficient_f32", true, re, sphericity, crosswiseSphericity).floatValue();
    }

    /** Compute tran cong drag coefficient in double precision.
     * @param re re input; see the user page for units and limits
     * @param diameterRatio diameterRatio input; see the user page for units and limits
     * @param circularity circularity input; see the user page for units and limits
     * @return calculated double value
     */
    public static double tranCongDragCoefficient(double re, double diameterRatio, double circularity) {
        return Native.scalar("tran_cong_drag_coefficient", false, re, diameterRatio, circularity).doubleValue();
    }

    /** Compute tran cong drag coefficient in single precision.
     * @param re re input; see the user page for units and limits
     * @param diameterRatio diameterRatio input; see the user page for units and limits
     * @param circularity circularity input; see the user page for units and limits
     * @return calculated float value
     */
    public static float tranCongDragCoefficient(float re, float diameterRatio, float circularity) {
        return Native.scalar("tran_cong_drag_coefficient_f32", true, re, diameterRatio, circularity).floatValue();
    }

    /** Compute power law particle reynolds number in double precision.
     * @param velocity velocity input; see the user page for units and limits
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param consistency consistency input; see the user page for units and limits
     * @param flowIndex flowIndex input; see the user page for units and limits
     * @return calculated double value
     */
    public static double powerLawParticleReynoldsNumber(double velocity, double diameter, double rhoFluid, double consistency, double flowIndex) {
        return Native.scalar("power_law_particle_reynolds_number", false, velocity, diameter, rhoFluid, consistency, flowIndex).doubleValue();
    }

    /** Compute power law particle reynolds number in single precision.
     * @param velocity velocity input; see the user page for units and limits
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param consistency consistency input; see the user page for units and limits
     * @param flowIndex flowIndex input; see the user page for units and limits
     * @return calculated float value
     */
    public static float powerLawParticleReynoldsNumber(float velocity, float diameter, float rhoFluid, float consistency, float flowIndex) {
        return Native.scalar("power_law_particle_reynolds_number_f32", true, velocity, diameter, rhoFluid, consistency, flowIndex).floatValue();
    }

    /** Compute power law drag coefficient amu in double precision.
     * @param re re input; see the user page for units and limits
     * @param flowIndex flowIndex input; see the user page for units and limits
     * @return calculated double value
     */
    public static double powerLawDragCoefficientAmu(double re, double flowIndex) {
        return Native.scalar("power_law_drag_coefficient_amu", false, re, flowIndex).doubleValue();
    }

    /** Compute power law drag coefficient amu in single precision.
     * @param re re input; see the user page for units and limits
     * @param flowIndex flowIndex input; see the user page for units and limits
     * @return calculated float value
     */
    public static float powerLawDragCoefficientAmu(float re, float flowIndex) {
        return Native.scalar("power_law_drag_coefficient_amu_f32", true, re, flowIndex).floatValue();
    }

    /** Compute power law drag coefficient kmy in double precision.
     * @param re re input; see the user page for units and limits
     * @param flowIndex flowIndex input; see the user page for units and limits
     * @return calculated double value
     */
    public static double powerLawDragCoefficientKmy(double re, double flowIndex) {
        return Native.scalar("power_law_drag_coefficient_kmy", false, re, flowIndex).doubleValue();
    }

    /** Compute power law drag coefficient kmy in single precision.
     * @param re re input; see the user page for units and limits
     * @param flowIndex flowIndex input; see the user page for units and limits
     * @return calculated float value
     */
    public static float powerLawDragCoefficientKmy(float re, float flowIndex) {
        return Native.scalar("power_law_drag_coefficient_kmy_f32", true, re, flowIndex).floatValue();
    }

    /** Compute power law terminal velocity amu in double precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param consistency consistency input; see the user page for units and limits
     * @param flowIndex flowIndex input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated double value
     */
    public static double powerLawTerminalVelocityAmu(double diameter, double rhoParticle, double rhoFluid, double consistency, double flowIndex, double g) {
        return Native.scalar("power_law_terminal_velocity_amu", false, diameter, rhoParticle, rhoFluid, consistency, flowIndex, g).doubleValue();
    }

    /** Compute power law terminal velocity amu in single precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param consistency consistency input; see the user page for units and limits
     * @param flowIndex flowIndex input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated float value
     */
    public static float powerLawTerminalVelocityAmu(float diameter, float rhoParticle, float rhoFluid, float consistency, float flowIndex, float g) {
        return Native.scalar("power_law_terminal_velocity_amu_f32", true, diameter, rhoParticle, rhoFluid, consistency, flowIndex, g).floatValue();
    }

    /** Compute power law terminal velocity kmy in double precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param consistency consistency input; see the user page for units and limits
     * @param flowIndex flowIndex input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated double value
     */
    public static double powerLawTerminalVelocityKmy(double diameter, double rhoParticle, double rhoFluid, double consistency, double flowIndex, double g) {
        return Native.scalar("power_law_terminal_velocity_kmy", false, diameter, rhoParticle, rhoFluid, consistency, flowIndex, g).doubleValue();
    }

    /** Compute power law terminal velocity kmy in single precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param consistency consistency input; see the user page for units and limits
     * @param flowIndex flowIndex input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated float value
     */
    public static float powerLawTerminalVelocityKmy(float diameter, float rhoParticle, float rhoFluid, float consistency, float flowIndex, float g) {
        return Native.scalar("power_law_terminal_velocity_kmy_f32", true, diameter, rhoParticle, rhoFluid, consistency, flowIndex, g).floatValue();
    }

    /** Compute gravity yield number in double precision.
     * @param yieldStress yieldStress input; see the user page for units and limits
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated double value
     */
    public static double gravityYieldNumber(double yieldStress, double diameter, double rhoParticle, double rhoFluid, double g) {
        return Native.scalar("gravity_yield_number", false, yieldStress, diameter, rhoParticle, rhoFluid, g).doubleValue();
    }

    /** Compute gravity yield number in single precision.
     * @param yieldStress yieldStress input; see the user page for units and limits
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated float value
     */
    public static float gravityYieldNumber(float yieldStress, float diameter, float rhoParticle, float rhoFluid, float g) {
        return Native.scalar("gravity_yield_number_f32", true, yieldStress, diameter, rhoParticle, rhoFluid, g).floatValue();
    }

    /** Compute eotvos number in double precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param surfaceTension surfaceTension input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated double value
     */
    public static double eotvosNumber(double diameter, double rhoParticle, double rhoFluid, double surfaceTension, double g) {
        return Native.scalar("eotvos_number", false, diameter, rhoParticle, rhoFluid, surfaceTension, g).doubleValue();
    }

    /** Compute eotvos number in single precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param surfaceTension surfaceTension input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated float value
     */
    public static float eotvosNumber(float diameter, float rhoParticle, float rhoFluid, float surfaceTension, float g) {
        return Native.scalar("eotvos_number_f32", true, diameter, rhoParticle, rhoFluid, surfaceTension, g).floatValue();
    }

    /** Compute morton number in double precision.
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param surfaceTension surfaceTension input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated double value
     */
    public static double mortonNumber(double rhoParticle, double rhoFluid, double mu, double surfaceTension, double g) {
        return Native.scalar("morton_number", false, rhoParticle, rhoFluid, mu, surfaceTension, g).doubleValue();
    }

    /** Compute morton number in single precision.
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param surfaceTension surfaceTension input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated float value
     */
    public static float mortonNumber(float rhoParticle, float rhoFluid, float mu, float surfaceTension, float g) {
        return Native.scalar("morton_number_f32", true, rhoParticle, rhoFluid, mu, surfaceTension, g).floatValue();
    }

    /** Compute mendelson bubble velocity in double precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param surfaceTension surfaceTension input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated double value
     */
    public static double mendelsonBubbleVelocity(double diameter, double rhoFluid, double surfaceTension, double g) {
        return Native.scalar("mendelson_bubble_velocity", false, diameter, rhoFluid, surfaceTension, g).doubleValue();
    }

    /** Compute mendelson bubble velocity in single precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param surfaceTension surfaceTension input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated float value
     */
    public static float mendelsonBubbleVelocity(float diameter, float rhoFluid, float surfaceTension, float g) {
        return Native.scalar("mendelson_bubble_velocity_f32", true, diameter, rhoFluid, surfaceTension, g).floatValue();
    }

    /** Compute davies taylor bubble velocity in double precision.
     * @param curvatureRadius curvatureRadius input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated double value
     */
    public static double daviesTaylorBubbleVelocity(double curvatureRadius, double g) {
        return Native.scalar("davies_taylor_bubble_velocity", false, curvatureRadius, g).doubleValue();
    }

    /** Compute davies taylor bubble velocity in single precision.
     * @param curvatureRadius curvatureRadius input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated float value
     */
    public static float daviesTaylorBubbleVelocity(float curvatureRadius, float g) {
        return Native.scalar("davies_taylor_bubble_velocity_f32", true, curvatureRadius, g).floatValue();
    }

    /** Compute bubble drag coefficient tomiyama clean in double precision.
     * @param re re input; see the user page for units and limits
     * @param eotvos eotvos input; see the user page for units and limits
     * @return calculated double value
     */
    public static double bubbleDragCoefficientTomiyamaClean(double re, double eotvos) {
        return Native.scalar("bubble_drag_coefficient_tomiyama_clean", false, re, eotvos).doubleValue();
    }

    /** Compute bubble drag coefficient tomiyama clean in single precision.
     * @param re re input; see the user page for units and limits
     * @param eotvos eotvos input; see the user page for units and limits
     * @return calculated float value
     */
    public static float bubbleDragCoefficientTomiyamaClean(float re, float eotvos) {
        return Native.scalar("bubble_drag_coefficient_tomiyama_clean_f32", true, re, eotvos).floatValue();
    }

    /** Compute bubble drag coefficient tomiyama contaminated in double precision.
     * @param re re input; see the user page for units and limits
     * @param eotvos eotvos input; see the user page for units and limits
     * @return calculated double value
     */
    public static double bubbleDragCoefficientTomiyamaContaminated(double re, double eotvos) {
        return Native.scalar("bubble_drag_coefficient_tomiyama_contaminated", false, re, eotvos).doubleValue();
    }

    /** Compute bubble drag coefficient tomiyama contaminated in single precision.
     * @param re re input; see the user page for units and limits
     * @param eotvos eotvos input; see the user page for units and limits
     * @return calculated float value
     */
    public static float bubbleDragCoefficientTomiyamaContaminated(float re, float eotvos) {
        return Native.scalar("bubble_drag_coefficient_tomiyama_contaminated_f32", true, re, eotvos).floatValue();
    }

    /** Compute distorted drag coefficient ishii zuber in double precision.
     * @param eotvos eotvos input; see the user page for units and limits
     * @return calculated double value
     */
    public static double distortedDragCoefficientIshiiZuber(double eotvos) {
        return Native.scalar("distorted_drag_coefficient_ishii_zuber", false, eotvos).doubleValue();
    }

    /** Compute distorted drag coefficient ishii zuber in single precision.
     * @param eotvos eotvos input; see the user page for units and limits
     * @return calculated float value
     */
    public static float distortedDragCoefficientIshiiZuber(float eotvos) {
        return Native.scalar("distorted_drag_coefficient_ishii_zuber_f32", true, eotvos).floatValue();
    }

    /** Compute grace terminal velocity in double precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param surfaceTension surfaceTension input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated double value
     */
    public static double graceTerminalVelocity(double diameter, double rhoParticle, double rhoFluid, double mu, double surfaceTension, double g) {
        return Native.scalar("grace_terminal_velocity", false, diameter, rhoParticle, rhoFluid, mu, surfaceTension, g).doubleValue();
    }

    /** Compute grace terminal velocity in single precision.
     * @param diameter diameter input; see the user page for units and limits
     * @param rhoParticle rhoParticle input; see the user page for units and limits
     * @param rhoFluid rhoFluid input; see the user page for units and limits
     * @param mu mu input; see the user page for units and limits
     * @param surfaceTension surfaceTension input; see the user page for units and limits
     * @param g g input; see the user page for units and limits
     * @return calculated float value
     */
    public static float graceTerminalVelocity(float diameter, float rhoParticle, float rhoFluid, float mu, float surfaceTension, float g) {
        return Native.scalar("grace_terminal_velocity_f32", true, diameter, rhoParticle, rhoFluid, mu, surfaceTension, g).floatValue();
    }

    /** Compute random bed voidage jeschar in double precision.
     * @param diameterRatio diameterRatio input; see the user page for units and limits
     * @return calculated double value
     */
    public static double randomBedVoidageJeschar(double diameterRatio) {
        return Native.scalar("random_bed_voidage_jeschar", false, diameterRatio).doubleValue();
    }

    /** Compute random bed voidage jeschar in single precision.
     * @param diameterRatio diameterRatio input; see the user page for units and limits
     * @return calculated float value
     */
    public static float randomBedVoidageJeschar(float diameterRatio) {
        return Native.scalar("random_bed_voidage_jeschar_f32", true, diameterRatio).floatValue();
    }

    /** Compute random bed voidage dixon in double precision.
     * @param diameterRatio diameterRatio input; see the user page for units and limits
     * @return calculated double value
     */
    public static double randomBedVoidageDixon(double diameterRatio) {
        return Native.scalar("random_bed_voidage_dixon", false, diameterRatio).doubleValue();
    }

    /** Compute random bed voidage dixon in single precision.
     * @param diameterRatio diameterRatio input; see the user page for units and limits
     * @return calculated float value
     */
    public static float randomBedVoidageDixon(float diameterRatio) {
        return Native.scalar("random_bed_voidage_dixon_f32", true, diameterRatio).floatValue();
    }

    // BEGIN generated measured overloads (tools/gen_java_propagate.py)


    /** Compute particle reynolds number with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param velocity measured input in the units of the plain method
     * @param diameter measured input in the units of the plain method
     * @param rhoFluid measured input in the units of the plain method
     * @param mu measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult particleReynoldsNumber(Measured velocity, Measured diameter, Measured rhoFluid, Measured mu) {
        return Propagation.particleReynoldsNumberPropagate(
            new double[] {velocity.value(), diameter.value(), rhoFluid.value(), mu.value()}, new double[] {velocity.stdDev(), diameter.stdDev(), rhoFluid.stdDev(), mu.stdDev()}, null);
    }

    /** Compute packed bed reynolds number with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param velocity measured input in the units of the plain method
     * @param diameter measured input in the units of the plain method
     * @param rhoFluid measured input in the units of the plain method
     * @param mu measured input in the units of the plain method
     * @param voidage measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult packedBedReynoldsNumber(Measured velocity, Measured diameter, Measured rhoFluid, Measured mu, Measured voidage) {
        return Propagation.packedBedReynoldsNumberPropagate(
            new double[] {velocity.value(), diameter.value(), rhoFluid.value(), mu.value(), voidage.value()}, new double[] {velocity.stdDev(), diameter.stdDev(), rhoFluid.stdDev(), mu.stdDev(), voidage.stdDev()}, null);
    }

    /** Compute archimedes number with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param diameter measured input in the units of the plain method
     * @param rhoParticle measured input in the units of the plain method
     * @param rhoFluid measured input in the units of the plain method
     * @param mu measured input in the units of the plain method
     * @param g measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult archimedesNumber(Measured diameter, Measured rhoParticle, Measured rhoFluid, Measured mu, Measured g) {
        return Propagation.archimedesNumberPropagate(
            new double[] {diameter.value(), rhoParticle.value(), rhoFluid.value(), mu.value(), g.value()}, new double[] {diameter.stdDev(), rhoParticle.stdDev(), rhoFluid.stdDev(), mu.stdDev(), g.stdDev()}, null);
    }

    /** Compute stokes drag coefficient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult stokesDragCoefficient(Measured re) {
        return Propagation.stokesDragCoefficientPropagate(
            new double[] {re.value()}, new double[] {re.stdDev()}, null);
    }

    /** Compute oseen drag coefficient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult oseenDragCoefficient(Measured re) {
        return Propagation.oseenDragCoefficientPropagate(
            new double[] {re.value()}, new double[] {re.stdDev()}, null);
    }

    /** Compute schiller naumann drag coefficient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult schillerNaumannDragCoefficient(Measured re) {
        return Propagation.schillerNaumannDragCoefficientPropagate(
            new double[] {re.value()}, new double[] {re.stdDev()}, null);
    }

    /** Compute clift gauvin drag coefficient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult cliftGauvinDragCoefficient(Measured re) {
        return Propagation.cliftGauvinDragCoefficientPropagate(
            new double[] {re.value()}, new double[] {re.stdDev()}, null);
    }

    /** Compute haider levenspiel drag coefficient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult haiderLevenspielDragCoefficient(Measured re) {
        return Propagation.haiderLevenspielDragCoefficientPropagate(
            new double[] {re.value()}, new double[] {re.stdDev()}, null);
    }

    /** Compute morrison drag coefficient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult morrisonDragCoefficient(Measured re) {
        return Propagation.morrisonDragCoefficientPropagate(
            new double[] {re.value()}, new double[] {re.stdDev()}, null);
    }

    /** Compute almedeij drag coefficient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult almedeijDragCoefficient(Measured re) {
        return Propagation.almedeijDragCoefficientPropagate(
            new double[] {re.value()}, new double[] {re.stdDev()}, null);
    }

    /** Compute ceylan drag coefficient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult ceylanDragCoefficient(Measured re) {
        return Propagation.ceylanDragCoefficientPropagate(
            new double[] {re.value()}, new double[] {re.stdDev()}, null);
    }

    /** Compute cheng drag coefficient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult chengDragCoefficient(Measured re) {
        return Propagation.chengDragCoefficientPropagate(
            new double[] {re.value()}, new double[] {re.stdDev()}, null);
    }

    /** Compute khan richardson drag coefficient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult khanRichardsonDragCoefficient(Measured re) {
        return Propagation.khanRichardsonDragCoefficientPropagate(
            new double[] {re.value()}, new double[] {re.stdDev()}, null);
    }

    /** Compute swamee ojha drag coefficient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult swameeOjhaDragCoefficient(Measured re) {
        return Propagation.swameeOjhaDragCoefficientPropagate(
            new double[] {re.value()}, new double[] {re.stdDev()}, null);
    }

    /** Compute rouse drag coefficient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult rouseDragCoefficient(Measured re) {
        return Propagation.rouseDragCoefficientPropagate(
            new double[] {re.value()}, new double[] {re.stdDev()}, null);
    }

    /** Compute engelund hansen drag coefficient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult engelundHansenDragCoefficient(Measured re) {
        return Propagation.engelundHansenDragCoefficientPropagate(
            new double[] {re.value()}, new double[] {re.stdDev()}, null);
    }

    /** Compute graf drag coefficient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult grafDragCoefficient(Measured re) {
        return Propagation.grafDragCoefficientPropagate(
            new double[] {re.value()}, new double[] {re.stdDev()}, null);
    }

    /** Compute mikhailov freire drag coefficient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult mikhailovFreireDragCoefficient(Measured re) {
        return Propagation.mikhailovFreireDragCoefficientPropagate(
            new double[] {re.value()}, new double[] {re.stdDev()}, null);
    }

    /** Compute haider levenspiel shape drag coefficient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @param sphericity measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult haiderLevenspielShapeDragCoefficient(Measured re, Measured sphericity) {
        return Propagation.haiderLevenspielShapeDragCoefficientPropagate(
            new double[] {re.value(), sphericity.value()}, new double[] {re.stdDev(), sphericity.stdDev()}, null);
    }

    /** Compute ganser drag coefficient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @param sphericity measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult ganserDragCoefficient(Measured re, Measured sphericity) {
        return Propagation.ganserDragCoefficientPropagate(
            new double[] {re.value(), sphericity.value()}, new double[] {re.stdDev(), sphericity.stdDev()}, null);
    }

    /** Compute ergun minimum fluidization reynolds with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param ar measured input in the units of the plain method
     * @param voidage measured input in the units of the plain method
     * @param sphericity measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult ergunMinimumFluidizationReynolds(Measured ar, Measured voidage, Measured sphericity) {
        return Propagation.ergunMinimumFluidizationReynoldsPropagate(
            new double[] {ar.value(), voidage.value(), sphericity.value()}, new double[] {ar.stdDev(), voidage.stdDev(), sphericity.stdDev()}, null);
    }

    /** Compute wen yu minimum fluidization reynolds with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param ar measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult wenYuMinimumFluidizationReynolds(Measured ar) {
        return Propagation.wenYuMinimumFluidizationReynoldsPropagate(
            new double[] {ar.value()}, new double[] {ar.stdDev()}, null);
    }

    /** Compute chitester minimum fluidization reynolds with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param ar measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult chitesterMinimumFluidizationReynolds(Measured ar) {
        return Propagation.chitesterMinimumFluidizationReynoldsPropagate(
            new double[] {ar.value()}, new double[] {ar.stdDev()}, null);
    }

    /** Compute grace minimum fluidization reynolds with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param ar measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult graceMinimumFluidizationReynolds(Measured ar) {
        return Propagation.graceMinimumFluidizationReynoldsPropagate(
            new double[] {ar.value()}, new double[] {ar.stdDev()}, null);
    }

    /** Compute wen yu voidage inertial with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param sphericity measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult wenYuVoidageInertial(Measured sphericity) {
        return Propagation.wenYuVoidageInertialPropagate(
            new double[] {sphericity.value()}, new double[] {sphericity.stdDev()}, null);
    }

    /** Compute wen yu voidage viscous with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param sphericity measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult wenYuVoidageViscous(Measured sphericity) {
        return Propagation.wenYuVoidageViscousPropagate(
            new double[] {sphericity.value()}, new double[] {sphericity.stdDev()}, null);
    }

    /** Compute richardson zaki exponent with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @param wallRatio measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult richardsonZakiExponent(Measured re, Measured wallRatio) {
        return Propagation.richardsonZakiExponentPropagate(
            new double[] {re.value(), wallRatio.value()}, new double[] {re.stdDev(), wallRatio.stdDev()}, null);
    }

    /** Compute garside al dibouni exponent with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult garsideAlDibouniExponent(Measured re) {
        return Propagation.garsideAlDibouniExponentPropagate(
            new double[] {re.value()}, new double[] {re.stdDev()}, null);
    }

    /** Compute rowe exponent with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult roweExponent(Measured re) {
        return Propagation.roweExponentPropagate(
            new double[] {re.value()}, new double[] {re.stdDev()}, null);
    }

    /** Compute hindered settling velocity with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param vTerminal measured input in the units of the plain method
     * @param voidage measured input in the units of the plain method
     * @param n measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult hinderedSettlingVelocity(Measured vTerminal, Measured voidage, Measured n) {
        return Propagation.hinderedSettlingVelocityPropagate(
            new double[] {vTerminal.value(), voidage.value(), n.value()}, new double[] {vTerminal.stdDev(), voidage.stdDev(), n.stdDev()}, null);
    }

    /** Compute expanded bed voidage with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param velocity measured input in the units of the plain method
     * @param vTerminal measured input in the units of the plain method
     * @param n measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult expandedBedVoidage(Measured velocity, Measured vTerminal, Measured n) {
        return Propagation.expandedBedVoidagePropagate(
            new double[] {velocity.value(), vTerminal.value(), n.value()}, new double[] {velocity.stdDev(), vTerminal.stdDev(), n.stdDev()}, null);
    }

    /** Compute ergun pressure gradient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param diameter measured input in the units of the plain method
     * @param voidage measured input in the units of the plain method
     * @param velocity measured input in the units of the plain method
     * @param rhoFluid measured input in the units of the plain method
     * @param mu measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult ergunPressureGradient(Measured diameter, Measured voidage, Measured velocity, Measured rhoFluid, Measured mu) {
        return Propagation.ergunPressureGradientPropagate(
            new double[] {diameter.value(), voidage.value(), velocity.value(), rhoFluid.value(), mu.value()}, new double[] {diameter.stdDev(), voidage.stdDev(), velocity.stdDev(), rhoFluid.stdDev(), mu.stdDev()}, null);
    }

    /** Compute kta pressure gradient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param diameter measured input in the units of the plain method
     * @param voidage measured input in the units of the plain method
     * @param velocity measured input in the units of the plain method
     * @param rhoFluid measured input in the units of the plain method
     * @param mu measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult ktaPressureGradient(Measured diameter, Measured voidage, Measured velocity, Measured rhoFluid, Measured mu) {
        return Propagation.ktaPressureGradientPropagate(
            new double[] {diameter.value(), voidage.value(), velocity.value(), rhoFluid.value(), mu.value()}, new double[] {diameter.stdDev(), voidage.stdDev(), velocity.stdDev(), rhoFluid.stdDev(), mu.stdDev()}, null);
    }

    /** Compute kozeny carman pressure gradient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param diameter measured input in the units of the plain method
     * @param voidage measured input in the units of the plain method
     * @param velocity measured input in the units of the plain method
     * @param rhoFluid measured input in the units of the plain method
     * @param mu measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult kozenyCarmanPressureGradient(Measured diameter, Measured voidage, Measured velocity, Measured rhoFluid, Measured mu) {
        return Propagation.kozenyCarmanPressureGradientPropagate(
            new double[] {diameter.value(), voidage.value(), velocity.value(), rhoFluid.value(), mu.value()}, new double[] {diameter.stdDev(), voidage.stdDev(), velocity.stdDev(), rhoFluid.stdDev(), mu.stdDev()}, null);
    }

    /** Compute ergun superficial velocity with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param diameter measured input in the units of the plain method
     * @param voidage measured input in the units of the plain method
     * @param gradient measured input in the units of the plain method
     * @param rhoFluid measured input in the units of the plain method
     * @param mu measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult ergunSuperficialVelocity(Measured diameter, Measured voidage, Measured gradient, Measured rhoFluid, Measured mu) {
        return Propagation.ergunSuperficialVelocityPropagate(
            new double[] {diameter.value(), voidage.value(), gradient.value(), rhoFluid.value(), mu.value()}, new double[] {diameter.stdDev(), voidage.stdDev(), gradient.stdDev(), rhoFluid.stdDev(), mu.stdDev()}, null);
    }

    /** Compute stokes relaxation time with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param diameter measured input in the units of the plain method
     * @param rhoParticle measured input in the units of the plain method
     * @param mu measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult stokesRelaxationTime(Measured diameter, Measured rhoParticle, Measured mu) {
        return Propagation.stokesRelaxationTimePropagate(
            new double[] {diameter.value(), rhoParticle.value(), mu.value()}, new double[] {diameter.stdDev(), rhoParticle.stdDev(), mu.stdDev()}, null);
    }

    /** Compute stokes transient velocity with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param time measured input in the units of the plain method
     * @param tau measured input in the units of the plain method
     * @param v0 measured input in the units of the plain method
     * @param vTerminal measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult stokesTransientVelocity(Measured time, Measured tau, Measured v0, Measured vTerminal) {
        return Propagation.stokesTransientVelocityPropagate(
            new double[] {time.value(), tau.value(), v0.value(), vTerminal.value()}, new double[] {time.stdDev(), tau.stdDev(), v0.stdDev(), vTerminal.stdDev()}, null);
    }

    /** Compute stokes transient distance with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param time measured input in the units of the plain method
     * @param tau measured input in the units of the plain method
     * @param v0 measured input in the units of the plain method
     * @param vTerminal measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult stokesTransientDistance(Measured time, Measured tau, Measured v0, Measured vTerminal) {
        return Propagation.stokesTransientDistancePropagate(
            new double[] {time.value(), tau.value(), v0.value(), vTerminal.value()}, new double[] {time.stdDev(), tau.stdDev(), v0.stdDev(), vTerminal.stdDev()}, null);
    }

    /** Compute stokes terminal velocity with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param diameter measured input in the units of the plain method
     * @param rhoParticle measured input in the units of the plain method
     * @param rhoFluid measured input in the units of the plain method
     * @param mu measured input in the units of the plain method
     * @param g measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult stokesTerminalVelocity(Measured diameter, Measured rhoParticle, Measured rhoFluid, Measured mu, Measured g) {
        return Propagation.stokesTerminalVelocityPropagate(
            new double[] {diameter.value(), rhoParticle.value(), rhoFluid.value(), mu.value(), g.value()}, new double[] {diameter.stdDev(), rhoParticle.stdDev(), rhoFluid.stdDev(), mu.stdDev(), g.stdDev()}, null);
    }

    /** Compute fluidized bed pressure drop with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param height measured input in the units of the plain method
     * @param voidage measured input in the units of the plain method
     * @param rhoParticle measured input in the units of the plain method
     * @param rhoFluid measured input in the units of the plain method
     * @param g measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult fluidizedBedPressureDrop(Measured height, Measured voidage, Measured rhoParticle, Measured rhoFluid, Measured g) {
        return Propagation.fluidizedBedPressureDropPropagate(
            new double[] {height.value(), voidage.value(), rhoParticle.value(), rhoFluid.value(), g.value()}, new double[] {height.stdDev(), voidage.stdDev(), rhoParticle.stdDev(), rhoFluid.stdDev(), g.stdDev()}, null);
    }

    /** Compute bed height at voidage with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param height0 measured input in the units of the plain method
     * @param voidage0 measured input in the units of the plain method
     * @param voidage measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult bedHeightAtVoidage(Measured height0, Measured voidage0, Measured voidage) {
        return Propagation.bedHeightAtVoidagePropagate(
            new double[] {height0.value(), voidage0.value(), voidage.value()}, new double[] {height0.stdDev(), voidage0.stdDev(), voidage.stdDev()}, null);
    }

    /** Compute richardson minimum fluidization reynolds with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param ar measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult richardsonMinimumFluidizationReynolds(Measured ar) {
        return Propagation.richardsonMinimumFluidizationReynoldsPropagate(
            new double[] {ar.value()}, new double[] {ar.stdDev()}, null);
    }

    /** Compute saxena vogel minimum fluidization reynolds with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param ar measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult saxenaVogelMinimumFluidizationReynolds(Measured ar) {
        return Propagation.saxenaVogelMinimumFluidizationReynoldsPropagate(
            new double[] {ar.value()}, new double[] {ar.stdDev()}, null);
    }

    /** Compute babu minimum fluidization reynolds with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param ar measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult babuMinimumFluidizationReynolds(Measured ar) {
        return Propagation.babuMinimumFluidizationReynoldsPropagate(
            new double[] {ar.value()}, new double[] {ar.stdDev()}, null);
    }

    /** Compute thonglimp minimum fluidization reynolds with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param ar measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult thonglimpMinimumFluidizationReynolds(Measured ar) {
        return Propagation.thonglimpMinimumFluidizationReynoldsPropagate(
            new double[] {ar.value()}, new double[] {ar.stdDev()}, null);
    }

    /** Compute francis wall factor with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param wallRatio measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult francisWallFactor(Measured wallRatio) {
        return Propagation.francisWallFactorPropagate(
            new double[] {wallRatio.value()}, new double[] {wallRatio.stdDev()}, null);
    }

    /** Compute haberman sayre wall factor with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param wallRatio measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult habermanSayreWallFactor(Measured wallRatio) {
        return Propagation.habermanSayreWallFactorPropagate(
            new double[] {wallRatio.value()}, new double[] {wallRatio.stdDev()}, null);
    }

    /** Compute munroe wall factor with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param wallRatio measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult munroeWallFactor(Measured wallRatio) {
        return Propagation.munroeWallFactorPropagate(
            new double[] {wallRatio.value()}, new double[] {wallRatio.stdDev()}, null);
    }

    /** Compute di felice wall factor with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @param wallRatio measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult diFeliceWallFactor(Measured re, Measured wallRatio) {
        return Propagation.diFeliceWallFactorPropagate(
            new double[] {re.value(), wallRatio.value()}, new double[] {re.stdDev(), wallRatio.stdDev()}, null);
    }

    /** Compute dimensionless diameter with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param diameter measured input in the units of the plain method
     * @param rhoParticle measured input in the units of the plain method
     * @param rhoFluid measured input in the units of the plain method
     * @param mu measured input in the units of the plain method
     * @param g measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult dimensionlessDiameter(Measured diameter, Measured rhoParticle, Measured rhoFluid, Measured mu, Measured g) {
        return Propagation.dimensionlessDiameterPropagate(
            new double[] {diameter.value(), rhoParticle.value(), rhoFluid.value(), mu.value(), g.value()}, new double[] {diameter.stdDev(), rhoParticle.stdDev(), rhoFluid.stdDev(), mu.stdDev(), g.stdDev()}, null);
    }

    /** Compute dimensionless velocity with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param velocity measured input in the units of the plain method
     * @param rhoParticle measured input in the units of the plain method
     * @param rhoFluid measured input in the units of the plain method
     * @param mu measured input in the units of the plain method
     * @param g measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult dimensionlessVelocity(Measured velocity, Measured rhoParticle, Measured rhoFluid, Measured mu, Measured g) {
        return Propagation.dimensionlessVelocityPropagate(
            new double[] {velocity.value(), rhoParticle.value(), rhoFluid.value(), mu.value(), g.value()}, new double[] {velocity.stdDev(), rhoParticle.stdDev(), rhoFluid.stdDev(), mu.stdDev(), g.stdDev()}, null);
    }

    /** Compute stokes number with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param velocity measured input in the units of the plain method
     * @param diameter measured input in the units of the plain method
     * @param rhoParticle measured input in the units of the plain method
     * @param mu measured input in the units of the plain method
     * @param length measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult stokesNumber(Measured velocity, Measured diameter, Measured rhoParticle, Measured mu, Measured length) {
        return Propagation.stokesNumberPropagate(
            new double[] {velocity.value(), diameter.value(), rhoParticle.value(), mu.value(), length.value()}, new double[] {velocity.stdDev(), diameter.stdDev(), rhoParticle.stdDev(), mu.stdDev(), length.stdDev()}, null);
    }

    /** Compute ferguson church dimensionless velocity with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param dStar measured input in the units of the plain method
     * @param c1 measured input in the units of the plain method
     * @param c2 measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult fergusonChurchDimensionlessVelocity(Measured dStar, Measured c1, Measured c2) {
        return Propagation.fergusonChurchDimensionlessVelocityPropagate(
            new double[] {dStar.value(), c1.value(), c2.value()}, new double[] {dStar.stdDev(), c1.stdDev(), c2.stdDev()}, null);
    }

    /** Compute hadamard rybczynski factor with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param viscosityRatio measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult hadamardRybczynskiFactor(Measured viscosityRatio) {
        return Propagation.hadamardRybczynskiFactorPropagate(
            new double[] {viscosityRatio.value()}, new double[] {viscosityRatio.stdDev()}, null);
    }

    /** Compute hadamard rybczynski drag coefficient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @param viscosityRatio measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult hadamardRybczynskiDragCoefficient(Measured re, Measured viscosityRatio) {
        return Propagation.hadamardRybczynskiDragCoefficientPropagate(
            new double[] {re.value(), viscosityRatio.value()}, new double[] {re.stdDev(), viscosityRatio.stdDev()}, null);
    }

    /** Compute hadamard rybczynski terminal velocity with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param diameter measured input in the units of the plain method
     * @param rhoParticle measured input in the units of the plain method
     * @param rhoFluid measured input in the units of the plain method
     * @param mu measured input in the units of the plain method
     * @param muParticle measured input in the units of the plain method
     * @param g measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult hadamardRybczynskiTerminalVelocity(Measured diameter, Measured rhoParticle, Measured rhoFluid, Measured mu, Measured muParticle, Measured g) {
        return Propagation.hadamardRybczynskiTerminalVelocityPropagate(
            new double[] {diameter.value(), rhoParticle.value(), rhoFluid.value(), mu.value(), muParticle.value(), g.value()}, new double[] {diameter.stdDev(), rhoParticle.stdDev(), rhoFluid.stdDev(), mu.stdDev(), muParticle.stdDev(), g.stdDev()}, null);
    }

    /** Compute holzer sommerfeld drag coefficient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @param sphericity measured input in the units of the plain method
     * @param crosswiseSphericity measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult holzerSommerfeldDragCoefficient(Measured re, Measured sphericity, Measured crosswiseSphericity) {
        return Propagation.holzerSommerfeldDragCoefficientPropagate(
            new double[] {re.value(), sphericity.value(), crosswiseSphericity.value()}, new double[] {re.stdDev(), sphericity.stdDev(), crosswiseSphericity.stdDev()}, null);
    }

    /** Compute tran cong drag coefficient with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @param diameterRatio measured input in the units of the plain method
     * @param circularity measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult tranCongDragCoefficient(Measured re, Measured diameterRatio, Measured circularity) {
        return Propagation.tranCongDragCoefficientPropagate(
            new double[] {re.value(), diameterRatio.value(), circularity.value()}, new double[] {re.stdDev(), diameterRatio.stdDev(), circularity.stdDev()}, null);
    }

    /** Compute power law particle reynolds number with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param velocity measured input in the units of the plain method
     * @param diameter measured input in the units of the plain method
     * @param rhoFluid measured input in the units of the plain method
     * @param consistency measured input in the units of the plain method
     * @param flowIndex measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult powerLawParticleReynoldsNumber(Measured velocity, Measured diameter, Measured rhoFluid, Measured consistency, Measured flowIndex) {
        return Propagation.powerLawParticleReynoldsNumberPropagate(
            new double[] {velocity.value(), diameter.value(), rhoFluid.value(), consistency.value(), flowIndex.value()}, new double[] {velocity.stdDev(), diameter.stdDev(), rhoFluid.stdDev(), consistency.stdDev(), flowIndex.stdDev()}, null);
    }

    /** Compute power law drag coefficient amu with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @param flowIndex measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult powerLawDragCoefficientAmu(Measured re, Measured flowIndex) {
        return Propagation.powerLawDragCoefficientAmuPropagate(
            new double[] {re.value(), flowIndex.value()}, new double[] {re.stdDev(), flowIndex.stdDev()}, null);
    }

    /** Compute power law drag coefficient kmy with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @param flowIndex measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult powerLawDragCoefficientKmy(Measured re, Measured flowIndex) {
        return Propagation.powerLawDragCoefficientKmyPropagate(
            new double[] {re.value(), flowIndex.value()}, new double[] {re.stdDev(), flowIndex.stdDev()}, null);
    }

    /** Compute power law terminal velocity amu with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param diameter measured input in the units of the plain method
     * @param rhoParticle measured input in the units of the plain method
     * @param rhoFluid measured input in the units of the plain method
     * @param consistency measured input in the units of the plain method
     * @param flowIndex measured input in the units of the plain method
     * @param g measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult powerLawTerminalVelocityAmu(Measured diameter, Measured rhoParticle, Measured rhoFluid, Measured consistency, Measured flowIndex, Measured g) {
        return Propagation.powerLawTerminalVelocityAmuPropagate(
            new double[] {diameter.value(), rhoParticle.value(), rhoFluid.value(), consistency.value(), flowIndex.value(), g.value()}, new double[] {diameter.stdDev(), rhoParticle.stdDev(), rhoFluid.stdDev(), consistency.stdDev(), flowIndex.stdDev(), g.stdDev()}, null);
    }

    /** Compute power law terminal velocity kmy with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param diameter measured input in the units of the plain method
     * @param rhoParticle measured input in the units of the plain method
     * @param rhoFluid measured input in the units of the plain method
     * @param consistency measured input in the units of the plain method
     * @param flowIndex measured input in the units of the plain method
     * @param g measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult powerLawTerminalVelocityKmy(Measured diameter, Measured rhoParticle, Measured rhoFluid, Measured consistency, Measured flowIndex, Measured g) {
        return Propagation.powerLawTerminalVelocityKmyPropagate(
            new double[] {diameter.value(), rhoParticle.value(), rhoFluid.value(), consistency.value(), flowIndex.value(), g.value()}, new double[] {diameter.stdDev(), rhoParticle.stdDev(), rhoFluid.stdDev(), consistency.stdDev(), flowIndex.stdDev(), g.stdDev()}, null);
    }

    /** Compute gravity yield number with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param yieldStress measured input in the units of the plain method
     * @param diameter measured input in the units of the plain method
     * @param rhoParticle measured input in the units of the plain method
     * @param rhoFluid measured input in the units of the plain method
     * @param g measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult gravityYieldNumber(Measured yieldStress, Measured diameter, Measured rhoParticle, Measured rhoFluid, Measured g) {
        return Propagation.gravityYieldNumberPropagate(
            new double[] {yieldStress.value(), diameter.value(), rhoParticle.value(), rhoFluid.value(), g.value()}, new double[] {yieldStress.stdDev(), diameter.stdDev(), rhoParticle.stdDev(), rhoFluid.stdDev(), g.stdDev()}, null);
    }

    /** Compute eotvos number with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param diameter measured input in the units of the plain method
     * @param rhoParticle measured input in the units of the plain method
     * @param rhoFluid measured input in the units of the plain method
     * @param surfaceTension measured input in the units of the plain method
     * @param g measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult eotvosNumber(Measured diameter, Measured rhoParticle, Measured rhoFluid, Measured surfaceTension, Measured g) {
        return Propagation.eotvosNumberPropagate(
            new double[] {diameter.value(), rhoParticle.value(), rhoFluid.value(), surfaceTension.value(), g.value()}, new double[] {diameter.stdDev(), rhoParticle.stdDev(), rhoFluid.stdDev(), surfaceTension.stdDev(), g.stdDev()}, null);
    }

    /** Compute morton number with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param rhoParticle measured input in the units of the plain method
     * @param rhoFluid measured input in the units of the plain method
     * @param mu measured input in the units of the plain method
     * @param surfaceTension measured input in the units of the plain method
     * @param g measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult mortonNumber(Measured rhoParticle, Measured rhoFluid, Measured mu, Measured surfaceTension, Measured g) {
        return Propagation.mortonNumberPropagate(
            new double[] {rhoParticle.value(), rhoFluid.value(), mu.value(), surfaceTension.value(), g.value()}, new double[] {rhoParticle.stdDev(), rhoFluid.stdDev(), mu.stdDev(), surfaceTension.stdDev(), g.stdDev()}, null);
    }

    /** Compute mendelson bubble velocity with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param diameter measured input in the units of the plain method
     * @param rhoFluid measured input in the units of the plain method
     * @param surfaceTension measured input in the units of the plain method
     * @param g measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult mendelsonBubbleVelocity(Measured diameter, Measured rhoFluid, Measured surfaceTension, Measured g) {
        return Propagation.mendelsonBubbleVelocityPropagate(
            new double[] {diameter.value(), rhoFluid.value(), surfaceTension.value(), g.value()}, new double[] {diameter.stdDev(), rhoFluid.stdDev(), surfaceTension.stdDev(), g.stdDev()}, null);
    }

    /** Compute davies taylor bubble velocity with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param curvatureRadius measured input in the units of the plain method
     * @param g measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult daviesTaylorBubbleVelocity(Measured curvatureRadius, Measured g) {
        return Propagation.daviesTaylorBubbleVelocityPropagate(
            new double[] {curvatureRadius.value(), g.value()}, new double[] {curvatureRadius.stdDev(), g.stdDev()}, null);
    }

    /** Compute bubble drag coefficient tomiyama clean with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @param eotvos measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult bubbleDragCoefficientTomiyamaClean(Measured re, Measured eotvos) {
        return Propagation.bubbleDragCoefficientTomiyamaCleanPropagate(
            new double[] {re.value(), eotvos.value()}, new double[] {re.stdDev(), eotvos.stdDev()}, null);
    }

    /** Compute bubble drag coefficient tomiyama contaminated with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param re measured input in the units of the plain method
     * @param eotvos measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult bubbleDragCoefficientTomiyamaContaminated(Measured re, Measured eotvos) {
        return Propagation.bubbleDragCoefficientTomiyamaContaminatedPropagate(
            new double[] {re.value(), eotvos.value()}, new double[] {re.stdDev(), eotvos.stdDev()}, null);
    }

    /** Compute distorted drag coefficient ishii zuber with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param eotvos measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult distortedDragCoefficientIshiiZuber(Measured eotvos) {
        return Propagation.distortedDragCoefficientIshiiZuberPropagate(
            new double[] {eotvos.value()}, new double[] {eotvos.stdDev()}, null);
    }

    /** Compute grace terminal velocity with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param diameter measured input in the units of the plain method
     * @param rhoParticle measured input in the units of the plain method
     * @param rhoFluid measured input in the units of the plain method
     * @param mu measured input in the units of the plain method
     * @param surfaceTension measured input in the units of the plain method
     * @param g measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult graceTerminalVelocity(Measured diameter, Measured rhoParticle, Measured rhoFluid, Measured mu, Measured surfaceTension, Measured g) {
        return Propagation.graceTerminalVelocityPropagate(
            new double[] {diameter.value(), rhoParticle.value(), rhoFluid.value(), mu.value(), surfaceTension.value(), g.value()}, new double[] {diameter.stdDev(), rhoParticle.stdDev(), rhoFluid.stdDev(), mu.stdDev(), surfaceTension.stdDev(), g.stdDev()}, null);
    }

    /** Compute random bed voidage jeschar with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param diameterRatio measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult randomBedVoidageJeschar(Measured diameterRatio) {
        return Propagation.randomBedVoidageJescharPropagate(
            new double[] {diameterRatio.value()}, new double[] {diameterRatio.stdDev()}, null);
    }

    /** Compute random bed voidage dixon with measured inputs, independent by default.
     * For correlated inputs call the Propagate method in {@link Propagation}.
     * @param diameterRatio measured input in the units of the plain method
     * @return the value, standard deviation and gradient
     */
    public static MeasuredResult randomBedVoidageDixon(Measured diameterRatio) {
        return Propagation.randomBedVoidageDixonPropagate(
            new double[] {diameterRatio.value()}, new double[] {diameterRatio.stdDev()}, null);
    }
    // END generated measured overloads
}
