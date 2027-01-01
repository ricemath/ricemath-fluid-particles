// DO NOT EDIT: written by python3 -I tools/gen_kotlin.py from the Java sources.
@file:JvmName("Functions")

package com.ricemath.fluidparticles.kotlin

import com.ricemath.fluidparticles.FluidParticles
import com.ricemath.fluidparticles.Propagation

/**
 * Library version.
 * C function: `rm_fluidparticles_version`.
 * @return native semantic version
 */
fun version(): String =
    FluidParticles.version()

/**
 * Decode an encoded native status.
 * C function: `rm_fluidparticles_error_kind`.
 * @param code native status
 * @return category enum
 */
fun errorKind(code: Int): ErrorKind =
    FluidParticles.errorKind(code)

/**
 * Name a native error category.
 * C function: `rm_fluidparticles_error_kind_name`.
 * @param code native status
 * @return category name
 */
fun errorKindName(code: Int): String =
    FluidParticles.errorKindName(code)

/**
 * Compute particle reynolds number in double precision.
 * C function: `rm_fluidparticles_particle_reynolds_number`.
 * @param velocity velocity input; see the user page for units and limits
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @return calculated double value
 */
fun particleReynoldsNumber(velocity: Double, diameter: Double, rhoFluid: Double, mu: Double): Double =
    FluidParticles.particleReynoldsNumber(velocity, diameter, rhoFluid, mu)

/**
 * Compute particle reynolds number in single precision.
 * C function: `rm_fluidparticles_particle_reynolds_number_f32`.
 * @param velocity velocity input; see the user page for units and limits
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @return calculated float value
 */
fun particleReynoldsNumber(velocity: Float, diameter: Float, rhoFluid: Float, mu: Float): Float =
    FluidParticles.particleReynoldsNumber(velocity, diameter, rhoFluid, mu)

/**
 * Compute packed bed reynolds number in double precision.
 * C function: `rm_fluidparticles_packed_bed_reynolds_number`.
 * @param velocity velocity input; see the user page for units and limits
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param voidage voidage input; see the user page for units and limits
 * @return calculated double value
 */
fun packedBedReynoldsNumber(velocity: Double, diameter: Double, rhoFluid: Double, mu: Double, voidage: Double): Double =
    FluidParticles.packedBedReynoldsNumber(velocity, diameter, rhoFluid, mu, voidage)

/**
 * Compute packed bed reynolds number in single precision.
 * C function: `rm_fluidparticles_packed_bed_reynolds_number_f32`.
 * @param velocity velocity input; see the user page for units and limits
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param voidage voidage input; see the user page for units and limits
 * @return calculated float value
 */
fun packedBedReynoldsNumber(velocity: Float, diameter: Float, rhoFluid: Float, mu: Float, voidage: Float): Float =
    FluidParticles.packedBedReynoldsNumber(velocity, diameter, rhoFluid, mu, voidage)

/**
 * Compute archimedes number in double precision.
 * C function: `rm_fluidparticles_archimedes_number`.
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated double value
 */
fun archimedesNumber(diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double): Double =
    FluidParticles.archimedesNumber(diameter, rhoParticle, rhoFluid, mu, g)

/**
 * Compute archimedes number in single precision.
 * C function: `rm_fluidparticles_archimedes_number_f32`.
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated float value
 */
fun archimedesNumber(diameter: Float, rhoParticle: Float, rhoFluid: Float, mu: Float, g: Float): Float =
    FluidParticles.archimedesNumber(diameter, rhoParticle, rhoFluid, mu, g)

/**
 * Compute stokes drag coefficient in double precision.
 * C function: `rm_fluidparticles_stokes_drag_coefficient`.
 * @param re re input; see the user page for units and limits
 * @return calculated double value
 */
fun stokesDragCoefficient(re: Double): Double =
    FluidParticles.stokesDragCoefficient(re)

/**
 * Compute stokes drag coefficient in single precision.
 * C function: `rm_fluidparticles_stokes_drag_coefficient_f32`.
 * @param re re input; see the user page for units and limits
 * @return calculated float value
 */
fun stokesDragCoefficient(re: Float): Float =
    FluidParticles.stokesDragCoefficient(re)

/**
 * Compute oseen drag coefficient in double precision.
 * C function: `rm_fluidparticles_oseen_drag_coefficient`.
 * @param re re input; see the user page for units and limits
 * @return calculated double value
 */
fun oseenDragCoefficient(re: Double): Double =
    FluidParticles.oseenDragCoefficient(re)

/**
 * Compute oseen drag coefficient in single precision.
 * C function: `rm_fluidparticles_oseen_drag_coefficient_f32`.
 * @param re re input; see the user page for units and limits
 * @return calculated float value
 */
fun oseenDragCoefficient(re: Float): Float =
    FluidParticles.oseenDragCoefficient(re)

/**
 * Compute schiller naumann drag coefficient in double precision.
 * C function: `rm_fluidparticles_schiller_naumann_drag_coefficient`.
 * @param re re input; see the user page for units and limits
 * @return calculated double value
 */
fun schillerNaumannDragCoefficient(re: Double): Double =
    FluidParticles.schillerNaumannDragCoefficient(re)

/**
 * Compute schiller naumann drag coefficient in single precision.
 * C function: `rm_fluidparticles_schiller_naumann_drag_coefficient_f32`.
 * @param re re input; see the user page for units and limits
 * @return calculated float value
 */
fun schillerNaumannDragCoefficient(re: Float): Float =
    FluidParticles.schillerNaumannDragCoefficient(re)

/**
 * Compute clift gauvin drag coefficient in double precision.
 * C function: `rm_fluidparticles_clift_gauvin_drag_coefficient`.
 * @param re re input; see the user page for units and limits
 * @return calculated double value
 */
fun cliftGauvinDragCoefficient(re: Double): Double =
    FluidParticles.cliftGauvinDragCoefficient(re)

/**
 * Compute clift gauvin drag coefficient in single precision.
 * C function: `rm_fluidparticles_clift_gauvin_drag_coefficient_f32`.
 * @param re re input; see the user page for units and limits
 * @return calculated float value
 */
fun cliftGauvinDragCoefficient(re: Float): Float =
    FluidParticles.cliftGauvinDragCoefficient(re)

/**
 * Compute haider levenspiel drag coefficient in double precision.
 * C function: `rm_fluidparticles_haider_levenspiel_drag_coefficient`.
 * @param re re input; see the user page for units and limits
 * @return calculated double value
 */
fun haiderLevenspielDragCoefficient(re: Double): Double =
    FluidParticles.haiderLevenspielDragCoefficient(re)

/**
 * Compute haider levenspiel drag coefficient in single precision.
 * C function: `rm_fluidparticles_haider_levenspiel_drag_coefficient_f32`.
 * @param re re input; see the user page for units and limits
 * @return calculated float value
 */
fun haiderLevenspielDragCoefficient(re: Float): Float =
    FluidParticles.haiderLevenspielDragCoefficient(re)

/**
 * Compute morrison drag coefficient in double precision.
 * C function: `rm_fluidparticles_morrison_drag_coefficient`.
 * @param re re input; see the user page for units and limits
 * @return calculated double value
 */
fun morrisonDragCoefficient(re: Double): Double =
    FluidParticles.morrisonDragCoefficient(re)

/**
 * Compute morrison drag coefficient in single precision.
 * C function: `rm_fluidparticles_morrison_drag_coefficient_f32`.
 * @param re re input; see the user page for units and limits
 * @return calculated float value
 */
fun morrisonDragCoefficient(re: Float): Float =
    FluidParticles.morrisonDragCoefficient(re)

/**
 * Compute almedeij drag coefficient in double precision.
 * C function: `rm_fluidparticles_almedeij_drag_coefficient`.
 * @param re re input; see the user page for units and limits
 * @return calculated double value
 */
fun almedeijDragCoefficient(re: Double): Double =
    FluidParticles.almedeijDragCoefficient(re)

/**
 * Compute almedeij drag coefficient in single precision.
 * C function: `rm_fluidparticles_almedeij_drag_coefficient_f32`.
 * @param re re input; see the user page for units and limits
 * @return calculated float value
 */
fun almedeijDragCoefficient(re: Float): Float =
    FluidParticles.almedeijDragCoefficient(re)

/**
 * Compute ceylan drag coefficient in double precision.
 * C function: `rm_fluidparticles_ceylan_drag_coefficient`.
 * @param re re input; see the user page for units and limits
 * @return calculated double value
 */
fun ceylanDragCoefficient(re: Double): Double =
    FluidParticles.ceylanDragCoefficient(re)

/**
 * Compute ceylan drag coefficient in single precision.
 * C function: `rm_fluidparticles_ceylan_drag_coefficient_f32`.
 * @param re re input; see the user page for units and limits
 * @return calculated float value
 */
fun ceylanDragCoefficient(re: Float): Float =
    FluidParticles.ceylanDragCoefficient(re)

/**
 * Compute cheng drag coefficient in double precision.
 * C function: `rm_fluidparticles_cheng_drag_coefficient`.
 * @param re re input; see the user page for units and limits
 * @return calculated double value
 */
fun chengDragCoefficient(re: Double): Double =
    FluidParticles.chengDragCoefficient(re)

/**
 * Compute cheng drag coefficient in single precision.
 * C function: `rm_fluidparticles_cheng_drag_coefficient_f32`.
 * @param re re input; see the user page for units and limits
 * @return calculated float value
 */
fun chengDragCoefficient(re: Float): Float =
    FluidParticles.chengDragCoefficient(re)

/**
 * Compute khan richardson drag coefficient in double precision.
 * C function: `rm_fluidparticles_khan_richardson_drag_coefficient`.
 * @param re re input; see the user page for units and limits
 * @return calculated double value
 */
fun khanRichardsonDragCoefficient(re: Double): Double =
    FluidParticles.khanRichardsonDragCoefficient(re)

/**
 * Compute khan richardson drag coefficient in single precision.
 * C function: `rm_fluidparticles_khan_richardson_drag_coefficient_f32`.
 * @param re re input; see the user page for units and limits
 * @return calculated float value
 */
fun khanRichardsonDragCoefficient(re: Float): Float =
    FluidParticles.khanRichardsonDragCoefficient(re)

/**
 * Compute swamee ojha drag coefficient in double precision.
 * C function: `rm_fluidparticles_swamee_ojha_drag_coefficient`.
 * @param re re input; see the user page for units and limits
 * @return calculated double value
 */
fun swameeOjhaDragCoefficient(re: Double): Double =
    FluidParticles.swameeOjhaDragCoefficient(re)

/**
 * Compute swamee ojha drag coefficient in single precision.
 * C function: `rm_fluidparticles_swamee_ojha_drag_coefficient_f32`.
 * @param re re input; see the user page for units and limits
 * @return calculated float value
 */
fun swameeOjhaDragCoefficient(re: Float): Float =
    FluidParticles.swameeOjhaDragCoefficient(re)

/**
 * Compute rouse drag coefficient in double precision.
 * C function: `rm_fluidparticles_rouse_drag_coefficient`.
 * @param re re input; see the user page for units and limits
 * @return calculated double value
 */
fun rouseDragCoefficient(re: Double): Double =
    FluidParticles.rouseDragCoefficient(re)

/**
 * Compute rouse drag coefficient in single precision.
 * C function: `rm_fluidparticles_rouse_drag_coefficient_f32`.
 * @param re re input; see the user page for units and limits
 * @return calculated float value
 */
fun rouseDragCoefficient(re: Float): Float =
    FluidParticles.rouseDragCoefficient(re)

/**
 * Compute engelund hansen drag coefficient in double precision.
 * C function: `rm_fluidparticles_engelund_hansen_drag_coefficient`.
 * @param re re input; see the user page for units and limits
 * @return calculated double value
 */
fun engelundHansenDragCoefficient(re: Double): Double =
    FluidParticles.engelundHansenDragCoefficient(re)

/**
 * Compute engelund hansen drag coefficient in single precision.
 * C function: `rm_fluidparticles_engelund_hansen_drag_coefficient_f32`.
 * @param re re input; see the user page for units and limits
 * @return calculated float value
 */
fun engelundHansenDragCoefficient(re: Float): Float =
    FluidParticles.engelundHansenDragCoefficient(re)

/**
 * Compute graf drag coefficient in double precision.
 * C function: `rm_fluidparticles_graf_drag_coefficient`.
 * @param re re input; see the user page for units and limits
 * @return calculated double value
 */
fun grafDragCoefficient(re: Double): Double =
    FluidParticles.grafDragCoefficient(re)

/**
 * Compute graf drag coefficient in single precision.
 * C function: `rm_fluidparticles_graf_drag_coefficient_f32`.
 * @param re re input; see the user page for units and limits
 * @return calculated float value
 */
fun grafDragCoefficient(re: Float): Float =
    FluidParticles.grafDragCoefficient(re)

/**
 * Compute mikhailov freire drag coefficient in double precision.
 * C function: `rm_fluidparticles_mikhailov_freire_drag_coefficient`.
 * @param re re input; see the user page for units and limits
 * @return calculated double value
 */
fun mikhailovFreireDragCoefficient(re: Double): Double =
    FluidParticles.mikhailovFreireDragCoefficient(re)

/**
 * Compute mikhailov freire drag coefficient in single precision.
 * C function: `rm_fluidparticles_mikhailov_freire_drag_coefficient_f32`.
 * @param re re input; see the user page for units and limits
 * @return calculated float value
 */
fun mikhailovFreireDragCoefficient(re: Float): Float =
    FluidParticles.mikhailovFreireDragCoefficient(re)

/**
 * Compute haider levenspiel shape drag coefficient in double precision.
 * C function: `rm_fluidparticles_haider_levenspiel_shape_drag_coefficient`.
 * @param re re input; see the user page for units and limits
 * @param sphericity sphericity input; see the user page for units and limits
 * @return calculated double value
 */
fun haiderLevenspielShapeDragCoefficient(re: Double, sphericity: Double): Double =
    FluidParticles.haiderLevenspielShapeDragCoefficient(re, sphericity)

/**
 * Compute haider levenspiel shape drag coefficient in single precision.
 * C function: `rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_f32`.
 * @param re re input; see the user page for units and limits
 * @param sphericity sphericity input; see the user page for units and limits
 * @return calculated float value
 */
fun haiderLevenspielShapeDragCoefficient(re: Float, sphericity: Float): Float =
    FluidParticles.haiderLevenspielShapeDragCoefficient(re, sphericity)

/**
 * Compute ganser drag coefficient in double precision.
 * C function: `rm_fluidparticles_ganser_drag_coefficient`.
 * @param re re input; see the user page for units and limits
 * @param sphericity sphericity input; see the user page for units and limits
 * @return calculated double value
 */
fun ganserDragCoefficient(re: Double, sphericity: Double): Double =
    FluidParticles.ganserDragCoefficient(re, sphericity)

/**
 * Compute ganser drag coefficient in single precision.
 * C function: `rm_fluidparticles_ganser_drag_coefficient_f32`.
 * @param re re input; see the user page for units and limits
 * @param sphericity sphericity input; see the user page for units and limits
 * @return calculated float value
 */
fun ganserDragCoefficient(re: Float, sphericity: Float): Float =
    FluidParticles.ganserDragCoefficient(re, sphericity)

/**
 * Compute ergun minimum fluidization reynolds in double precision.
 * C function: `rm_fluidparticles_ergun_minimum_fluidization_reynolds`.
 * @param ar ar input; see the user page for units and limits
 * @param voidage voidage input; see the user page for units and limits
 * @param sphericity sphericity input; see the user page for units and limits
 * @return calculated double value
 */
fun ergunMinimumFluidizationReynolds(ar: Double, voidage: Double, sphericity: Double): Double =
    FluidParticles.ergunMinimumFluidizationReynolds(ar, voidage, sphericity)

/**
 * Compute ergun minimum fluidization reynolds in single precision.
 * C function: `rm_fluidparticles_ergun_minimum_fluidization_reynolds_f32`.
 * @param ar ar input; see the user page for units and limits
 * @param voidage voidage input; see the user page for units and limits
 * @param sphericity sphericity input; see the user page for units and limits
 * @return calculated float value
 */
fun ergunMinimumFluidizationReynolds(ar: Float, voidage: Float, sphericity: Float): Float =
    FluidParticles.ergunMinimumFluidizationReynolds(ar, voidage, sphericity)

/**
 * Compute wen yu minimum fluidization reynolds in double precision.
 * C function: `rm_fluidparticles_wen_yu_minimum_fluidization_reynolds`.
 * @param ar ar input; see the user page for units and limits
 * @return calculated double value
 */
fun wenYuMinimumFluidizationReynolds(ar: Double): Double =
    FluidParticles.wenYuMinimumFluidizationReynolds(ar)

/**
 * Compute wen yu minimum fluidization reynolds in single precision.
 * C function: `rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_f32`.
 * @param ar ar input; see the user page for units and limits
 * @return calculated float value
 */
fun wenYuMinimumFluidizationReynolds(ar: Float): Float =
    FluidParticles.wenYuMinimumFluidizationReynolds(ar)

/**
 * Compute chitester minimum fluidization reynolds in double precision.
 * C function: `rm_fluidparticles_chitester_minimum_fluidization_reynolds`.
 * @param ar ar input; see the user page for units and limits
 * @return calculated double value
 */
fun chitesterMinimumFluidizationReynolds(ar: Double): Double =
    FluidParticles.chitesterMinimumFluidizationReynolds(ar)

/**
 * Compute chitester minimum fluidization reynolds in single precision.
 * C function: `rm_fluidparticles_chitester_minimum_fluidization_reynolds_f32`.
 * @param ar ar input; see the user page for units and limits
 * @return calculated float value
 */
fun chitesterMinimumFluidizationReynolds(ar: Float): Float =
    FluidParticles.chitesterMinimumFluidizationReynolds(ar)

/**
 * Compute grace minimum fluidization reynolds in double precision.
 * C function: `rm_fluidparticles_grace_minimum_fluidization_reynolds`.
 * @param ar ar input; see the user page for units and limits
 * @return calculated double value
 */
fun graceMinimumFluidizationReynolds(ar: Double): Double =
    FluidParticles.graceMinimumFluidizationReynolds(ar)

/**
 * Compute grace minimum fluidization reynolds in single precision.
 * C function: `rm_fluidparticles_grace_minimum_fluidization_reynolds_f32`.
 * @param ar ar input; see the user page for units and limits
 * @return calculated float value
 */
fun graceMinimumFluidizationReynolds(ar: Float): Float =
    FluidParticles.graceMinimumFluidizationReynolds(ar)

/**
 * Compute wen yu voidage inertial in double precision.
 * C function: `rm_fluidparticles_wen_yu_voidage_inertial`.
 * @param sphericity sphericity input; see the user page for units and limits
 * @return calculated double value
 */
fun wenYuVoidageInertial(sphericity: Double): Double =
    FluidParticles.wenYuVoidageInertial(sphericity)

/**
 * Compute wen yu voidage inertial in single precision.
 * C function: `rm_fluidparticles_wen_yu_voidage_inertial_f32`.
 * @param sphericity sphericity input; see the user page for units and limits
 * @return calculated float value
 */
fun wenYuVoidageInertial(sphericity: Float): Float =
    FluidParticles.wenYuVoidageInertial(sphericity)

/**
 * Compute wen yu voidage viscous in double precision.
 * C function: `rm_fluidparticles_wen_yu_voidage_viscous`.
 * @param sphericity sphericity input; see the user page for units and limits
 * @return calculated double value
 */
fun wenYuVoidageViscous(sphericity: Double): Double =
    FluidParticles.wenYuVoidageViscous(sphericity)

/**
 * Compute wen yu voidage viscous in single precision.
 * C function: `rm_fluidparticles_wen_yu_voidage_viscous_f32`.
 * @param sphericity sphericity input; see the user page for units and limits
 * @return calculated float value
 */
fun wenYuVoidageViscous(sphericity: Float): Float =
    FluidParticles.wenYuVoidageViscous(sphericity)

/**
 * Compute richardson zaki exponent in double precision.
 * C function: `rm_fluidparticles_richardson_zaki_exponent`.
 * @param re re input; see the user page for units and limits
 * @param wallRatio wallRatio input; see the user page for units and limits
 * @return calculated double value
 */
fun richardsonZakiExponent(re: Double, wallRatio: Double): Double =
    FluidParticles.richardsonZakiExponent(re, wallRatio)

/**
 * Compute richardson zaki exponent in single precision.
 * C function: `rm_fluidparticles_richardson_zaki_exponent_f32`.
 * @param re re input; see the user page for units and limits
 * @param wallRatio wallRatio input; see the user page for units and limits
 * @return calculated float value
 */
fun richardsonZakiExponent(re: Float, wallRatio: Float): Float =
    FluidParticles.richardsonZakiExponent(re, wallRatio)

/**
 * Compute garside al dibouni exponent in double precision.
 * C function: `rm_fluidparticles_garside_al_dibouni_exponent`.
 * @param re re input; see the user page for units and limits
 * @return calculated double value
 */
fun garsideAlDibouniExponent(re: Double): Double =
    FluidParticles.garsideAlDibouniExponent(re)

/**
 * Compute garside al dibouni exponent in single precision.
 * C function: `rm_fluidparticles_garside_al_dibouni_exponent_f32`.
 * @param re re input; see the user page for units and limits
 * @return calculated float value
 */
fun garsideAlDibouniExponent(re: Float): Float =
    FluidParticles.garsideAlDibouniExponent(re)

/**
 * Compute rowe exponent in double precision.
 * C function: `rm_fluidparticles_rowe_exponent`.
 * @param re re input; see the user page for units and limits
 * @return calculated double value
 */
fun roweExponent(re: Double): Double =
    FluidParticles.roweExponent(re)

/**
 * Compute rowe exponent in single precision.
 * C function: `rm_fluidparticles_rowe_exponent_f32`.
 * @param re re input; see the user page for units and limits
 * @return calculated float value
 */
fun roweExponent(re: Float): Float =
    FluidParticles.roweExponent(re)

/**
 * Compute hindered settling velocity in double precision.
 * C function: `rm_fluidparticles_hindered_settling_velocity`.
 * @param vTerminal vTerminal input; see the user page for units and limits
 * @param voidage voidage input; see the user page for units and limits
 * @param n n input; see the user page for units and limits
 * @return calculated double value
 */
fun hinderedSettlingVelocity(vTerminal: Double, voidage: Double, n: Double): Double =
    FluidParticles.hinderedSettlingVelocity(vTerminal, voidage, n)

/**
 * Compute hindered settling velocity in single precision.
 * C function: `rm_fluidparticles_hindered_settling_velocity_f32`.
 * @param vTerminal vTerminal input; see the user page for units and limits
 * @param voidage voidage input; see the user page for units and limits
 * @param n n input; see the user page for units and limits
 * @return calculated float value
 */
fun hinderedSettlingVelocity(vTerminal: Float, voidage: Float, n: Float): Float =
    FluidParticles.hinderedSettlingVelocity(vTerminal, voidage, n)

/**
 * Compute expanded bed voidage in double precision.
 * C function: `rm_fluidparticles_expanded_bed_voidage`.
 * @param velocity velocity input; see the user page for units and limits
 * @param vTerminal vTerminal input; see the user page for units and limits
 * @param n n input; see the user page for units and limits
 * @return calculated double value
 */
fun expandedBedVoidage(velocity: Double, vTerminal: Double, n: Double): Double =
    FluidParticles.expandedBedVoidage(velocity, vTerminal, n)

/**
 * Compute expanded bed voidage in single precision.
 * C function: `rm_fluidparticles_expanded_bed_voidage_f32`.
 * @param velocity velocity input; see the user page for units and limits
 * @param vTerminal vTerminal input; see the user page for units and limits
 * @param n n input; see the user page for units and limits
 * @return calculated float value
 */
fun expandedBedVoidage(velocity: Float, vTerminal: Float, n: Float): Float =
    FluidParticles.expandedBedVoidage(velocity, vTerminal, n)

/**
 * Compute ergun pressure gradient in double precision.
 * C function: `rm_fluidparticles_ergun_pressure_gradient`.
 * @param diameter diameter input; see the user page for units and limits
 * @param voidage voidage input; see the user page for units and limits
 * @param velocity velocity input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @return calculated double value
 */
fun ergunPressureGradient(diameter: Double, voidage: Double, velocity: Double, rhoFluid: Double, mu: Double): Double =
    FluidParticles.ergunPressureGradient(diameter, voidage, velocity, rhoFluid, mu)

/**
 * Compute ergun pressure gradient in single precision.
 * C function: `rm_fluidparticles_ergun_pressure_gradient_f32`.
 * @param diameter diameter input; see the user page for units and limits
 * @param voidage voidage input; see the user page for units and limits
 * @param velocity velocity input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @return calculated float value
 */
fun ergunPressureGradient(diameter: Float, voidage: Float, velocity: Float, rhoFluid: Float, mu: Float): Float =
    FluidParticles.ergunPressureGradient(diameter, voidage, velocity, rhoFluid, mu)

/**
 * Compute kta pressure gradient in double precision.
 * C function: `rm_fluidparticles_kta_pressure_gradient`.
 * @param diameter diameter input; see the user page for units and limits
 * @param voidage voidage input; see the user page for units and limits
 * @param velocity velocity input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @return calculated double value
 */
fun ktaPressureGradient(diameter: Double, voidage: Double, velocity: Double, rhoFluid: Double, mu: Double): Double =
    FluidParticles.ktaPressureGradient(diameter, voidage, velocity, rhoFluid, mu)

/**
 * Compute kta pressure gradient in single precision.
 * C function: `rm_fluidparticles_kta_pressure_gradient_f32`.
 * @param diameter diameter input; see the user page for units and limits
 * @param voidage voidage input; see the user page for units and limits
 * @param velocity velocity input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @return calculated float value
 */
fun ktaPressureGradient(diameter: Float, voidage: Float, velocity: Float, rhoFluid: Float, mu: Float): Float =
    FluidParticles.ktaPressureGradient(diameter, voidage, velocity, rhoFluid, mu)

/**
 * Compute kozeny carman pressure gradient in double precision.
 * C function: `rm_fluidparticles_kozeny_carman_pressure_gradient`.
 * @param diameter diameter input; see the user page for units and limits
 * @param voidage voidage input; see the user page for units and limits
 * @param velocity velocity input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @return calculated double value
 */
fun kozenyCarmanPressureGradient(diameter: Double, voidage: Double, velocity: Double, rhoFluid: Double, mu: Double): Double =
    FluidParticles.kozenyCarmanPressureGradient(diameter, voidage, velocity, rhoFluid, mu)

/**
 * Compute kozeny carman pressure gradient in single precision.
 * C function: `rm_fluidparticles_kozeny_carman_pressure_gradient_f32`.
 * @param diameter diameter input; see the user page for units and limits
 * @param voidage voidage input; see the user page for units and limits
 * @param velocity velocity input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @return calculated float value
 */
fun kozenyCarmanPressureGradient(diameter: Float, voidage: Float, velocity: Float, rhoFluid: Float, mu: Float): Float =
    FluidParticles.kozenyCarmanPressureGradient(diameter, voidage, velocity, rhoFluid, mu)

/**
 * Compute ergun superficial velocity in double precision.
 * C function: `rm_fluidparticles_ergun_superficial_velocity`.
 * @param diameter diameter input; see the user page for units and limits
 * @param voidage voidage input; see the user page for units and limits
 * @param gradient gradient input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @return calculated double value
 */
fun ergunSuperficialVelocity(diameter: Double, voidage: Double, gradient: Double, rhoFluid: Double, mu: Double): Double =
    FluidParticles.ergunSuperficialVelocity(diameter, voidage, gradient, rhoFluid, mu)

/**
 * Compute ergun superficial velocity in single precision.
 * C function: `rm_fluidparticles_ergun_superficial_velocity_f32`.
 * @param diameter diameter input; see the user page for units and limits
 * @param voidage voidage input; see the user page for units and limits
 * @param gradient gradient input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @return calculated float value
 */
fun ergunSuperficialVelocity(diameter: Float, voidage: Float, gradient: Float, rhoFluid: Float, mu: Float): Float =
    FluidParticles.ergunSuperficialVelocity(diameter, voidage, gradient, rhoFluid, mu)

/**
 * Compute stokes relaxation time in double precision.
 * C function: `rm_fluidparticles_stokes_relaxation_time`.
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @return calculated double value
 */
fun stokesRelaxationTime(diameter: Double, rhoParticle: Double, mu: Double): Double =
    FluidParticles.stokesRelaxationTime(diameter, rhoParticle, mu)

/**
 * Compute stokes relaxation time in single precision.
 * C function: `rm_fluidparticles_stokes_relaxation_time_f32`.
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @return calculated float value
 */
fun stokesRelaxationTime(diameter: Float, rhoParticle: Float, mu: Float): Float =
    FluidParticles.stokesRelaxationTime(diameter, rhoParticle, mu)

/**
 * Compute stokes transient velocity in double precision.
 * C function: `rm_fluidparticles_stokes_transient_velocity`.
 * @param time time input; see the user page for units and limits
 * @param tau tau input; see the user page for units and limits
 * @param v0 v0 input; see the user page for units and limits
 * @param vTerminal vTerminal input; see the user page for units and limits
 * @return calculated double value
 */
fun stokesTransientVelocity(time: Double, tau: Double, v0: Double, vTerminal: Double): Double =
    FluidParticles.stokesTransientVelocity(time, tau, v0, vTerminal)

/**
 * Compute stokes transient velocity in single precision.
 * C function: `rm_fluidparticles_stokes_transient_velocity_f32`.
 * @param time time input; see the user page for units and limits
 * @param tau tau input; see the user page for units and limits
 * @param v0 v0 input; see the user page for units and limits
 * @param vTerminal vTerminal input; see the user page for units and limits
 * @return calculated float value
 */
fun stokesTransientVelocity(time: Float, tau: Float, v0: Float, vTerminal: Float): Float =
    FluidParticles.stokesTransientVelocity(time, tau, v0, vTerminal)

/**
 * Compute stokes transient distance in double precision.
 * C function: `rm_fluidparticles_stokes_transient_distance`.
 * @param time time input; see the user page for units and limits
 * @param tau tau input; see the user page for units and limits
 * @param v0 v0 input; see the user page for units and limits
 * @param vTerminal vTerminal input; see the user page for units and limits
 * @return calculated double value
 */
fun stokesTransientDistance(time: Double, tau: Double, v0: Double, vTerminal: Double): Double =
    FluidParticles.stokesTransientDistance(time, tau, v0, vTerminal)

/**
 * Compute stokes transient distance in single precision.
 * C function: `rm_fluidparticles_stokes_transient_distance_f32`.
 * @param time time input; see the user page for units and limits
 * @param tau tau input; see the user page for units and limits
 * @param v0 v0 input; see the user page for units and limits
 * @param vTerminal vTerminal input; see the user page for units and limits
 * @return calculated float value
 */
fun stokesTransientDistance(time: Float, tau: Float, v0: Float, vTerminal: Float): Float =
    FluidParticles.stokesTransientDistance(time, tau, v0, vTerminal)

/**
 * Compute stokes terminal velocity in double precision.
 * C function: `rm_fluidparticles_stokes_terminal_velocity`.
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated double value
 */
fun stokesTerminalVelocity(diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double): Double =
    FluidParticles.stokesTerminalVelocity(diameter, rhoParticle, rhoFluid, mu, g)

/**
 * Compute stokes terminal velocity in single precision.
 * C function: `rm_fluidparticles_stokes_terminal_velocity_f32`.
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated float value
 */
fun stokesTerminalVelocity(diameter: Float, rhoParticle: Float, rhoFluid: Float, mu: Float, g: Float): Float =
    FluidParticles.stokesTerminalVelocity(diameter, rhoParticle, rhoFluid, mu, g)

/**
 * Compute fluidized bed pressure drop in double precision.
 * C function: `rm_fluidparticles_fluidized_bed_pressure_drop`.
 * @param height height input; see the user page for units and limits
 * @param voidage voidage input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated double value
 */
fun fluidizedBedPressureDrop(height: Double, voidage: Double, rhoParticle: Double, rhoFluid: Double, g: Double): Double =
    FluidParticles.fluidizedBedPressureDrop(height, voidage, rhoParticle, rhoFluid, g)

/**
 * Compute fluidized bed pressure drop in single precision.
 * C function: `rm_fluidparticles_fluidized_bed_pressure_drop_f32`.
 * @param height height input; see the user page for units and limits
 * @param voidage voidage input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated float value
 */
fun fluidizedBedPressureDrop(height: Float, voidage: Float, rhoParticle: Float, rhoFluid: Float, g: Float): Float =
    FluidParticles.fluidizedBedPressureDrop(height, voidage, rhoParticle, rhoFluid, g)

/**
 * Compute bed height at voidage in double precision.
 * C function: `rm_fluidparticles_bed_height_at_voidage`.
 * @param height0 height0 input; see the user page for units and limits
 * @param voidage0 voidage0 input; see the user page for units and limits
 * @param voidage voidage input; see the user page for units and limits
 * @return calculated double value
 */
fun bedHeightAtVoidage(height0: Double, voidage0: Double, voidage: Double): Double =
    FluidParticles.bedHeightAtVoidage(height0, voidage0, voidage)

/**
 * Compute bed height at voidage in single precision.
 * C function: `rm_fluidparticles_bed_height_at_voidage_f32`.
 * @param height0 height0 input; see the user page for units and limits
 * @param voidage0 voidage0 input; see the user page for units and limits
 * @param voidage voidage input; see the user page for units and limits
 * @return calculated float value
 */
fun bedHeightAtVoidage(height0: Float, voidage0: Float, voidage: Float): Float =
    FluidParticles.bedHeightAtVoidage(height0, voidage0, voidage)

/**
 * Compute richardson minimum fluidization reynolds in double precision.
 * C function: `rm_fluidparticles_richardson_minimum_fluidization_reynolds`.
 * @param ar ar input; see the user page for units and limits
 * @return calculated double value
 */
fun richardsonMinimumFluidizationReynolds(ar: Double): Double =
    FluidParticles.richardsonMinimumFluidizationReynolds(ar)

/**
 * Compute richardson minimum fluidization reynolds in single precision.
 * C function: `rm_fluidparticles_richardson_minimum_fluidization_reynolds_f32`.
 * @param ar ar input; see the user page for units and limits
 * @return calculated float value
 */
fun richardsonMinimumFluidizationReynolds(ar: Float): Float =
    FluidParticles.richardsonMinimumFluidizationReynolds(ar)

/**
 * Compute saxena vogel minimum fluidization reynolds in double precision.
 * C function: `rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds`.
 * @param ar ar input; see the user page for units and limits
 * @return calculated double value
 */
fun saxenaVogelMinimumFluidizationReynolds(ar: Double): Double =
    FluidParticles.saxenaVogelMinimumFluidizationReynolds(ar)

/**
 * Compute saxena vogel minimum fluidization reynolds in single precision.
 * C function: `rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_f32`.
 * @param ar ar input; see the user page for units and limits
 * @return calculated float value
 */
fun saxenaVogelMinimumFluidizationReynolds(ar: Float): Float =
    FluidParticles.saxenaVogelMinimumFluidizationReynolds(ar)

/**
 * Compute babu minimum fluidization reynolds in double precision.
 * C function: `rm_fluidparticles_babu_minimum_fluidization_reynolds`.
 * @param ar ar input; see the user page for units and limits
 * @return calculated double value
 */
fun babuMinimumFluidizationReynolds(ar: Double): Double =
    FluidParticles.babuMinimumFluidizationReynolds(ar)

/**
 * Compute babu minimum fluidization reynolds in single precision.
 * C function: `rm_fluidparticles_babu_minimum_fluidization_reynolds_f32`.
 * @param ar ar input; see the user page for units and limits
 * @return calculated float value
 */
fun babuMinimumFluidizationReynolds(ar: Float): Float =
    FluidParticles.babuMinimumFluidizationReynolds(ar)

/**
 * Compute thonglimp minimum fluidization reynolds in double precision.
 * C function: `rm_fluidparticles_thonglimp_minimum_fluidization_reynolds`.
 * @param ar ar input; see the user page for units and limits
 * @return calculated double value
 */
fun thonglimpMinimumFluidizationReynolds(ar: Double): Double =
    FluidParticles.thonglimpMinimumFluidizationReynolds(ar)

/**
 * Compute thonglimp minimum fluidization reynolds in single precision.
 * C function: `rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_f32`.
 * @param ar ar input; see the user page for units and limits
 * @return calculated float value
 */
fun thonglimpMinimumFluidizationReynolds(ar: Float): Float =
    FluidParticles.thonglimpMinimumFluidizationReynolds(ar)

/**
 * Compute drag coefficient in double precision.
 * C function: `rm_fluidparticles_drag_coefficient`.
 * @param law law input; see the user page for units and limits
 * @param sphericity sphericity input; see the user page for units and limits
 * @param re re input; see the user page for units and limits
 * @return calculated double value
 */
fun dragCoefficient(law: Int, sphericity: Double = Double.NaN, re: Double): Double =
    FluidParticles.dragCoefficient(law, sphericity, re)

/**
 * Compute drag coefficient in single precision.
 * C function: `rm_fluidparticles_drag_coefficient_f32`.
 * @param law law input; see the user page for units and limits
 * @param sphericity sphericity input; see the user page for units and limits
 * @param re re input; see the user page for units and limits
 * @return calculated float value
 */
fun dragCoefficient(law: Int, sphericity: Float = Float.NaN, re: Float): Float =
    FluidParticles.dragCoefficient(law, sphericity, re)

/**
 * Compute settling velocity in double precision.
 * C function: `rm_fluidparticles_settling_velocity`.
 * @param law law input; see the user page for units and limits
 * @param sphericity sphericity input; see the user page for units and limits
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated double value
 */
fun settlingVelocity(law: Int, sphericity: Double = Double.NaN, diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double): Double =
    FluidParticles.settlingVelocity(law, sphericity, diameter, rhoParticle, rhoFluid, mu, g)

/**
 * Compute settling velocity in single precision.
 * C function: `rm_fluidparticles_settling_velocity_f32`.
 * @param law law input; see the user page for units and limits
 * @param sphericity sphericity input; see the user page for units and limits
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated float value
 */
fun settlingVelocity(law: Int, sphericity: Float = Float.NaN, diameter: Float, rhoParticle: Float, rhoFluid: Float, mu: Float, g: Float): Float =
    FluidParticles.settlingVelocity(law, sphericity, diameter, rhoParticle, rhoFluid, mu, g)

/**
 * Compute terminal reynolds number in double precision.
 * C function: `rm_fluidparticles_terminal_reynolds_number`.
 * @param drag drag coefficient callback
 * @param ar ar input; see the user page for units and limits
 * @param reMax reMax input; see the user page for units and limits
 * @return calculated double value
 */
fun terminalReynoldsNumber(drag: (Double) -> Double, ar: Double, reMax: Double): Double =
    FluidParticles.terminalReynoldsNumber(FluidParticles.DragFunction { drag(it) }, ar, reMax)

/**
 * Compute terminal reynolds number in single precision.
 * C function: `rm_fluidparticles_terminal_reynolds_number_f32`.
 * @param drag drag coefficient callback
 * @param ar ar input; see the user page for units and limits
 * @param reMax reMax input; see the user page for units and limits
 * @return calculated float value
 */
@JvmName("terminalReynoldsNumberF32")
fun terminalReynoldsNumber(drag: (Float) -> Float, ar: Float, reMax: Float): Float =
    FluidParticles.terminalReynoldsNumber(FluidParticles.DragFunctionF32 { drag(it) }, ar, reMax)

/**
 * Compute terminal velocity in double precision.
 * C function: `rm_fluidparticles_terminal_velocity`.
 * @param drag drag coefficient callback
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @param reMax reMax input; see the user page for units and limits
 * @return calculated double value
 */
fun terminalVelocity(drag: (Double) -> Double, diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double, reMax: Double): Double =
    FluidParticles.terminalVelocity(FluidParticles.DragFunction { drag(it) }, diameter, rhoParticle, rhoFluid, mu, g, reMax)

/**
 * Compute terminal velocity in single precision.
 * C function: `rm_fluidparticles_terminal_velocity_f32`.
 * @param drag drag coefficient callback
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @param reMax reMax input; see the user page for units and limits
 * @return calculated float value
 */
@JvmName("terminalVelocityF32")
fun terminalVelocity(drag: (Float) -> Float, diameter: Float, rhoParticle: Float, rhoFluid: Float, mu: Float, g: Float, reMax: Float): Float =
    FluidParticles.terminalVelocity(FluidParticles.DragFunctionF32 { drag(it) }, diameter, rhoParticle, rhoFluid, mu, g, reMax)

/**
 * Compute francis wall factor in double precision.
 * C function: `rm_fluidparticles_francis_wall_factor`.
 * @param wallRatio wallRatio input; see the user page for units and limits
 * @return calculated double value
 */
fun francisWallFactor(wallRatio: Double): Double =
    FluidParticles.francisWallFactor(wallRatio)

/**
 * Compute francis wall factor in single precision.
 * C function: `rm_fluidparticles_francis_wall_factor_f32`.
 * @param wallRatio wallRatio input; see the user page for units and limits
 * @return calculated float value
 */
fun francisWallFactor(wallRatio: Float): Float =
    FluidParticles.francisWallFactor(wallRatio)

/**
 * Compute haberman sayre wall factor in double precision.
 * C function: `rm_fluidparticles_haberman_sayre_wall_factor`.
 * @param wallRatio wallRatio input; see the user page for units and limits
 * @return calculated double value
 */
fun habermanSayreWallFactor(wallRatio: Double): Double =
    FluidParticles.habermanSayreWallFactor(wallRatio)

/**
 * Compute haberman sayre wall factor in single precision.
 * C function: `rm_fluidparticles_haberman_sayre_wall_factor_f32`.
 * @param wallRatio wallRatio input; see the user page for units and limits
 * @return calculated float value
 */
fun habermanSayreWallFactor(wallRatio: Float): Float =
    FluidParticles.habermanSayreWallFactor(wallRatio)

/**
 * Compute munroe wall factor in double precision.
 * C function: `rm_fluidparticles_munroe_wall_factor`.
 * @param wallRatio wallRatio input; see the user page for units and limits
 * @return calculated double value
 */
fun munroeWallFactor(wallRatio: Double): Double =
    FluidParticles.munroeWallFactor(wallRatio)

/**
 * Compute munroe wall factor in single precision.
 * C function: `rm_fluidparticles_munroe_wall_factor_f32`.
 * @param wallRatio wallRatio input; see the user page for units and limits
 * @return calculated float value
 */
fun munroeWallFactor(wallRatio: Float): Float =
    FluidParticles.munroeWallFactor(wallRatio)

/**
 * Compute di felice wall factor in double precision.
 * C function: `rm_fluidparticles_di_felice_wall_factor`.
 * @param re re input; see the user page for units and limits
 * @param wallRatio wallRatio input; see the user page for units and limits
 * @return calculated double value
 */
fun diFeliceWallFactor(re: Double, wallRatio: Double): Double =
    FluidParticles.diFeliceWallFactor(re, wallRatio)

/**
 * Compute di felice wall factor in single precision.
 * C function: `rm_fluidparticles_di_felice_wall_factor_f32`.
 * @param re re input; see the user page for units and limits
 * @param wallRatio wallRatio input; see the user page for units and limits
 * @return calculated float value
 */
fun diFeliceWallFactor(re: Float, wallRatio: Float): Float =
    FluidParticles.diFeliceWallFactor(re, wallRatio)

/**
 * Compute dimensionless diameter in double precision.
 * C function: `rm_fluidparticles_dimensionless_diameter`.
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated double value
 */
fun dimensionlessDiameter(diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double): Double =
    FluidParticles.dimensionlessDiameter(diameter, rhoParticle, rhoFluid, mu, g)

/**
 * Compute dimensionless diameter in single precision.
 * C function: `rm_fluidparticles_dimensionless_diameter_f32`.
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated float value
 */
fun dimensionlessDiameter(diameter: Float, rhoParticle: Float, rhoFluid: Float, mu: Float, g: Float): Float =
    FluidParticles.dimensionlessDiameter(diameter, rhoParticle, rhoFluid, mu, g)

/**
 * Compute dimensionless velocity in double precision.
 * C function: `rm_fluidparticles_dimensionless_velocity`.
 * @param velocity velocity input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated double value
 */
fun dimensionlessVelocity(velocity: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double): Double =
    FluidParticles.dimensionlessVelocity(velocity, rhoParticle, rhoFluid, mu, g)

/**
 * Compute dimensionless velocity in single precision.
 * C function: `rm_fluidparticles_dimensionless_velocity_f32`.
 * @param velocity velocity input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated float value
 */
fun dimensionlessVelocity(velocity: Float, rhoParticle: Float, rhoFluid: Float, mu: Float, g: Float): Float =
    FluidParticles.dimensionlessVelocity(velocity, rhoParticle, rhoFluid, mu, g)

/**
 * Compute stokes number in double precision.
 * C function: `rm_fluidparticles_stokes_number`.
 * @param velocity velocity input; see the user page for units and limits
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param length length input; see the user page for units and limits
 * @return calculated double value
 */
fun stokesNumber(velocity: Double, diameter: Double, rhoParticle: Double, mu: Double, length: Double): Double =
    FluidParticles.stokesNumber(velocity, diameter, rhoParticle, mu, length)

/**
 * Compute stokes number in single precision.
 * C function: `rm_fluidparticles_stokes_number_f32`.
 * @param velocity velocity input; see the user page for units and limits
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param length length input; see the user page for units and limits
 * @return calculated float value
 */
fun stokesNumber(velocity: Float, diameter: Float, rhoParticle: Float, mu: Float, length: Float): Float =
    FluidParticles.stokesNumber(velocity, diameter, rhoParticle, mu, length)

/**
 * Compute ferguson church dimensionless velocity in double precision.
 * C function: `rm_fluidparticles_ferguson_church_dimensionless_velocity`.
 * @param dStar dStar input; see the user page for units and limits
 * @param c1 c1 input; see the user page for units and limits
 * @param c2 c2 input; see the user page for units and limits
 * @return calculated double value
 */
fun fergusonChurchDimensionlessVelocity(dStar: Double, c1: Double, c2: Double): Double =
    FluidParticles.fergusonChurchDimensionlessVelocity(dStar, c1, c2)

/**
 * Compute ferguson church dimensionless velocity in single precision.
 * C function: `rm_fluidparticles_ferguson_church_dimensionless_velocity_f32`.
 * @param dStar dStar input; see the user page for units and limits
 * @param c1 c1 input; see the user page for units and limits
 * @param c2 c2 input; see the user page for units and limits
 * @return calculated float value
 */
fun fergusonChurchDimensionlessVelocity(dStar: Float, c1: Float, c2: Float): Float =
    FluidParticles.fergusonChurchDimensionlessVelocity(dStar, c1, c2)

/**
 * Compute hadamard rybczynski factor in double precision.
 * C function: `rm_fluidparticles_hadamard_rybczynski_factor`.
 * @param viscosityRatio viscosityRatio input; see the user page for units and limits
 * @return calculated double value
 */
fun hadamardRybczynskiFactor(viscosityRatio: Double): Double =
    FluidParticles.hadamardRybczynskiFactor(viscosityRatio)

/**
 * Compute hadamard rybczynski factor in single precision.
 * C function: `rm_fluidparticles_hadamard_rybczynski_factor_f32`.
 * @param viscosityRatio viscosityRatio input; see the user page for units and limits
 * @return calculated float value
 */
fun hadamardRybczynskiFactor(viscosityRatio: Float): Float =
    FluidParticles.hadamardRybczynskiFactor(viscosityRatio)

/**
 * Compute hadamard rybczynski drag coefficient in double precision.
 * C function: `rm_fluidparticles_hadamard_rybczynski_drag_coefficient`.
 * @param re re input; see the user page for units and limits
 * @param viscosityRatio viscosityRatio input; see the user page for units and limits
 * @return calculated double value
 */
fun hadamardRybczynskiDragCoefficient(re: Double, viscosityRatio: Double): Double =
    FluidParticles.hadamardRybczynskiDragCoefficient(re, viscosityRatio)

/**
 * Compute hadamard rybczynski drag coefficient in single precision.
 * C function: `rm_fluidparticles_hadamard_rybczynski_drag_coefficient_f32`.
 * @param re re input; see the user page for units and limits
 * @param viscosityRatio viscosityRatio input; see the user page for units and limits
 * @return calculated float value
 */
fun hadamardRybczynskiDragCoefficient(re: Float, viscosityRatio: Float): Float =
    FluidParticles.hadamardRybczynskiDragCoefficient(re, viscosityRatio)

/**
 * Compute hadamard rybczynski terminal velocity in double precision.
 * C function: `rm_fluidparticles_hadamard_rybczynski_terminal_velocity`.
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param muParticle muParticle input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated double value
 */
fun hadamardRybczynskiTerminalVelocity(diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, muParticle: Double, g: Double): Double =
    FluidParticles.hadamardRybczynskiTerminalVelocity(diameter, rhoParticle, rhoFluid, mu, muParticle, g)

/**
 * Compute hadamard rybczynski terminal velocity in single precision.
 * C function: `rm_fluidparticles_hadamard_rybczynski_terminal_velocity_f32`.
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param muParticle muParticle input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated float value
 */
fun hadamardRybczynskiTerminalVelocity(diameter: Float, rhoParticle: Float, rhoFluid: Float, mu: Float, muParticle: Float, g: Float): Float =
    FluidParticles.hadamardRybczynskiTerminalVelocity(diameter, rhoParticle, rhoFluid, mu, muParticle, g)

/**
 * Compute holzer sommerfeld drag coefficient in double precision.
 * C function: `rm_fluidparticles_holzer_sommerfeld_drag_coefficient`.
 * @param re re input; see the user page for units and limits
 * @param sphericity sphericity input; see the user page for units and limits
 * @param crosswiseSphericity crosswiseSphericity input; see the user page for units and limits
 * @return calculated double value
 */
fun holzerSommerfeldDragCoefficient(re: Double, sphericity: Double, crosswiseSphericity: Double): Double =
    FluidParticles.holzerSommerfeldDragCoefficient(re, sphericity, crosswiseSphericity)

/**
 * Compute holzer sommerfeld drag coefficient in single precision.
 * C function: `rm_fluidparticles_holzer_sommerfeld_drag_coefficient_f32`.
 * @param re re input; see the user page for units and limits
 * @param sphericity sphericity input; see the user page for units and limits
 * @param crosswiseSphericity crosswiseSphericity input; see the user page for units and limits
 * @return calculated float value
 */
fun holzerSommerfeldDragCoefficient(re: Float, sphericity: Float, crosswiseSphericity: Float): Float =
    FluidParticles.holzerSommerfeldDragCoefficient(re, sphericity, crosswiseSphericity)

/**
 * Compute tran cong drag coefficient in double precision.
 * C function: `rm_fluidparticles_tran_cong_drag_coefficient`.
 * @param re re input; see the user page for units and limits
 * @param diameterRatio diameterRatio input; see the user page for units and limits
 * @param circularity circularity input; see the user page for units and limits
 * @return calculated double value
 */
fun tranCongDragCoefficient(re: Double, diameterRatio: Double, circularity: Double): Double =
    FluidParticles.tranCongDragCoefficient(re, diameterRatio, circularity)

/**
 * Compute tran cong drag coefficient in single precision.
 * C function: `rm_fluidparticles_tran_cong_drag_coefficient_f32`.
 * @param re re input; see the user page for units and limits
 * @param diameterRatio diameterRatio input; see the user page for units and limits
 * @param circularity circularity input; see the user page for units and limits
 * @return calculated float value
 */
fun tranCongDragCoefficient(re: Float, diameterRatio: Float, circularity: Float): Float =
    FluidParticles.tranCongDragCoefficient(re, diameterRatio, circularity)

/**
 * Compute power law particle reynolds number in double precision.
 * C function: `rm_fluidparticles_power_law_particle_reynolds_number`.
 * @param velocity velocity input; see the user page for units and limits
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param consistency consistency input; see the user page for units and limits
 * @param flowIndex flowIndex input; see the user page for units and limits
 * @return calculated double value
 */
fun powerLawParticleReynoldsNumber(velocity: Double, diameter: Double, rhoFluid: Double, consistency: Double, flowIndex: Double): Double =
    FluidParticles.powerLawParticleReynoldsNumber(velocity, diameter, rhoFluid, consistency, flowIndex)

/**
 * Compute power law particle reynolds number in single precision.
 * C function: `rm_fluidparticles_power_law_particle_reynolds_number_f32`.
 * @param velocity velocity input; see the user page for units and limits
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param consistency consistency input; see the user page for units and limits
 * @param flowIndex flowIndex input; see the user page for units and limits
 * @return calculated float value
 */
fun powerLawParticleReynoldsNumber(velocity: Float, diameter: Float, rhoFluid: Float, consistency: Float, flowIndex: Float): Float =
    FluidParticles.powerLawParticleReynoldsNumber(velocity, diameter, rhoFluid, consistency, flowIndex)

/**
 * Compute power law drag coefficient amu in double precision.
 * C function: `rm_fluidparticles_power_law_drag_coefficient_amu`.
 * @param re re input; see the user page for units and limits
 * @param flowIndex flowIndex input; see the user page for units and limits
 * @return calculated double value
 */
fun powerLawDragCoefficientAmu(re: Double, flowIndex: Double): Double =
    FluidParticles.powerLawDragCoefficientAmu(re, flowIndex)

/**
 * Compute power law drag coefficient amu in single precision.
 * C function: `rm_fluidparticles_power_law_drag_coefficient_amu_f32`.
 * @param re re input; see the user page for units and limits
 * @param flowIndex flowIndex input; see the user page for units and limits
 * @return calculated float value
 */
fun powerLawDragCoefficientAmu(re: Float, flowIndex: Float): Float =
    FluidParticles.powerLawDragCoefficientAmu(re, flowIndex)

/**
 * Compute power law drag coefficient kmy in double precision.
 * C function: `rm_fluidparticles_power_law_drag_coefficient_kmy`.
 * @param re re input; see the user page for units and limits
 * @param flowIndex flowIndex input; see the user page for units and limits
 * @return calculated double value
 */
fun powerLawDragCoefficientKmy(re: Double, flowIndex: Double): Double =
    FluidParticles.powerLawDragCoefficientKmy(re, flowIndex)

/**
 * Compute power law drag coefficient kmy in single precision.
 * C function: `rm_fluidparticles_power_law_drag_coefficient_kmy_f32`.
 * @param re re input; see the user page for units and limits
 * @param flowIndex flowIndex input; see the user page for units and limits
 * @return calculated float value
 */
fun powerLawDragCoefficientKmy(re: Float, flowIndex: Float): Float =
    FluidParticles.powerLawDragCoefficientKmy(re, flowIndex)

/**
 * Compute power law terminal velocity amu in double precision.
 * C function: `rm_fluidparticles_power_law_terminal_velocity_amu`.
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param consistency consistency input; see the user page for units and limits
 * @param flowIndex flowIndex input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated double value
 */
fun powerLawTerminalVelocityAmu(diameter: Double, rhoParticle: Double, rhoFluid: Double, consistency: Double, flowIndex: Double, g: Double): Double =
    FluidParticles.powerLawTerminalVelocityAmu(diameter, rhoParticle, rhoFluid, consistency, flowIndex, g)

/**
 * Compute power law terminal velocity amu in single precision.
 * C function: `rm_fluidparticles_power_law_terminal_velocity_amu_f32`.
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param consistency consistency input; see the user page for units and limits
 * @param flowIndex flowIndex input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated float value
 */
fun powerLawTerminalVelocityAmu(diameter: Float, rhoParticle: Float, rhoFluid: Float, consistency: Float, flowIndex: Float, g: Float): Float =
    FluidParticles.powerLawTerminalVelocityAmu(diameter, rhoParticle, rhoFluid, consistency, flowIndex, g)

/**
 * Compute power law terminal velocity kmy in double precision.
 * C function: `rm_fluidparticles_power_law_terminal_velocity_kmy`.
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param consistency consistency input; see the user page for units and limits
 * @param flowIndex flowIndex input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated double value
 */
fun powerLawTerminalVelocityKmy(diameter: Double, rhoParticle: Double, rhoFluid: Double, consistency: Double, flowIndex: Double, g: Double): Double =
    FluidParticles.powerLawTerminalVelocityKmy(diameter, rhoParticle, rhoFluid, consistency, flowIndex, g)

/**
 * Compute power law terminal velocity kmy in single precision.
 * C function: `rm_fluidparticles_power_law_terminal_velocity_kmy_f32`.
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param consistency consistency input; see the user page for units and limits
 * @param flowIndex flowIndex input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated float value
 */
fun powerLawTerminalVelocityKmy(diameter: Float, rhoParticle: Float, rhoFluid: Float, consistency: Float, flowIndex: Float, g: Float): Float =
    FluidParticles.powerLawTerminalVelocityKmy(diameter, rhoParticle, rhoFluid, consistency, flowIndex, g)

/**
 * Compute gravity yield number in double precision.
 * C function: `rm_fluidparticles_gravity_yield_number`.
 * @param yieldStress yieldStress input; see the user page for units and limits
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated double value
 */
fun gravityYieldNumber(yieldStress: Double, diameter: Double, rhoParticle: Double, rhoFluid: Double, g: Double): Double =
    FluidParticles.gravityYieldNumber(yieldStress, diameter, rhoParticle, rhoFluid, g)

/**
 * Compute gravity yield number in single precision.
 * C function: `rm_fluidparticles_gravity_yield_number_f32`.
 * @param yieldStress yieldStress input; see the user page for units and limits
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated float value
 */
fun gravityYieldNumber(yieldStress: Float, diameter: Float, rhoParticle: Float, rhoFluid: Float, g: Float): Float =
    FluidParticles.gravityYieldNumber(yieldStress, diameter, rhoParticle, rhoFluid, g)

/**
 * Compute eotvos number in double precision.
 * C function: `rm_fluidparticles_eotvos_number`.
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param surfaceTension surfaceTension input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated double value
 */
fun eotvosNumber(diameter: Double, rhoParticle: Double, rhoFluid: Double, surfaceTension: Double, g: Double): Double =
    FluidParticles.eotvosNumber(diameter, rhoParticle, rhoFluid, surfaceTension, g)

/**
 * Compute eotvos number in single precision.
 * C function: `rm_fluidparticles_eotvos_number_f32`.
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param surfaceTension surfaceTension input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated float value
 */
fun eotvosNumber(diameter: Float, rhoParticle: Float, rhoFluid: Float, surfaceTension: Float, g: Float): Float =
    FluidParticles.eotvosNumber(diameter, rhoParticle, rhoFluid, surfaceTension, g)

/**
 * Compute morton number in double precision.
 * C function: `rm_fluidparticles_morton_number`.
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param surfaceTension surfaceTension input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated double value
 */
fun mortonNumber(rhoParticle: Double, rhoFluid: Double, mu: Double, surfaceTension: Double, g: Double): Double =
    FluidParticles.mortonNumber(rhoParticle, rhoFluid, mu, surfaceTension, g)

/**
 * Compute morton number in single precision.
 * C function: `rm_fluidparticles_morton_number_f32`.
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param surfaceTension surfaceTension input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated float value
 */
fun mortonNumber(rhoParticle: Float, rhoFluid: Float, mu: Float, surfaceTension: Float, g: Float): Float =
    FluidParticles.mortonNumber(rhoParticle, rhoFluid, mu, surfaceTension, g)

/**
 * Compute mendelson bubble velocity in double precision.
 * C function: `rm_fluidparticles_mendelson_bubble_velocity`.
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param surfaceTension surfaceTension input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated double value
 */
fun mendelsonBubbleVelocity(diameter: Double, rhoFluid: Double, surfaceTension: Double, g: Double): Double =
    FluidParticles.mendelsonBubbleVelocity(diameter, rhoFluid, surfaceTension, g)

/**
 * Compute mendelson bubble velocity in single precision.
 * C function: `rm_fluidparticles_mendelson_bubble_velocity_f32`.
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param surfaceTension surfaceTension input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated float value
 */
fun mendelsonBubbleVelocity(diameter: Float, rhoFluid: Float, surfaceTension: Float, g: Float): Float =
    FluidParticles.mendelsonBubbleVelocity(diameter, rhoFluid, surfaceTension, g)

/**
 * Compute davies taylor bubble velocity in double precision.
 * C function: `rm_fluidparticles_davies_taylor_bubble_velocity`.
 * @param curvatureRadius curvatureRadius input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated double value
 */
fun daviesTaylorBubbleVelocity(curvatureRadius: Double, g: Double): Double =
    FluidParticles.daviesTaylorBubbleVelocity(curvatureRadius, g)

/**
 * Compute davies taylor bubble velocity in single precision.
 * C function: `rm_fluidparticles_davies_taylor_bubble_velocity_f32`.
 * @param curvatureRadius curvatureRadius input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated float value
 */
fun daviesTaylorBubbleVelocity(curvatureRadius: Float, g: Float): Float =
    FluidParticles.daviesTaylorBubbleVelocity(curvatureRadius, g)

/**
 * Compute bubble drag coefficient tomiyama clean in double precision.
 * C function: `rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean`.
 * @param re re input; see the user page for units and limits
 * @param eotvos eotvos input; see the user page for units and limits
 * @return calculated double value
 */
fun bubbleDragCoefficientTomiyamaClean(re: Double, eotvos: Double): Double =
    FluidParticles.bubbleDragCoefficientTomiyamaClean(re, eotvos)

/**
 * Compute bubble drag coefficient tomiyama clean in single precision.
 * C function: `rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_f32`.
 * @param re re input; see the user page for units and limits
 * @param eotvos eotvos input; see the user page for units and limits
 * @return calculated float value
 */
fun bubbleDragCoefficientTomiyamaClean(re: Float, eotvos: Float): Float =
    FluidParticles.bubbleDragCoefficientTomiyamaClean(re, eotvos)

/**
 * Compute bubble drag coefficient tomiyama contaminated in double precision.
 * C function: `rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated`.
 * @param re re input; see the user page for units and limits
 * @param eotvos eotvos input; see the user page for units and limits
 * @return calculated double value
 */
fun bubbleDragCoefficientTomiyamaContaminated(re: Double, eotvos: Double): Double =
    FluidParticles.bubbleDragCoefficientTomiyamaContaminated(re, eotvos)

/**
 * Compute bubble drag coefficient tomiyama contaminated in single precision.
 * C function: `rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_f32`.
 * @param re re input; see the user page for units and limits
 * @param eotvos eotvos input; see the user page for units and limits
 * @return calculated float value
 */
fun bubbleDragCoefficientTomiyamaContaminated(re: Float, eotvos: Float): Float =
    FluidParticles.bubbleDragCoefficientTomiyamaContaminated(re, eotvos)

/**
 * Compute distorted drag coefficient ishii zuber in double precision.
 * C function: `rm_fluidparticles_distorted_drag_coefficient_ishii_zuber`.
 * @param eotvos eotvos input; see the user page for units and limits
 * @return calculated double value
 */
fun distortedDragCoefficientIshiiZuber(eotvos: Double): Double =
    FluidParticles.distortedDragCoefficientIshiiZuber(eotvos)

/**
 * Compute distorted drag coefficient ishii zuber in single precision.
 * C function: `rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_f32`.
 * @param eotvos eotvos input; see the user page for units and limits
 * @return calculated float value
 */
fun distortedDragCoefficientIshiiZuber(eotvos: Float): Float =
    FluidParticles.distortedDragCoefficientIshiiZuber(eotvos)

/**
 * Compute grace terminal velocity in double precision.
 * C function: `rm_fluidparticles_grace_terminal_velocity`.
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param surfaceTension surfaceTension input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated double value
 */
fun graceTerminalVelocity(diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, surfaceTension: Double, g: Double): Double =
    FluidParticles.graceTerminalVelocity(diameter, rhoParticle, rhoFluid, mu, surfaceTension, g)

/**
 * Compute grace terminal velocity in single precision.
 * C function: `rm_fluidparticles_grace_terminal_velocity_f32`.
 * @param diameter diameter input; see the user page for units and limits
 * @param rhoParticle rhoParticle input; see the user page for units and limits
 * @param rhoFluid rhoFluid input; see the user page for units and limits
 * @param mu mu input; see the user page for units and limits
 * @param surfaceTension surfaceTension input; see the user page for units and limits
 * @param g g input; see the user page for units and limits
 * @return calculated float value
 */
fun graceTerminalVelocity(diameter: Float, rhoParticle: Float, rhoFluid: Float, mu: Float, surfaceTension: Float, g: Float): Float =
    FluidParticles.graceTerminalVelocity(diameter, rhoParticle, rhoFluid, mu, surfaceTension, g)

/**
 * Compute random bed voidage jeschar in double precision.
 * C function: `rm_fluidparticles_random_bed_voidage_jeschar`.
 * @param diameterRatio diameterRatio input; see the user page for units and limits
 * @return calculated double value
 */
fun randomBedVoidageJeschar(diameterRatio: Double): Double =
    FluidParticles.randomBedVoidageJeschar(diameterRatio)

/**
 * Compute random bed voidage jeschar in single precision.
 * C function: `rm_fluidparticles_random_bed_voidage_jeschar_f32`.
 * @param diameterRatio diameterRatio input; see the user page for units and limits
 * @return calculated float value
 */
fun randomBedVoidageJeschar(diameterRatio: Float): Float =
    FluidParticles.randomBedVoidageJeschar(diameterRatio)

/**
 * Compute random bed voidage dixon in double precision.
 * C function: `rm_fluidparticles_random_bed_voidage_dixon`.
 * @param diameterRatio diameterRatio input; see the user page for units and limits
 * @return calculated double value
 */
fun randomBedVoidageDixon(diameterRatio: Double): Double =
    FluidParticles.randomBedVoidageDixon(diameterRatio)

/**
 * Compute random bed voidage dixon in single precision.
 * C function: `rm_fluidparticles_random_bed_voidage_dixon_f32`.
 * @param diameterRatio diameterRatio input; see the user page for units and limits
 * @return calculated float value
 */
fun randomBedVoidageDixon(diameterRatio: Float): Float =
    FluidParticles.randomBedVoidageDixon(diameterRatio)

/**
 * Compute particle reynolds number with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_particle_reynolds_number_propagate`.
 * @param velocity measured input, in plain units
 * @param diameter measured input, in plain units
 * @param rhoFluid measured input, in plain units
 * @param mu measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun particleReynoldsNumber(velocity: Measured, diameter: Measured, rhoFluid: Measured, mu: Measured): UncertainResult =
    FluidParticles.particleReynoldsNumber(velocity, diameter, rhoFluid, mu).toKotlin()

/**
 * Compute packed bed reynolds number with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_packed_bed_reynolds_number_propagate`.
 * @param velocity measured input, in plain units
 * @param diameter measured input, in plain units
 * @param rhoFluid measured input, in plain units
 * @param mu measured input, in plain units
 * @param voidage measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun packedBedReynoldsNumber(velocity: Measured, diameter: Measured, rhoFluid: Measured, mu: Measured, voidage: Measured): UncertainResult =
    FluidParticles.packedBedReynoldsNumber(velocity, diameter, rhoFluid, mu, voidage).toKotlin()

/**
 * Compute archimedes number with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_archimedes_number_propagate`.
 * @param diameter measured input, in plain units
 * @param rhoParticle measured input, in plain units
 * @param rhoFluid measured input, in plain units
 * @param mu measured input, in plain units
 * @param g measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun archimedesNumber(diameter: Measured, rhoParticle: Measured, rhoFluid: Measured, mu: Measured, g: Measured): UncertainResult =
    FluidParticles.archimedesNumber(diameter, rhoParticle, rhoFluid, mu, g).toKotlin()

/**
 * Compute stokes drag coefficient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_stokes_drag_coefficient_propagate`.
 * @param re measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun stokesDragCoefficient(re: Measured): UncertainResult =
    FluidParticles.stokesDragCoefficient(re).toKotlin()

/**
 * Compute oseen drag coefficient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_oseen_drag_coefficient_propagate`.
 * @param re measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun oseenDragCoefficient(re: Measured): UncertainResult =
    FluidParticles.oseenDragCoefficient(re).toKotlin()

/**
 * Compute schiller naumann drag coefficient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_schiller_naumann_drag_coefficient_propagate`.
 * @param re measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun schillerNaumannDragCoefficient(re: Measured): UncertainResult =
    FluidParticles.schillerNaumannDragCoefficient(re).toKotlin()

/**
 * Compute clift gauvin drag coefficient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_clift_gauvin_drag_coefficient_propagate`.
 * @param re measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun cliftGauvinDragCoefficient(re: Measured): UncertainResult =
    FluidParticles.cliftGauvinDragCoefficient(re).toKotlin()

/**
 * Compute haider levenspiel drag coefficient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_haider_levenspiel_drag_coefficient_propagate`.
 * @param re measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun haiderLevenspielDragCoefficient(re: Measured): UncertainResult =
    FluidParticles.haiderLevenspielDragCoefficient(re).toKotlin()

/**
 * Compute morrison drag coefficient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_morrison_drag_coefficient_propagate`.
 * @param re measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun morrisonDragCoefficient(re: Measured): UncertainResult =
    FluidParticles.morrisonDragCoefficient(re).toKotlin()

/**
 * Compute almedeij drag coefficient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_almedeij_drag_coefficient_propagate`.
 * @param re measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun almedeijDragCoefficient(re: Measured): UncertainResult =
    FluidParticles.almedeijDragCoefficient(re).toKotlin()

/**
 * Compute ceylan drag coefficient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_ceylan_drag_coefficient_propagate`.
 * @param re measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun ceylanDragCoefficient(re: Measured): UncertainResult =
    FluidParticles.ceylanDragCoefficient(re).toKotlin()

/**
 * Compute cheng drag coefficient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_cheng_drag_coefficient_propagate`.
 * @param re measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun chengDragCoefficient(re: Measured): UncertainResult =
    FluidParticles.chengDragCoefficient(re).toKotlin()

/**
 * Compute khan richardson drag coefficient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_khan_richardson_drag_coefficient_propagate`.
 * @param re measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun khanRichardsonDragCoefficient(re: Measured): UncertainResult =
    FluidParticles.khanRichardsonDragCoefficient(re).toKotlin()

/**
 * Compute swamee ojha drag coefficient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_swamee_ojha_drag_coefficient_propagate`.
 * @param re measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun swameeOjhaDragCoefficient(re: Measured): UncertainResult =
    FluidParticles.swameeOjhaDragCoefficient(re).toKotlin()

/**
 * Compute rouse drag coefficient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_rouse_drag_coefficient_propagate`.
 * @param re measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun rouseDragCoefficient(re: Measured): UncertainResult =
    FluidParticles.rouseDragCoefficient(re).toKotlin()

/**
 * Compute engelund hansen drag coefficient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_engelund_hansen_drag_coefficient_propagate`.
 * @param re measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun engelundHansenDragCoefficient(re: Measured): UncertainResult =
    FluidParticles.engelundHansenDragCoefficient(re).toKotlin()

/**
 * Compute graf drag coefficient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_graf_drag_coefficient_propagate`.
 * @param re measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun grafDragCoefficient(re: Measured): UncertainResult =
    FluidParticles.grafDragCoefficient(re).toKotlin()

/**
 * Compute mikhailov freire drag coefficient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_mikhailov_freire_drag_coefficient_propagate`.
 * @param re measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun mikhailovFreireDragCoefficient(re: Measured): UncertainResult =
    FluidParticles.mikhailovFreireDragCoefficient(re).toKotlin()

/**
 * Compute haider levenspiel shape drag coefficient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_propagate`.
 * @param re measured input, in plain units
 * @param sphericity measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun haiderLevenspielShapeDragCoefficient(re: Measured, sphericity: Measured): UncertainResult =
    FluidParticles.haiderLevenspielShapeDragCoefficient(re, sphericity).toKotlin()

/**
 * Compute ganser drag coefficient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_ganser_drag_coefficient_propagate`.
 * @param re measured input, in plain units
 * @param sphericity measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun ganserDragCoefficient(re: Measured, sphericity: Measured): UncertainResult =
    FluidParticles.ganserDragCoefficient(re, sphericity).toKotlin()

/**
 * Compute ergun minimum fluidization reynolds with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_ergun_minimum_fluidization_reynolds_propagate`.
 * @param ar measured input, in plain units
 * @param voidage measured input, in plain units
 * @param sphericity measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun ergunMinimumFluidizationReynolds(ar: Measured, voidage: Measured, sphericity: Measured): UncertainResult =
    FluidParticles.ergunMinimumFluidizationReynolds(ar, voidage, sphericity).toKotlin()

/**
 * Compute wen yu minimum fluidization reynolds with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_propagate`.
 * @param ar measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun wenYuMinimumFluidizationReynolds(ar: Measured): UncertainResult =
    FluidParticles.wenYuMinimumFluidizationReynolds(ar).toKotlin()

/**
 * Compute chitester minimum fluidization reynolds with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_chitester_minimum_fluidization_reynolds_propagate`.
 * @param ar measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun chitesterMinimumFluidizationReynolds(ar: Measured): UncertainResult =
    FluidParticles.chitesterMinimumFluidizationReynolds(ar).toKotlin()

/**
 * Compute grace minimum fluidization reynolds with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_grace_minimum_fluidization_reynolds_propagate`.
 * @param ar measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun graceMinimumFluidizationReynolds(ar: Measured): UncertainResult =
    FluidParticles.graceMinimumFluidizationReynolds(ar).toKotlin()

/**
 * Compute wen yu voidage inertial with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_wen_yu_voidage_inertial_propagate`.
 * @param sphericity measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun wenYuVoidageInertial(sphericity: Measured): UncertainResult =
    FluidParticles.wenYuVoidageInertial(sphericity).toKotlin()

/**
 * Compute wen yu voidage viscous with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_wen_yu_voidage_viscous_propagate`.
 * @param sphericity measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun wenYuVoidageViscous(sphericity: Measured): UncertainResult =
    FluidParticles.wenYuVoidageViscous(sphericity).toKotlin()

/**
 * Compute richardson zaki exponent with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_richardson_zaki_exponent_propagate`.
 * @param re measured input, in plain units
 * @param wallRatio measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun richardsonZakiExponent(re: Measured, wallRatio: Measured): UncertainResult =
    FluidParticles.richardsonZakiExponent(re, wallRatio).toKotlin()

/**
 * Compute garside al dibouni exponent with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_garside_al_dibouni_exponent_propagate`.
 * @param re measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun garsideAlDibouniExponent(re: Measured): UncertainResult =
    FluidParticles.garsideAlDibouniExponent(re).toKotlin()

/**
 * Compute rowe exponent with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_rowe_exponent_propagate`.
 * @param re measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun roweExponent(re: Measured): UncertainResult =
    FluidParticles.roweExponent(re).toKotlin()

/**
 * Compute hindered settling velocity with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_hindered_settling_velocity_propagate`.
 * @param vTerminal measured input, in plain units
 * @param voidage measured input, in plain units
 * @param n measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun hinderedSettlingVelocity(vTerminal: Measured, voidage: Measured, n: Measured): UncertainResult =
    FluidParticles.hinderedSettlingVelocity(vTerminal, voidage, n).toKotlin()

/**
 * Compute expanded bed voidage with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_expanded_bed_voidage_propagate`.
 * @param velocity measured input, in plain units
 * @param vTerminal measured input, in plain units
 * @param n measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun expandedBedVoidage(velocity: Measured, vTerminal: Measured, n: Measured): UncertainResult =
    FluidParticles.expandedBedVoidage(velocity, vTerminal, n).toKotlin()

/**
 * Compute ergun pressure gradient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_ergun_pressure_gradient_propagate`.
 * @param diameter measured input, in plain units
 * @param voidage measured input, in plain units
 * @param velocity measured input, in plain units
 * @param rhoFluid measured input, in plain units
 * @param mu measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun ergunPressureGradient(diameter: Measured, voidage: Measured, velocity: Measured, rhoFluid: Measured, mu: Measured): UncertainResult =
    FluidParticles.ergunPressureGradient(diameter, voidage, velocity, rhoFluid, mu).toKotlin()

/**
 * Compute kta pressure gradient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_kta_pressure_gradient_propagate`.
 * @param diameter measured input, in plain units
 * @param voidage measured input, in plain units
 * @param velocity measured input, in plain units
 * @param rhoFluid measured input, in plain units
 * @param mu measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun ktaPressureGradient(diameter: Measured, voidage: Measured, velocity: Measured, rhoFluid: Measured, mu: Measured): UncertainResult =
    FluidParticles.ktaPressureGradient(diameter, voidage, velocity, rhoFluid, mu).toKotlin()

/**
 * Compute kozeny carman pressure gradient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_kozeny_carman_pressure_gradient_propagate`.
 * @param diameter measured input, in plain units
 * @param voidage measured input, in plain units
 * @param velocity measured input, in plain units
 * @param rhoFluid measured input, in plain units
 * @param mu measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun kozenyCarmanPressureGradient(diameter: Measured, voidage: Measured, velocity: Measured, rhoFluid: Measured, mu: Measured): UncertainResult =
    FluidParticles.kozenyCarmanPressureGradient(diameter, voidage, velocity, rhoFluid, mu).toKotlin()

/**
 * Compute ergun superficial velocity with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_ergun_superficial_velocity_propagate`.
 * @param diameter measured input, in plain units
 * @param voidage measured input, in plain units
 * @param gradient measured input, in plain units
 * @param rhoFluid measured input, in plain units
 * @param mu measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun ergunSuperficialVelocity(diameter: Measured, voidage: Measured, gradient: Measured, rhoFluid: Measured, mu: Measured): UncertainResult =
    FluidParticles.ergunSuperficialVelocity(diameter, voidage, gradient, rhoFluid, mu).toKotlin()

/**
 * Compute stokes relaxation time with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_stokes_relaxation_time_propagate`.
 * @param diameter measured input, in plain units
 * @param rhoParticle measured input, in plain units
 * @param mu measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun stokesRelaxationTime(diameter: Measured, rhoParticle: Measured, mu: Measured): UncertainResult =
    FluidParticles.stokesRelaxationTime(diameter, rhoParticle, mu).toKotlin()

/**
 * Compute stokes transient velocity with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_stokes_transient_velocity_propagate`.
 * @param time measured input, in plain units
 * @param tau measured input, in plain units
 * @param v0 measured input, in plain units
 * @param vTerminal measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun stokesTransientVelocity(time: Measured, tau: Measured, v0: Measured, vTerminal: Measured): UncertainResult =
    FluidParticles.stokesTransientVelocity(time, tau, v0, vTerminal).toKotlin()

/**
 * Compute stokes transient distance with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_stokes_transient_distance_propagate`.
 * @param time measured input, in plain units
 * @param tau measured input, in plain units
 * @param v0 measured input, in plain units
 * @param vTerminal measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun stokesTransientDistance(time: Measured, tau: Measured, v0: Measured, vTerminal: Measured): UncertainResult =
    FluidParticles.stokesTransientDistance(time, tau, v0, vTerminal).toKotlin()

/**
 * Compute stokes terminal velocity with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_stokes_terminal_velocity_propagate`.
 * @param diameter measured input, in plain units
 * @param rhoParticle measured input, in plain units
 * @param rhoFluid measured input, in plain units
 * @param mu measured input, in plain units
 * @param g measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun stokesTerminalVelocity(diameter: Measured, rhoParticle: Measured, rhoFluid: Measured, mu: Measured, g: Measured): UncertainResult =
    FluidParticles.stokesTerminalVelocity(diameter, rhoParticle, rhoFluid, mu, g).toKotlin()

/**
 * Compute fluidized bed pressure drop with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_fluidized_bed_pressure_drop_propagate`.
 * @param height measured input, in plain units
 * @param voidage measured input, in plain units
 * @param rhoParticle measured input, in plain units
 * @param rhoFluid measured input, in plain units
 * @param g measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun fluidizedBedPressureDrop(height: Measured, voidage: Measured, rhoParticle: Measured, rhoFluid: Measured, g: Measured): UncertainResult =
    FluidParticles.fluidizedBedPressureDrop(height, voidage, rhoParticle, rhoFluid, g).toKotlin()

/**
 * Compute bed height at voidage with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_bed_height_at_voidage_propagate`.
 * @param height0 measured input, in plain units
 * @param voidage0 measured input, in plain units
 * @param voidage measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun bedHeightAtVoidage(height0: Measured, voidage0: Measured, voidage: Measured): UncertainResult =
    FluidParticles.bedHeightAtVoidage(height0, voidage0, voidage).toKotlin()

/**
 * Compute richardson minimum fluidization reynolds with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_richardson_minimum_fluidization_reynolds_propagate`.
 * @param ar measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun richardsonMinimumFluidizationReynolds(ar: Measured): UncertainResult =
    FluidParticles.richardsonMinimumFluidizationReynolds(ar).toKotlin()

/**
 * Compute saxena vogel minimum fluidization reynolds with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_propagate`.
 * @param ar measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun saxenaVogelMinimumFluidizationReynolds(ar: Measured): UncertainResult =
    FluidParticles.saxenaVogelMinimumFluidizationReynolds(ar).toKotlin()

/**
 * Compute babu minimum fluidization reynolds with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_babu_minimum_fluidization_reynolds_propagate`.
 * @param ar measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun babuMinimumFluidizationReynolds(ar: Measured): UncertainResult =
    FluidParticles.babuMinimumFluidizationReynolds(ar).toKotlin()

/**
 * Compute thonglimp minimum fluidization reynolds with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_propagate`.
 * @param ar measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun thonglimpMinimumFluidizationReynolds(ar: Measured): UncertainResult =
    FluidParticles.thonglimpMinimumFluidizationReynolds(ar).toKotlin()

/**
 * Compute francis wall factor with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_francis_wall_factor_propagate`.
 * @param wallRatio measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun francisWallFactor(wallRatio: Measured): UncertainResult =
    FluidParticles.francisWallFactor(wallRatio).toKotlin()

/**
 * Compute haberman sayre wall factor with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_haberman_sayre_wall_factor_propagate`.
 * @param wallRatio measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun habermanSayreWallFactor(wallRatio: Measured): UncertainResult =
    FluidParticles.habermanSayreWallFactor(wallRatio).toKotlin()

/**
 * Compute munroe wall factor with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_munroe_wall_factor_propagate`.
 * @param wallRatio measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun munroeWallFactor(wallRatio: Measured): UncertainResult =
    FluidParticles.munroeWallFactor(wallRatio).toKotlin()

/**
 * Compute di felice wall factor with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_di_felice_wall_factor_propagate`.
 * @param re measured input, in plain units
 * @param wallRatio measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun diFeliceWallFactor(re: Measured, wallRatio: Measured): UncertainResult =
    FluidParticles.diFeliceWallFactor(re, wallRatio).toKotlin()

/**
 * Compute dimensionless diameter with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_dimensionless_diameter_propagate`.
 * @param diameter measured input, in plain units
 * @param rhoParticle measured input, in plain units
 * @param rhoFluid measured input, in plain units
 * @param mu measured input, in plain units
 * @param g measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun dimensionlessDiameter(diameter: Measured, rhoParticle: Measured, rhoFluid: Measured, mu: Measured, g: Measured): UncertainResult =
    FluidParticles.dimensionlessDiameter(diameter, rhoParticle, rhoFluid, mu, g).toKotlin()

/**
 * Compute dimensionless velocity with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_dimensionless_velocity_propagate`.
 * @param velocity measured input, in plain units
 * @param rhoParticle measured input, in plain units
 * @param rhoFluid measured input, in plain units
 * @param mu measured input, in plain units
 * @param g measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun dimensionlessVelocity(velocity: Measured, rhoParticle: Measured, rhoFluid: Measured, mu: Measured, g: Measured): UncertainResult =
    FluidParticles.dimensionlessVelocity(velocity, rhoParticle, rhoFluid, mu, g).toKotlin()

/**
 * Compute stokes number with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_stokes_number_propagate`.
 * @param velocity measured input, in plain units
 * @param diameter measured input, in plain units
 * @param rhoParticle measured input, in plain units
 * @param mu measured input, in plain units
 * @param length measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun stokesNumber(velocity: Measured, diameter: Measured, rhoParticle: Measured, mu: Measured, length: Measured): UncertainResult =
    FluidParticles.stokesNumber(velocity, diameter, rhoParticle, mu, length).toKotlin()

/**
 * Compute ferguson church dimensionless velocity with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_ferguson_church_dimensionless_velocity_propagate`.
 * @param dStar measured input, in plain units
 * @param c1 measured input, in plain units
 * @param c2 measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun fergusonChurchDimensionlessVelocity(dStar: Measured, c1: Measured, c2: Measured): UncertainResult =
    FluidParticles.fergusonChurchDimensionlessVelocity(dStar, c1, c2).toKotlin()

/**
 * Compute hadamard rybczynski factor with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_hadamard_rybczynski_factor_propagate`.
 * @param viscosityRatio measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun hadamardRybczynskiFactor(viscosityRatio: Measured): UncertainResult =
    FluidParticles.hadamardRybczynskiFactor(viscosityRatio).toKotlin()

/**
 * Compute hadamard rybczynski drag coefficient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_hadamard_rybczynski_drag_coefficient_propagate`.
 * @param re measured input, in plain units
 * @param viscosityRatio measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun hadamardRybczynskiDragCoefficient(re: Measured, viscosityRatio: Measured): UncertainResult =
    FluidParticles.hadamardRybczynskiDragCoefficient(re, viscosityRatio).toKotlin()

/**
 * Compute hadamard rybczynski terminal velocity with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_hadamard_rybczynski_terminal_velocity_propagate`.
 * @param diameter measured input, in plain units
 * @param rhoParticle measured input, in plain units
 * @param rhoFluid measured input, in plain units
 * @param mu measured input, in plain units
 * @param muParticle measured input, in plain units
 * @param g measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun hadamardRybczynskiTerminalVelocity(diameter: Measured, rhoParticle: Measured, rhoFluid: Measured, mu: Measured, muParticle: Measured, g: Measured): UncertainResult =
    FluidParticles.hadamardRybczynskiTerminalVelocity(diameter, rhoParticle, rhoFluid, mu, muParticle, g).toKotlin()

/**
 * Compute holzer sommerfeld drag coefficient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_holzer_sommerfeld_drag_coefficient_propagate`.
 * @param re measured input, in plain units
 * @param sphericity measured input, in plain units
 * @param crosswiseSphericity measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun holzerSommerfeldDragCoefficient(re: Measured, sphericity: Measured, crosswiseSphericity: Measured): UncertainResult =
    FluidParticles.holzerSommerfeldDragCoefficient(re, sphericity, crosswiseSphericity).toKotlin()

/**
 * Compute tran cong drag coefficient with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_tran_cong_drag_coefficient_propagate`.
 * @param re measured input, in plain units
 * @param diameterRatio measured input, in plain units
 * @param circularity measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun tranCongDragCoefficient(re: Measured, diameterRatio: Measured, circularity: Measured): UncertainResult =
    FluidParticles.tranCongDragCoefficient(re, diameterRatio, circularity).toKotlin()

/**
 * Compute power law particle reynolds number with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_power_law_particle_reynolds_number_propagate`.
 * @param velocity measured input, in plain units
 * @param diameter measured input, in plain units
 * @param rhoFluid measured input, in plain units
 * @param consistency measured input, in plain units
 * @param flowIndex measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun powerLawParticleReynoldsNumber(velocity: Measured, diameter: Measured, rhoFluid: Measured, consistency: Measured, flowIndex: Measured): UncertainResult =
    FluidParticles.powerLawParticleReynoldsNumber(velocity, diameter, rhoFluid, consistency, flowIndex).toKotlin()

/**
 * Compute power law drag coefficient amu with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_power_law_drag_coefficient_amu_propagate`.
 * @param re measured input, in plain units
 * @param flowIndex measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun powerLawDragCoefficientAmu(re: Measured, flowIndex: Measured): UncertainResult =
    FluidParticles.powerLawDragCoefficientAmu(re, flowIndex).toKotlin()

/**
 * Compute power law drag coefficient kmy with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_power_law_drag_coefficient_kmy_propagate`.
 * @param re measured input, in plain units
 * @param flowIndex measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun powerLawDragCoefficientKmy(re: Measured, flowIndex: Measured): UncertainResult =
    FluidParticles.powerLawDragCoefficientKmy(re, flowIndex).toKotlin()

/**
 * Compute power law terminal velocity amu with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_power_law_terminal_velocity_amu_propagate`.
 * @param diameter measured input, in plain units
 * @param rhoParticle measured input, in plain units
 * @param rhoFluid measured input, in plain units
 * @param consistency measured input, in plain units
 * @param flowIndex measured input, in plain units
 * @param g measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun powerLawTerminalVelocityAmu(diameter: Measured, rhoParticle: Measured, rhoFluid: Measured, consistency: Measured, flowIndex: Measured, g: Measured): UncertainResult =
    FluidParticles.powerLawTerminalVelocityAmu(diameter, rhoParticle, rhoFluid, consistency, flowIndex, g).toKotlin()

/**
 * Compute power law terminal velocity kmy with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_power_law_terminal_velocity_kmy_propagate`.
 * @param diameter measured input, in plain units
 * @param rhoParticle measured input, in plain units
 * @param rhoFluid measured input, in plain units
 * @param consistency measured input, in plain units
 * @param flowIndex measured input, in plain units
 * @param g measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun powerLawTerminalVelocityKmy(diameter: Measured, rhoParticle: Measured, rhoFluid: Measured, consistency: Measured, flowIndex: Measured, g: Measured): UncertainResult =
    FluidParticles.powerLawTerminalVelocityKmy(diameter, rhoParticle, rhoFluid, consistency, flowIndex, g).toKotlin()

/**
 * Compute gravity yield number with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_gravity_yield_number_propagate`.
 * @param yieldStress measured input, in plain units
 * @param diameter measured input, in plain units
 * @param rhoParticle measured input, in plain units
 * @param rhoFluid measured input, in plain units
 * @param g measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun gravityYieldNumber(yieldStress: Measured, diameter: Measured, rhoParticle: Measured, rhoFluid: Measured, g: Measured): UncertainResult =
    FluidParticles.gravityYieldNumber(yieldStress, diameter, rhoParticle, rhoFluid, g).toKotlin()

/**
 * Compute eotvos number with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_eotvos_number_propagate`.
 * @param diameter measured input, in plain units
 * @param rhoParticle measured input, in plain units
 * @param rhoFluid measured input, in plain units
 * @param surfaceTension measured input, in plain units
 * @param g measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun eotvosNumber(diameter: Measured, rhoParticle: Measured, rhoFluid: Measured, surfaceTension: Measured, g: Measured): UncertainResult =
    FluidParticles.eotvosNumber(diameter, rhoParticle, rhoFluid, surfaceTension, g).toKotlin()

/**
 * Compute morton number with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_morton_number_propagate`.
 * @param rhoParticle measured input, in plain units
 * @param rhoFluid measured input, in plain units
 * @param mu measured input, in plain units
 * @param surfaceTension measured input, in plain units
 * @param g measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun mortonNumber(rhoParticle: Measured, rhoFluid: Measured, mu: Measured, surfaceTension: Measured, g: Measured): UncertainResult =
    FluidParticles.mortonNumber(rhoParticle, rhoFluid, mu, surfaceTension, g).toKotlin()

/**
 * Compute mendelson bubble velocity with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_mendelson_bubble_velocity_propagate`.
 * @param diameter measured input, in plain units
 * @param rhoFluid measured input, in plain units
 * @param surfaceTension measured input, in plain units
 * @param g measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun mendelsonBubbleVelocity(diameter: Measured, rhoFluid: Measured, surfaceTension: Measured, g: Measured): UncertainResult =
    FluidParticles.mendelsonBubbleVelocity(diameter, rhoFluid, surfaceTension, g).toKotlin()

/**
 * Compute davies taylor bubble velocity with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_davies_taylor_bubble_velocity_propagate`.
 * @param curvatureRadius measured input, in plain units
 * @param g measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun daviesTaylorBubbleVelocity(curvatureRadius: Measured, g: Measured): UncertainResult =
    FluidParticles.daviesTaylorBubbleVelocity(curvatureRadius, g).toKotlin()

/**
 * Compute bubble drag coefficient tomiyama clean with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_propagate`.
 * @param re measured input, in plain units
 * @param eotvos measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun bubbleDragCoefficientTomiyamaClean(re: Measured, eotvos: Measured): UncertainResult =
    FluidParticles.bubbleDragCoefficientTomiyamaClean(re, eotvos).toKotlin()

/**
 * Compute bubble drag coefficient tomiyama contaminated with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_propagate`.
 * @param re measured input, in plain units
 * @param eotvos measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun bubbleDragCoefficientTomiyamaContaminated(re: Measured, eotvos: Measured): UncertainResult =
    FluidParticles.bubbleDragCoefficientTomiyamaContaminated(re, eotvos).toKotlin()

/**
 * Compute distorted drag coefficient ishii zuber with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_propagate`.
 * @param eotvos measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun distortedDragCoefficientIshiiZuber(eotvos: Measured): UncertainResult =
    FluidParticles.distortedDragCoefficientIshiiZuber(eotvos).toKotlin()

/**
 * Compute grace terminal velocity with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_grace_terminal_velocity_propagate`.
 * @param diameter measured input, in plain units
 * @param rhoParticle measured input, in plain units
 * @param rhoFluid measured input, in plain units
 * @param mu measured input, in plain units
 * @param surfaceTension measured input, in plain units
 * @param g measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun graceTerminalVelocity(diameter: Measured, rhoParticle: Measured, rhoFluid: Measured, mu: Measured, surfaceTension: Measured, g: Measured): UncertainResult =
    FluidParticles.graceTerminalVelocity(diameter, rhoParticle, rhoFluid, mu, surfaceTension, g).toKotlin()

/**
 * Compute random bed voidage jeschar with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_random_bed_voidage_jeschar_propagate`.
 * @param diameterRatio measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun randomBedVoidageJeschar(diameterRatio: Measured): UncertainResult =
    FluidParticles.randomBedVoidageJeschar(diameterRatio).toKotlin()

/**
 * Compute random bed voidage dixon with measured inputs. For correlated inputs call the Propagate method in Propagation.
 * C function: `rm_fluidparticles_random_bed_voidage_dixon_propagate`.
 * @param diameterRatio measured input, in plain units
 * @return the value, standard deviation and gradient
 */
fun randomBedVoidageDixon(diameterRatio: Measured): UncertainResult =
    FluidParticles.randomBedVoidageDixon(diameterRatio).toKotlin()

/**
 * History force from uniformly spaced relative velocities.
 * C function: `rm_fluidparticles_basset_history_force`.
 * @param relativeVelocity history in m/s
 * @param dt time interval in seconds
 * @param diameter particle diameter
 * @param rhoFluid fluid density
 * @param mu dynamic viscosity
 * @return force in newtons
 */
fun bassetHistoryForce(relativeVelocity: DoubleArray, dt: Double, diameter: Double, rhoFluid: Double, mu: Double): Double =
    FluidParticles.bassetHistoryForce(relativeVelocity, dt, diameter, rhoFluid, mu)

/**
 * Advance a two-dimensional particle state by one RK4 step.
 * C function: `rm_fluidparticles_particle_trajectory_step`.
 * @param drag drag coefficient callback
 * @param state four entries: x, y, vx, vy
 * @param diameter particle diameter
 * @param rhoParticle particle density
 * @param rhoFluid fluid density
 * @param mu dynamic viscosity
 * @param g gravity
 * @param fluidVelocity two velocity components
 * @param dt time step
 * @return new four-entry state; input arrays are unchanged
 */
fun particleTrajectoryStep(drag: (Double) -> Double, state: DoubleArray, diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double, fluidVelocity: DoubleArray, dt: Double): DoubleArray =
    FluidParticles.particleTrajectoryStep(FluidParticles.DragFunction { drag(it) }, state, diameter, rhoParticle, rhoFluid, mu, g, fluidVelocity, dt)

/**
 * History force from uniformly spaced relative velocities.
 * C function: `rm_fluidparticles_basset_history_force_f32`.
 * @param relativeVelocity history in m/s
 * @param dt time interval in seconds
 * @param diameter particle diameter
 * @param rhoFluid fluid density
 * @param mu dynamic viscosity
 * @return force in newtons
 */
fun bassetHistoryForce(relativeVelocity: FloatArray, dt: Float, diameter: Float, rhoFluid: Float, mu: Float): Float =
    FluidParticles.bassetHistoryForce(relativeVelocity, dt, diameter, rhoFluid, mu)

/**
 * Advance a two-dimensional particle state by one RK4 step.
 * C function: `rm_fluidparticles_particle_trajectory_step_f32`.
 * @param drag drag coefficient callback
 * @param state four entries: x, y, vx, vy
 * @param diameter particle diameter
 * @param rhoParticle particle density
 * @param rhoFluid fluid density
 * @param mu dynamic viscosity
 * @param g gravity
 * @param fluidVelocity two velocity components
 * @param dt time step
 * @return new four-entry state; input arrays are unchanged
 */
@JvmName("particleTrajectoryStepF32")
fun particleTrajectoryStep(drag: (Float) -> Float, state: FloatArray, diameter: Float, rhoParticle: Float, rhoFluid: Float, mu: Float, g: Float, fluidVelocity: FloatArray, dt: Float): FloatArray =
    FluidParticles.particleTrajectoryStep(FluidParticles.DragFunctionF32 { drag(it) }, state, diameter, rhoParticle, rhoFluid, mu, g, fluidVelocity, dt)

/**
 * Propagate uncertainty through particle_reynolds_number. Inputs, in order: velocity, diameter, rho_fluid, mu.
 * C function: `rm_fluidparticles_particle_reynolds_number_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun particleReynoldsNumberPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.particleReynoldsNumberPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through packed_bed_reynolds_number. Inputs, in order: velocity, diameter, rho_fluid, mu, voidage.
 * C function: `rm_fluidparticles_packed_bed_reynolds_number_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun packedBedReynoldsNumberPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.packedBedReynoldsNumberPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through archimedes_number. Inputs, in order: diameter, rho_particle, rho_fluid, mu, g.
 * C function: `rm_fluidparticles_archimedes_number_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun archimedesNumberPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.archimedesNumberPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through stokes_drag_coefficient. Inputs, in order: re.
 * C function: `rm_fluidparticles_stokes_drag_coefficient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun stokesDragCoefficientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.stokesDragCoefficientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through oseen_drag_coefficient. Inputs, in order: re.
 * C function: `rm_fluidparticles_oseen_drag_coefficient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun oseenDragCoefficientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.oseenDragCoefficientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through schiller_naumann_drag_coefficient. Inputs, in order: re.
 * C function: `rm_fluidparticles_schiller_naumann_drag_coefficient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun schillerNaumannDragCoefficientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.schillerNaumannDragCoefficientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through clift_gauvin_drag_coefficient. Inputs, in order: re.
 * C function: `rm_fluidparticles_clift_gauvin_drag_coefficient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun cliftGauvinDragCoefficientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.cliftGauvinDragCoefficientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through haider_levenspiel_drag_coefficient. Inputs, in order: re.
 * C function: `rm_fluidparticles_haider_levenspiel_drag_coefficient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun haiderLevenspielDragCoefficientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.haiderLevenspielDragCoefficientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through morrison_drag_coefficient. Inputs, in order: re.
 * C function: `rm_fluidparticles_morrison_drag_coefficient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun morrisonDragCoefficientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.morrisonDragCoefficientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through almedeij_drag_coefficient. Inputs, in order: re.
 * C function: `rm_fluidparticles_almedeij_drag_coefficient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun almedeijDragCoefficientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.almedeijDragCoefficientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through ceylan_drag_coefficient. Inputs, in order: re.
 * C function: `rm_fluidparticles_ceylan_drag_coefficient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun ceylanDragCoefficientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.ceylanDragCoefficientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through cheng_drag_coefficient. Inputs, in order: re.
 * C function: `rm_fluidparticles_cheng_drag_coefficient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun chengDragCoefficientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.chengDragCoefficientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through khan_richardson_drag_coefficient. Inputs, in order: re.
 * C function: `rm_fluidparticles_khan_richardson_drag_coefficient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun khanRichardsonDragCoefficientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.khanRichardsonDragCoefficientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through swamee_ojha_drag_coefficient. Inputs, in order: re.
 * C function: `rm_fluidparticles_swamee_ojha_drag_coefficient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun swameeOjhaDragCoefficientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.swameeOjhaDragCoefficientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through rouse_drag_coefficient. Inputs, in order: re.
 * C function: `rm_fluidparticles_rouse_drag_coefficient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun rouseDragCoefficientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.rouseDragCoefficientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through engelund_hansen_drag_coefficient. Inputs, in order: re.
 * C function: `rm_fluidparticles_engelund_hansen_drag_coefficient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun engelundHansenDragCoefficientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.engelundHansenDragCoefficientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through graf_drag_coefficient. Inputs, in order: re.
 * C function: `rm_fluidparticles_graf_drag_coefficient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun grafDragCoefficientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.grafDragCoefficientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through mikhailov_freire_drag_coefficient. Inputs, in order: re.
 * C function: `rm_fluidparticles_mikhailov_freire_drag_coefficient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun mikhailovFreireDragCoefficientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.mikhailovFreireDragCoefficientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through haider_levenspiel_shape_drag_coefficient. Inputs, in order: re, sphericity.
 * C function: `rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun haiderLevenspielShapeDragCoefficientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.haiderLevenspielShapeDragCoefficientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through ganser_drag_coefficient. Inputs, in order: re, sphericity.
 * C function: `rm_fluidparticles_ganser_drag_coefficient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun ganserDragCoefficientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.ganserDragCoefficientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through ergun_minimum_fluidization_reynolds. Inputs, in order: ar, voidage, sphericity.
 * C function: `rm_fluidparticles_ergun_minimum_fluidization_reynolds_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun ergunMinimumFluidizationReynoldsPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.ergunMinimumFluidizationReynoldsPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through wen_yu_minimum_fluidization_reynolds. Inputs, in order: ar.
 * C function: `rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun wenYuMinimumFluidizationReynoldsPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.wenYuMinimumFluidizationReynoldsPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through chitester_minimum_fluidization_reynolds. Inputs, in order: ar.
 * C function: `rm_fluidparticles_chitester_minimum_fluidization_reynolds_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun chitesterMinimumFluidizationReynoldsPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.chitesterMinimumFluidizationReynoldsPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through grace_minimum_fluidization_reynolds. Inputs, in order: ar.
 * C function: `rm_fluidparticles_grace_minimum_fluidization_reynolds_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun graceMinimumFluidizationReynoldsPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.graceMinimumFluidizationReynoldsPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through wen_yu_voidage_inertial. Inputs, in order: sphericity.
 * C function: `rm_fluidparticles_wen_yu_voidage_inertial_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun wenYuVoidageInertialPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.wenYuVoidageInertialPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through wen_yu_voidage_viscous. Inputs, in order: sphericity.
 * C function: `rm_fluidparticles_wen_yu_voidage_viscous_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun wenYuVoidageViscousPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.wenYuVoidageViscousPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through richardson_zaki_exponent. Inputs, in order: re, wall_ratio.
 * C function: `rm_fluidparticles_richardson_zaki_exponent_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun richardsonZakiExponentPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.richardsonZakiExponentPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through garside_al_dibouni_exponent. Inputs, in order: re.
 * C function: `rm_fluidparticles_garside_al_dibouni_exponent_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun garsideAlDibouniExponentPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.garsideAlDibouniExponentPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through rowe_exponent. Inputs, in order: re.
 * C function: `rm_fluidparticles_rowe_exponent_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun roweExponentPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.roweExponentPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through hindered_settling_velocity. Inputs, in order: v_terminal, voidage, n.
 * C function: `rm_fluidparticles_hindered_settling_velocity_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun hinderedSettlingVelocityPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.hinderedSettlingVelocityPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through expanded_bed_voidage. Inputs, in order: velocity, v_terminal, n.
 * C function: `rm_fluidparticles_expanded_bed_voidage_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun expandedBedVoidagePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.expandedBedVoidagePropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through ergun_pressure_gradient. Inputs, in order: diameter, voidage, velocity, rho_fluid, mu.
 * C function: `rm_fluidparticles_ergun_pressure_gradient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun ergunPressureGradientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.ergunPressureGradientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through kta_pressure_gradient. Inputs, in order: diameter, voidage, velocity, rho_fluid, mu.
 * C function: `rm_fluidparticles_kta_pressure_gradient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun ktaPressureGradientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.ktaPressureGradientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through kozeny_carman_pressure_gradient. Inputs, in order: diameter, voidage, velocity, rho_fluid, mu.
 * C function: `rm_fluidparticles_kozeny_carman_pressure_gradient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun kozenyCarmanPressureGradientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.kozenyCarmanPressureGradientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through ergun_superficial_velocity. Inputs, in order: diameter, voidage, gradient, rho_fluid, mu.
 * C function: `rm_fluidparticles_ergun_superficial_velocity_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun ergunSuperficialVelocityPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.ergunSuperficialVelocityPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through stokes_relaxation_time. Inputs, in order: diameter, rho_particle, mu.
 * C function: `rm_fluidparticles_stokes_relaxation_time_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun stokesRelaxationTimePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.stokesRelaxationTimePropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through stokes_transient_velocity. Inputs, in order: time, tau, v0, v_terminal.
 * C function: `rm_fluidparticles_stokes_transient_velocity_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun stokesTransientVelocityPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.stokesTransientVelocityPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through stokes_transient_distance. Inputs, in order: time, tau, v0, v_terminal.
 * C function: `rm_fluidparticles_stokes_transient_distance_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun stokesTransientDistancePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.stokesTransientDistancePropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through stokes_terminal_velocity. Inputs, in order: diameter, rho_particle, rho_fluid, mu, g.
 * C function: `rm_fluidparticles_stokes_terminal_velocity_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun stokesTerminalVelocityPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.stokesTerminalVelocityPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through fluidized_bed_pressure_drop. Inputs, in order: height, voidage, rho_particle, rho_fluid, g.
 * C function: `rm_fluidparticles_fluidized_bed_pressure_drop_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun fluidizedBedPressureDropPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.fluidizedBedPressureDropPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through bed_height_at_voidage. Inputs, in order: height0, voidage0, voidage.
 * C function: `rm_fluidparticles_bed_height_at_voidage_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun bedHeightAtVoidagePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.bedHeightAtVoidagePropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through richardson_minimum_fluidization_reynolds. Inputs, in order: ar.
 * C function: `rm_fluidparticles_richardson_minimum_fluidization_reynolds_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun richardsonMinimumFluidizationReynoldsPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.richardsonMinimumFluidizationReynoldsPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through saxena_vogel_minimum_fluidization_reynolds. Inputs, in order: ar.
 * C function: `rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun saxenaVogelMinimumFluidizationReynoldsPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.saxenaVogelMinimumFluidizationReynoldsPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through babu_minimum_fluidization_reynolds. Inputs, in order: ar.
 * C function: `rm_fluidparticles_babu_minimum_fluidization_reynolds_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun babuMinimumFluidizationReynoldsPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.babuMinimumFluidizationReynoldsPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through thonglimp_minimum_fluidization_reynolds. Inputs, in order: ar.
 * C function: `rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun thonglimpMinimumFluidizationReynoldsPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.thonglimpMinimumFluidizationReynoldsPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through francis_wall_factor. Inputs, in order: wall_ratio.
 * C function: `rm_fluidparticles_francis_wall_factor_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun francisWallFactorPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.francisWallFactorPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through haberman_sayre_wall_factor. Inputs, in order: wall_ratio.
 * C function: `rm_fluidparticles_haberman_sayre_wall_factor_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun habermanSayreWallFactorPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.habermanSayreWallFactorPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through munroe_wall_factor. Inputs, in order: wall_ratio.
 * C function: `rm_fluidparticles_munroe_wall_factor_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun munroeWallFactorPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.munroeWallFactorPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through di_felice_wall_factor. Inputs, in order: re, wall_ratio.
 * C function: `rm_fluidparticles_di_felice_wall_factor_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun diFeliceWallFactorPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.diFeliceWallFactorPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through dimensionless_diameter. Inputs, in order: diameter, rho_particle, rho_fluid, mu, g.
 * C function: `rm_fluidparticles_dimensionless_diameter_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun dimensionlessDiameterPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.dimensionlessDiameterPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through dimensionless_velocity. Inputs, in order: velocity, rho_particle, rho_fluid, mu, g.
 * C function: `rm_fluidparticles_dimensionless_velocity_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun dimensionlessVelocityPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.dimensionlessVelocityPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through stokes_number. Inputs, in order: velocity, diameter, rho_particle, mu, length.
 * C function: `rm_fluidparticles_stokes_number_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun stokesNumberPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.stokesNumberPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through ferguson_church_dimensionless_velocity. Inputs, in order: d_star, c1, c2.
 * C function: `rm_fluidparticles_ferguson_church_dimensionless_velocity_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun fergusonChurchDimensionlessVelocityPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.fergusonChurchDimensionlessVelocityPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through hadamard_rybczynski_factor. Inputs, in order: viscosity_ratio.
 * C function: `rm_fluidparticles_hadamard_rybczynski_factor_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun hadamardRybczynskiFactorPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.hadamardRybczynskiFactorPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through hadamard_rybczynski_drag_coefficient. Inputs, in order: re, viscosity_ratio.
 * C function: `rm_fluidparticles_hadamard_rybczynski_drag_coefficient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun hadamardRybczynskiDragCoefficientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.hadamardRybczynskiDragCoefficientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through hadamard_rybczynski_terminal_velocity. Inputs, in order: diameter, rho_particle, rho_fluid, mu, mu_particle, g.
 * C function: `rm_fluidparticles_hadamard_rybczynski_terminal_velocity_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun hadamardRybczynskiTerminalVelocityPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.hadamardRybczynskiTerminalVelocityPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through holzer_sommerfeld_drag_coefficient. Inputs, in order: re, sphericity, crosswise_sphericity.
 * C function: `rm_fluidparticles_holzer_sommerfeld_drag_coefficient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun holzerSommerfeldDragCoefficientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.holzerSommerfeldDragCoefficientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through tran_cong_drag_coefficient. Inputs, in order: re, diameter_ratio, circularity.
 * C function: `rm_fluidparticles_tran_cong_drag_coefficient_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun tranCongDragCoefficientPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.tranCongDragCoefficientPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through power_law_particle_reynolds_number. Inputs, in order: velocity, diameter, rho_fluid, consistency, flow_index.
 * C function: `rm_fluidparticles_power_law_particle_reynolds_number_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun powerLawParticleReynoldsNumberPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.powerLawParticleReynoldsNumberPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through power_law_drag_coefficient_amu. Inputs, in order: re, flow_index.
 * C function: `rm_fluidparticles_power_law_drag_coefficient_amu_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun powerLawDragCoefficientAmuPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.powerLawDragCoefficientAmuPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through power_law_drag_coefficient_kmy. Inputs, in order: re, flow_index.
 * C function: `rm_fluidparticles_power_law_drag_coefficient_kmy_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun powerLawDragCoefficientKmyPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.powerLawDragCoefficientKmyPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through power_law_terminal_velocity_amu. Inputs, in order: diameter, rho_particle, rho_fluid, consistency, flow_index, g.
 * C function: `rm_fluidparticles_power_law_terminal_velocity_amu_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun powerLawTerminalVelocityAmuPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.powerLawTerminalVelocityAmuPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through power_law_terminal_velocity_kmy. Inputs, in order: diameter, rho_particle, rho_fluid, consistency, flow_index, g.
 * C function: `rm_fluidparticles_power_law_terminal_velocity_kmy_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun powerLawTerminalVelocityKmyPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.powerLawTerminalVelocityKmyPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through gravity_yield_number. Inputs, in order: yield_stress, diameter, rho_particle, rho_fluid, g.
 * C function: `rm_fluidparticles_gravity_yield_number_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun gravityYieldNumberPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.gravityYieldNumberPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through eotvos_number. Inputs, in order: diameter, rho_particle, rho_fluid, surface_tension, g.
 * C function: `rm_fluidparticles_eotvos_number_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun eotvosNumberPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.eotvosNumberPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through morton_number. Inputs, in order: rho_particle, rho_fluid, mu, surface_tension, g.
 * C function: `rm_fluidparticles_morton_number_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun mortonNumberPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.mortonNumberPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through mendelson_bubble_velocity. Inputs, in order: diameter, rho_fluid, surface_tension, g.
 * C function: `rm_fluidparticles_mendelson_bubble_velocity_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun mendelsonBubbleVelocityPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.mendelsonBubbleVelocityPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through davies_taylor_bubble_velocity. Inputs, in order: curvature_radius, g.
 * C function: `rm_fluidparticles_davies_taylor_bubble_velocity_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun daviesTaylorBubbleVelocityPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.daviesTaylorBubbleVelocityPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through bubble_drag_coefficient_tomiyama_clean. Inputs, in order: re, eotvos.
 * C function: `rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun bubbleDragCoefficientTomiyamaCleanPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.bubbleDragCoefficientTomiyamaCleanPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through bubble_drag_coefficient_tomiyama_contaminated. Inputs, in order: re, eotvos.
 * C function: `rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun bubbleDragCoefficientTomiyamaContaminatedPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.bubbleDragCoefficientTomiyamaContaminatedPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through distorted_drag_coefficient_ishii_zuber. Inputs, in order: eotvos.
 * C function: `rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun distortedDragCoefficientIshiiZuberPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.distortedDragCoefficientIshiiZuberPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through grace_terminal_velocity. Inputs, in order: diameter, rho_particle, rho_fluid, mu, surface_tension, g.
 * C function: `rm_fluidparticles_grace_terminal_velocity_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun graceTerminalVelocityPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.graceTerminalVelocityPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through random_bed_voidage_jeschar. Inputs, in order: diameter_ratio.
 * C function: `rm_fluidparticles_random_bed_voidage_jeschar_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun randomBedVoidageJescharPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.randomBedVoidageJescharPropagate(values, stdDevs, correlation).toKotlin()

/**
 * Propagate uncertainty through random_bed_voidage_dixon. Inputs, in order: diameter_ratio.
 * C function: `rm_fluidparticles_random_bed_voidage_dixon_propagate`.
 * @param values nominal values
 * @param stdDevs standard deviations
 * @param correlation square correlation matrix, or null for independent inputs
 * @return the value, the deviation and the gradient
 */
fun randomBedVoidageDixonPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): UncertainResult =
    Propagation.randomBedVoidageDixonPropagate(values, stdDevs, correlation).toKotlin()
