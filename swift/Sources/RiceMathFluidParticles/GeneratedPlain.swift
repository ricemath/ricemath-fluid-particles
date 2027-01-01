// DO NOT EDIT. Written by python3 -I tools/gen_swift.py from the C headers.
// Swift wrappers of the C functions of the plain group.

import CRiceMathFluidParticles

extension FluidParticles {
  public static func particleReynoldsNumber(velocity: Double, diameter: Double, rhoFluid: Double, mu: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_particle_reynolds_number(velocity, diameter, rhoFluid, mu, out, detail) }
  }

  public static func particleReynoldsNumber(velocity: Float, diameter: Float, rhoFluid: Float, mu: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_particle_reynolds_number_f32(velocity, diameter, rhoFluid, mu, out, detail) }
  }

  public static func packedBedReynoldsNumber(velocity: Double, diameter: Double, rhoFluid: Double, mu: Double, voidage: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_packed_bed_reynolds_number(velocity, diameter, rhoFluid, mu, voidage, out, detail) }
  }

  public static func packedBedReynoldsNumber(velocity: Float, diameter: Float, rhoFluid: Float, mu: Float, voidage: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_packed_bed_reynolds_number_f32(velocity, diameter, rhoFluid, mu, voidage, out, detail) }
  }

  public static func archimedesNumber(diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_archimedes_number(diameter, rhoParticle, rhoFluid, mu, g, out, detail) }
  }

  public static func archimedesNumber(diameter: Float, rhoParticle: Float, rhoFluid: Float, mu: Float, g: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_archimedes_number_f32(diameter, rhoParticle, rhoFluid, mu, g, out, detail) }
  }

  public static func stokesDragCoefficient(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_stokes_drag_coefficient(re, out, detail) }
  }

  public static func stokesDragCoefficient(re: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_stokes_drag_coefficient_f32(re, out, detail) }
  }

  public static func oseenDragCoefficient(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_oseen_drag_coefficient(re, out, detail) }
  }

  public static func oseenDragCoefficient(re: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_oseen_drag_coefficient_f32(re, out, detail) }
  }

  public static func schillerNaumannDragCoefficient(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_schiller_naumann_drag_coefficient(re, out, detail) }
  }

  public static func schillerNaumannDragCoefficient(re: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_schiller_naumann_drag_coefficient_f32(re, out, detail) }
  }

  public static func cliftGauvinDragCoefficient(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_clift_gauvin_drag_coefficient(re, out, detail) }
  }

  public static func cliftGauvinDragCoefficient(re: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_clift_gauvin_drag_coefficient_f32(re, out, detail) }
  }

  public static func haiderLevenspielDragCoefficient(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_haider_levenspiel_drag_coefficient(re, out, detail) }
  }

  public static func haiderLevenspielDragCoefficient(re: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_haider_levenspiel_drag_coefficient_f32(re, out, detail) }
  }

  public static func morrisonDragCoefficient(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_morrison_drag_coefficient(re, out, detail) }
  }

  public static func morrisonDragCoefficient(re: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_morrison_drag_coefficient_f32(re, out, detail) }
  }

  public static func almedeijDragCoefficient(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_almedeij_drag_coefficient(re, out, detail) }
  }

  public static func almedeijDragCoefficient(re: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_almedeij_drag_coefficient_f32(re, out, detail) }
  }

  public static func ceylanDragCoefficient(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_ceylan_drag_coefficient(re, out, detail) }
  }

  public static func ceylanDragCoefficient(re: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_ceylan_drag_coefficient_f32(re, out, detail) }
  }

  public static func chengDragCoefficient(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_cheng_drag_coefficient(re, out, detail) }
  }

  public static func chengDragCoefficient(re: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_cheng_drag_coefficient_f32(re, out, detail) }
  }

  public static func khanRichardsonDragCoefficient(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_khan_richardson_drag_coefficient(re, out, detail) }
  }

  public static func khanRichardsonDragCoefficient(re: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_khan_richardson_drag_coefficient_f32(re, out, detail) }
  }

  public static func swameeOjhaDragCoefficient(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_swamee_ojha_drag_coefficient(re, out, detail) }
  }

  public static func swameeOjhaDragCoefficient(re: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_swamee_ojha_drag_coefficient_f32(re, out, detail) }
  }

  public static func rouseDragCoefficient(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_rouse_drag_coefficient(re, out, detail) }
  }

  public static func rouseDragCoefficient(re: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_rouse_drag_coefficient_f32(re, out, detail) }
  }

  public static func engelundHansenDragCoefficient(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_engelund_hansen_drag_coefficient(re, out, detail) }
  }

  public static func engelundHansenDragCoefficient(re: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_engelund_hansen_drag_coefficient_f32(re, out, detail) }
  }

  public static func grafDragCoefficient(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_graf_drag_coefficient(re, out, detail) }
  }

  public static func grafDragCoefficient(re: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_graf_drag_coefficient_f32(re, out, detail) }
  }

  public static func mikhailovFreireDragCoefficient(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_mikhailov_freire_drag_coefficient(re, out, detail) }
  }

  public static func mikhailovFreireDragCoefficient(re: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_mikhailov_freire_drag_coefficient_f32(re, out, detail) }
  }

  public static func haiderLevenspielShapeDragCoefficient(re: Double, sphericity: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_haider_levenspiel_shape_drag_coefficient(re, sphericity, out, detail) }
  }

  public static func haiderLevenspielShapeDragCoefficient(re: Float, sphericity: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_f32(re, sphericity, out, detail) }
  }

  public static func ganserDragCoefficient(re: Double, sphericity: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_ganser_drag_coefficient(re, sphericity, out, detail) }
  }

  public static func ganserDragCoefficient(re: Float, sphericity: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_ganser_drag_coefficient_f32(re, sphericity, out, detail) }
  }

  public static func ergunMinimumFluidizationReynolds(ar: Double, voidage: Double, sphericity: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_ergun_minimum_fluidization_reynolds(ar, voidage, sphericity, out, detail) }
  }

  public static func ergunMinimumFluidizationReynolds(ar: Float, voidage: Float, sphericity: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_ergun_minimum_fluidization_reynolds_f32(ar, voidage, sphericity, out, detail) }
  }

  public static func wenYuMinimumFluidizationReynolds(ar: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_wen_yu_minimum_fluidization_reynolds(ar, out, detail) }
  }

  public static func wenYuMinimumFluidizationReynolds(ar: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_f32(ar, out, detail) }
  }

  public static func chitesterMinimumFluidizationReynolds(ar: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_chitester_minimum_fluidization_reynolds(ar, out, detail) }
  }

  public static func chitesterMinimumFluidizationReynolds(ar: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_chitester_minimum_fluidization_reynolds_f32(ar, out, detail) }
  }

  public static func graceMinimumFluidizationReynolds(ar: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_grace_minimum_fluidization_reynolds(ar, out, detail) }
  }

  public static func graceMinimumFluidizationReynolds(ar: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_grace_minimum_fluidization_reynolds_f32(ar, out, detail) }
  }

  public static func wenYuVoidageInertial(sphericity: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_wen_yu_voidage_inertial(sphericity, out, detail) }
  }

  public static func wenYuVoidageInertial(sphericity: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_wen_yu_voidage_inertial_f32(sphericity, out, detail) }
  }

  public static func wenYuVoidageViscous(sphericity: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_wen_yu_voidage_viscous(sphericity, out, detail) }
  }

  public static func wenYuVoidageViscous(sphericity: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_wen_yu_voidage_viscous_f32(sphericity, out, detail) }
  }

  public static func richardsonZakiExponent(re: Double, wallRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_richardson_zaki_exponent(re, wallRatio, out, detail) }
  }

  public static func richardsonZakiExponent(re: Float, wallRatio: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_richardson_zaki_exponent_f32(re, wallRatio, out, detail) }
  }

  public static func garsideAlDibouniExponent(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_garside_al_dibouni_exponent(re, out, detail) }
  }

  public static func garsideAlDibouniExponent(re: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_garside_al_dibouni_exponent_f32(re, out, detail) }
  }

  public static func roweExponent(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_rowe_exponent(re, out, detail) }
  }

  public static func roweExponent(re: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_rowe_exponent_f32(re, out, detail) }
  }

  public static func hinderedSettlingVelocity(vTerminal: Double, voidage: Double, n: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_hindered_settling_velocity(vTerminal, voidage, n, out, detail) }
  }

  public static func hinderedSettlingVelocity(vTerminal: Float, voidage: Float, n: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_hindered_settling_velocity_f32(vTerminal, voidage, n, out, detail) }
  }

  public static func expandedBedVoidage(velocity: Double, vTerminal: Double, n: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_expanded_bed_voidage(velocity, vTerminal, n, out, detail) }
  }

  public static func expandedBedVoidage(velocity: Float, vTerminal: Float, n: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_expanded_bed_voidage_f32(velocity, vTerminal, n, out, detail) }
  }

  public static func ergunPressureGradient(diameter: Double, voidage: Double, velocity: Double, rhoFluid: Double, mu: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_ergun_pressure_gradient(diameter, voidage, velocity, rhoFluid, mu, out, detail) }
  }

  public static func ergunPressureGradient(diameter: Float, voidage: Float, velocity: Float, rhoFluid: Float, mu: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_ergun_pressure_gradient_f32(diameter, voidage, velocity, rhoFluid, mu, out, detail) }
  }

  public static func ktaPressureGradient(diameter: Double, voidage: Double, velocity: Double, rhoFluid: Double, mu: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_kta_pressure_gradient(diameter, voidage, velocity, rhoFluid, mu, out, detail) }
  }

  public static func ktaPressureGradient(diameter: Float, voidage: Float, velocity: Float, rhoFluid: Float, mu: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_kta_pressure_gradient_f32(diameter, voidage, velocity, rhoFluid, mu, out, detail) }
  }

  public static func kozenyCarmanPressureGradient(diameter: Double, voidage: Double, velocity: Double, rhoFluid: Double, mu: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_kozeny_carman_pressure_gradient(diameter, voidage, velocity, rhoFluid, mu, out, detail) }
  }

  public static func kozenyCarmanPressureGradient(diameter: Float, voidage: Float, velocity: Float, rhoFluid: Float, mu: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_kozeny_carman_pressure_gradient_f32(diameter, voidage, velocity, rhoFluid, mu, out, detail) }
  }

  public static func ergunSuperficialVelocity(diameter: Double, voidage: Double, gradient: Double, rhoFluid: Double, mu: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_ergun_superficial_velocity(diameter, voidage, gradient, rhoFluid, mu, out, detail) }
  }

  public static func ergunSuperficialVelocity(diameter: Float, voidage: Float, gradient: Float, rhoFluid: Float, mu: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_ergun_superficial_velocity_f32(diameter, voidage, gradient, rhoFluid, mu, out, detail) }
  }

  public static func stokesRelaxationTime(diameter: Double, rhoParticle: Double, mu: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_stokes_relaxation_time(diameter, rhoParticle, mu, out, detail) }
  }

  public static func stokesRelaxationTime(diameter: Float, rhoParticle: Float, mu: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_stokes_relaxation_time_f32(diameter, rhoParticle, mu, out, detail) }
  }

  public static func stokesTransientVelocity(time: Double, tau: Double, v0: Double, vTerminal: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_stokes_transient_velocity(time, tau, v0, vTerminal, out, detail) }
  }

  public static func stokesTransientVelocity(time: Float, tau: Float, v0: Float, vTerminal: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_stokes_transient_velocity_f32(time, tau, v0, vTerminal, out, detail) }
  }

  public static func stokesTransientDistance(time: Double, tau: Double, v0: Double, vTerminal: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_stokes_transient_distance(time, tau, v0, vTerminal, out, detail) }
  }

  public static func stokesTransientDistance(time: Float, tau: Float, v0: Float, vTerminal: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_stokes_transient_distance_f32(time, tau, v0, vTerminal, out, detail) }
  }

  public static func stokesTerminalVelocity(diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_stokes_terminal_velocity(diameter, rhoParticle, rhoFluid, mu, g, out, detail) }
  }

  public static func stokesTerminalVelocity(diameter: Float, rhoParticle: Float, rhoFluid: Float, mu: Float, g: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_stokes_terminal_velocity_f32(diameter, rhoParticle, rhoFluid, mu, g, out, detail) }
  }

  public static func fluidizedBedPressureDrop(height: Double, voidage: Double, rhoParticle: Double, rhoFluid: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_fluidized_bed_pressure_drop(height, voidage, rhoParticle, rhoFluid, g, out, detail) }
  }

  public static func fluidizedBedPressureDrop(height: Float, voidage: Float, rhoParticle: Float, rhoFluid: Float, g: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_fluidized_bed_pressure_drop_f32(height, voidage, rhoParticle, rhoFluid, g, out, detail) }
  }

  public static func bedHeightAtVoidage(height0: Double, voidage0: Double, voidage: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_bed_height_at_voidage(height0, voidage0, voidage, out, detail) }
  }

  public static func bedHeightAtVoidage(height0: Float, voidage0: Float, voidage: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_bed_height_at_voidage_f32(height0, voidage0, voidage, out, detail) }
  }

  public static func richardsonMinimumFluidizationReynolds(ar: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_richardson_minimum_fluidization_reynolds(ar, out, detail) }
  }

  public static func richardsonMinimumFluidizationReynolds(ar: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_richardson_minimum_fluidization_reynolds_f32(ar, out, detail) }
  }

  public static func saxenaVogelMinimumFluidizationReynolds(ar: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds(ar, out, detail) }
  }

  public static func saxenaVogelMinimumFluidizationReynolds(ar: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_f32(ar, out, detail) }
  }

  public static func babuMinimumFluidizationReynolds(ar: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_babu_minimum_fluidization_reynolds(ar, out, detail) }
  }

  public static func babuMinimumFluidizationReynolds(ar: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_babu_minimum_fluidization_reynolds_f32(ar, out, detail) }
  }

  public static func thonglimpMinimumFluidizationReynolds(ar: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_thonglimp_minimum_fluidization_reynolds(ar, out, detail) }
  }

  public static func thonglimpMinimumFluidizationReynolds(ar: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_f32(ar, out, detail) }
  }

  public static func dragCoefficient(law: Int32, sphericity: Double, re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_drag_coefficient(law, sphericity, re, out, detail) }
  }

  public static func dragCoefficient(law: Int32, sphericity: Float, re: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_drag_coefficient_f32(law, sphericity, re, out, detail) }
  }

  public static func settlingVelocity(law: Int32, sphericity: Double, diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_settling_velocity(law, sphericity, diameter, rhoParticle, rhoFluid, mu, g, out, detail) }
  }

  public static func settlingVelocity(law: Int32, sphericity: Float, diameter: Float, rhoParticle: Float, rhoFluid: Float, mu: Float, g: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_settling_velocity_f32(law, sphericity, diameter, rhoParticle, rhoFluid, mu, g, out, detail) }
  }

  public static func terminalReynoldsNumber(drag: @escaping (Double) throws -> Double, ar: Double, reMax: Double) throws -> Double {
    return try invokeDrag(drag, Double(0)) { callback, context, out, detail in rm_fluidparticles_terminal_reynolds_number(callback, context, ar, reMax, out, detail) }
  }

  public static func terminalReynoldsNumber(drag: @escaping (Float) throws -> Float, ar: Float, reMax: Float) throws -> Float {
    return try invokeDragF32(drag, Float(0)) { callback, context, out, detail in rm_fluidparticles_terminal_reynolds_number_f32(callback, context, ar, reMax, out, detail) }
  }

  public static func terminalVelocity(drag: @escaping (Double) throws -> Double, diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double, reMax: Double) throws -> Double {
    return try invokeDrag(drag, Double(0)) { callback, context, out, detail in rm_fluidparticles_terminal_velocity(callback, context, diameter, rhoParticle, rhoFluid, mu, g, reMax, out, detail) }
  }

  public static func terminalVelocity(drag: @escaping (Float) throws -> Float, diameter: Float, rhoParticle: Float, rhoFluid: Float, mu: Float, g: Float, reMax: Float) throws -> Float {
    return try invokeDragF32(drag, Float(0)) { callback, context, out, detail in rm_fluidparticles_terminal_velocity_f32(callback, context, diameter, rhoParticle, rhoFluid, mu, g, reMax, out, detail) }
  }

  public static func francisWallFactor(wallRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_francis_wall_factor(wallRatio, out, detail) }
  }

  public static func francisWallFactor(wallRatio: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_francis_wall_factor_f32(wallRatio, out, detail) }
  }

  public static func habermanSayreWallFactor(wallRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_haberman_sayre_wall_factor(wallRatio, out, detail) }
  }

  public static func habermanSayreWallFactor(wallRatio: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_haberman_sayre_wall_factor_f32(wallRatio, out, detail) }
  }

  public static func munroeWallFactor(wallRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_munroe_wall_factor(wallRatio, out, detail) }
  }

  public static func munroeWallFactor(wallRatio: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_munroe_wall_factor_f32(wallRatio, out, detail) }
  }

  public static func diFeliceWallFactor(re: Double, wallRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_di_felice_wall_factor(re, wallRatio, out, detail) }
  }

  public static func diFeliceWallFactor(re: Float, wallRatio: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_di_felice_wall_factor_f32(re, wallRatio, out, detail) }
  }

  public static func dimensionlessDiameter(diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_dimensionless_diameter(diameter, rhoParticle, rhoFluid, mu, g, out, detail) }
  }

  public static func dimensionlessDiameter(diameter: Float, rhoParticle: Float, rhoFluid: Float, mu: Float, g: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_dimensionless_diameter_f32(diameter, rhoParticle, rhoFluid, mu, g, out, detail) }
  }

  public static func dimensionlessVelocity(velocity: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_dimensionless_velocity(velocity, rhoParticle, rhoFluid, mu, g, out, detail) }
  }

  public static func dimensionlessVelocity(velocity: Float, rhoParticle: Float, rhoFluid: Float, mu: Float, g: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_dimensionless_velocity_f32(velocity, rhoParticle, rhoFluid, mu, g, out, detail) }
  }

  public static func stokesNumber(velocity: Double, diameter: Double, rhoParticle: Double, mu: Double, length: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_stokes_number(velocity, diameter, rhoParticle, mu, length, out, detail) }
  }

  public static func stokesNumber(velocity: Float, diameter: Float, rhoParticle: Float, mu: Float, length: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_stokes_number_f32(velocity, diameter, rhoParticle, mu, length, out, detail) }
  }

  public static func fergusonChurchDimensionlessVelocity(dStar: Double, c1: Double, c2: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_ferguson_church_dimensionless_velocity(dStar, c1, c2, out, detail) }
  }

  public static func fergusonChurchDimensionlessVelocity(dStar: Float, c1: Float, c2: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_ferguson_church_dimensionless_velocity_f32(dStar, c1, c2, out, detail) }
  }

  public static func hadamardRybczynskiFactor(viscosityRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_hadamard_rybczynski_factor(viscosityRatio, out, detail) }
  }

  public static func hadamardRybczynskiFactor(viscosityRatio: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_hadamard_rybczynski_factor_f32(viscosityRatio, out, detail) }
  }

  public static func hadamardRybczynskiDragCoefficient(re: Double, viscosityRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_hadamard_rybczynski_drag_coefficient(re, viscosityRatio, out, detail) }
  }

  public static func hadamardRybczynskiDragCoefficient(re: Float, viscosityRatio: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_hadamard_rybczynski_drag_coefficient_f32(re, viscosityRatio, out, detail) }
  }

  public static func hadamardRybczynskiTerminalVelocity(diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, muParticle: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_hadamard_rybczynski_terminal_velocity(diameter, rhoParticle, rhoFluid, mu, muParticle, g, out, detail) }
  }

  public static func hadamardRybczynskiTerminalVelocity(diameter: Float, rhoParticle: Float, rhoFluid: Float, mu: Float, muParticle: Float, g: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_hadamard_rybczynski_terminal_velocity_f32(diameter, rhoParticle, rhoFluid, mu, muParticle, g, out, detail) }
  }

  public static func holzerSommerfeldDragCoefficient(re: Double, sphericity: Double, crosswiseSphericity: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_holzer_sommerfeld_drag_coefficient(re, sphericity, crosswiseSphericity, out, detail) }
  }

  public static func holzerSommerfeldDragCoefficient(re: Float, sphericity: Float, crosswiseSphericity: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_holzer_sommerfeld_drag_coefficient_f32(re, sphericity, crosswiseSphericity, out, detail) }
  }

  public static func tranCongDragCoefficient(re: Double, diameterRatio: Double, circularity: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_tran_cong_drag_coefficient(re, diameterRatio, circularity, out, detail) }
  }

  public static func tranCongDragCoefficient(re: Float, diameterRatio: Float, circularity: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_tran_cong_drag_coefficient_f32(re, diameterRatio, circularity, out, detail) }
  }

  public static func bassetHistoryForce(relativeVelocity: [Double], dt: Double, diameter: Double, rhoFluid: Double, mu: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in relativeVelocity.withUnsafeBufferPointer { relativeVelocityPointer in rm_fluidparticles_basset_history_force(relativeVelocityPointer.baseAddress, relativeVelocity.count, dt, diameter, rhoFluid, mu, out, detail) } }
  }

  public static func bassetHistoryForce(relativeVelocity: [Float], dt: Float, diameter: Float, rhoFluid: Float, mu: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in relativeVelocity.withUnsafeBufferPointer { relativeVelocityPointer in rm_fluidparticles_basset_history_force_f32(relativeVelocityPointer.baseAddress, relativeVelocity.count, dt, diameter, rhoFluid, mu, out, detail) } }
  }

  public static func particleTrajectoryStep(drag: @escaping (Double) throws -> Double, state: [Double], diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double, fluidVelocity: [Double], dt: Double) throws -> [Double] {
    try requireCount(state.count, 4, "state")
    try requireCount(fluidVelocity.count, 2, "fluid_velocity")
    return try invokeDragArray(drag, [Double](repeating: 0, count: 4)) { callback, context, out, detail in state.withUnsafeBufferPointer { statePointer in fluidVelocity.withUnsafeBufferPointer { fluidVelocityPointer in rm_fluidparticles_particle_trajectory_step(callback, context, statePointer.baseAddress, diameter, rhoParticle, rhoFluid, mu, g, fluidVelocityPointer.baseAddress, dt, out, detail) } } }
  }

  public static func particleTrajectoryStep(drag: @escaping (Float) throws -> Float, state: [Float], diameter: Float, rhoParticle: Float, rhoFluid: Float, mu: Float, g: Float, fluidVelocity: [Float], dt: Float) throws -> [Float] {
    try requireCount(state.count, 4, "state")
    try requireCount(fluidVelocity.count, 2, "fluid_velocity")
    return try invokeDragArrayF32(drag, [Float](repeating: 0, count: 4)) { callback, context, out, detail in state.withUnsafeBufferPointer { statePointer in fluidVelocity.withUnsafeBufferPointer { fluidVelocityPointer in rm_fluidparticles_particle_trajectory_step_f32(callback, context, statePointer.baseAddress, diameter, rhoParticle, rhoFluid, mu, g, fluidVelocityPointer.baseAddress, dt, out, detail) } } }
  }

  public static func powerLawParticleReynoldsNumber(velocity: Double, diameter: Double, rhoFluid: Double, consistency: Double, flowIndex: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_power_law_particle_reynolds_number(velocity, diameter, rhoFluid, consistency, flowIndex, out, detail) }
  }

  public static func powerLawParticleReynoldsNumber(velocity: Float, diameter: Float, rhoFluid: Float, consistency: Float, flowIndex: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_power_law_particle_reynolds_number_f32(velocity, diameter, rhoFluid, consistency, flowIndex, out, detail) }
  }

  public static func powerLawDragCoefficientAmu(re: Double, flowIndex: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_power_law_drag_coefficient_amu(re, flowIndex, out, detail) }
  }

  public static func powerLawDragCoefficientAmu(re: Float, flowIndex: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_power_law_drag_coefficient_amu_f32(re, flowIndex, out, detail) }
  }

  public static func powerLawDragCoefficientKmy(re: Double, flowIndex: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_power_law_drag_coefficient_kmy(re, flowIndex, out, detail) }
  }

  public static func powerLawDragCoefficientKmy(re: Float, flowIndex: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_power_law_drag_coefficient_kmy_f32(re, flowIndex, out, detail) }
  }

  public static func powerLawTerminalVelocityAmu(diameter: Double, rhoParticle: Double, rhoFluid: Double, consistency: Double, flowIndex: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_power_law_terminal_velocity_amu(diameter, rhoParticle, rhoFluid, consistency, flowIndex, g, out, detail) }
  }

  public static func powerLawTerminalVelocityAmu(diameter: Float, rhoParticle: Float, rhoFluid: Float, consistency: Float, flowIndex: Float, g: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_power_law_terminal_velocity_amu_f32(diameter, rhoParticle, rhoFluid, consistency, flowIndex, g, out, detail) }
  }

  public static func powerLawTerminalVelocityKmy(diameter: Double, rhoParticle: Double, rhoFluid: Double, consistency: Double, flowIndex: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_power_law_terminal_velocity_kmy(diameter, rhoParticle, rhoFluid, consistency, flowIndex, g, out, detail) }
  }

  public static func powerLawTerminalVelocityKmy(diameter: Float, rhoParticle: Float, rhoFluid: Float, consistency: Float, flowIndex: Float, g: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_power_law_terminal_velocity_kmy_f32(diameter, rhoParticle, rhoFluid, consistency, flowIndex, g, out, detail) }
  }

  public static func gravityYieldNumber(yieldStress: Double, diameter: Double, rhoParticle: Double, rhoFluid: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_gravity_yield_number(yieldStress, diameter, rhoParticle, rhoFluid, g, out, detail) }
  }

  public static func gravityYieldNumber(yieldStress: Float, diameter: Float, rhoParticle: Float, rhoFluid: Float, g: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_gravity_yield_number_f32(yieldStress, diameter, rhoParticle, rhoFluid, g, out, detail) }
  }

  public static func eotvosNumber(diameter: Double, rhoParticle: Double, rhoFluid: Double, surfaceTension: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_eotvos_number(diameter, rhoParticle, rhoFluid, surfaceTension, g, out, detail) }
  }

  public static func eotvosNumber(diameter: Float, rhoParticle: Float, rhoFluid: Float, surfaceTension: Float, g: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_eotvos_number_f32(diameter, rhoParticle, rhoFluid, surfaceTension, g, out, detail) }
  }

  public static func mortonNumber(rhoParticle: Double, rhoFluid: Double, mu: Double, surfaceTension: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_morton_number(rhoParticle, rhoFluid, mu, surfaceTension, g, out, detail) }
  }

  public static func mortonNumber(rhoParticle: Float, rhoFluid: Float, mu: Float, surfaceTension: Float, g: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_morton_number_f32(rhoParticle, rhoFluid, mu, surfaceTension, g, out, detail) }
  }

  public static func mendelsonBubbleVelocity(diameter: Double, rhoFluid: Double, surfaceTension: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_mendelson_bubble_velocity(diameter, rhoFluid, surfaceTension, g, out, detail) }
  }

  public static func mendelsonBubbleVelocity(diameter: Float, rhoFluid: Float, surfaceTension: Float, g: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_mendelson_bubble_velocity_f32(diameter, rhoFluid, surfaceTension, g, out, detail) }
  }

  public static func daviesTaylorBubbleVelocity(curvatureRadius: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_davies_taylor_bubble_velocity(curvatureRadius, g, out, detail) }
  }

  public static func daviesTaylorBubbleVelocity(curvatureRadius: Float, g: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_davies_taylor_bubble_velocity_f32(curvatureRadius, g, out, detail) }
  }

  public static func bubbleDragCoefficientTomiyamaClean(re: Double, eotvos: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean(re, eotvos, out, detail) }
  }

  public static func bubbleDragCoefficientTomiyamaClean(re: Float, eotvos: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_f32(re, eotvos, out, detail) }
  }

  public static func bubbleDragCoefficientTomiyamaContaminated(re: Double, eotvos: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated(re, eotvos, out, detail) }
  }

  public static func bubbleDragCoefficientTomiyamaContaminated(re: Float, eotvos: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_f32(re, eotvos, out, detail) }
  }

  public static func distortedDragCoefficientIshiiZuber(eotvos: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_distorted_drag_coefficient_ishii_zuber(eotvos, out, detail) }
  }

  public static func distortedDragCoefficientIshiiZuber(eotvos: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_f32(eotvos, out, detail) }
  }

  public static func graceTerminalVelocity(diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, surfaceTension: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_grace_terminal_velocity(diameter, rhoParticle, rhoFluid, mu, surfaceTension, g, out, detail) }
  }

  public static func graceTerminalVelocity(diameter: Float, rhoParticle: Float, rhoFluid: Float, mu: Float, surfaceTension: Float, g: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_grace_terminal_velocity_f32(diameter, rhoParticle, rhoFluid, mu, surfaceTension, g, out, detail) }
  }

  public static func randomBedVoidageJeschar(diameterRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_random_bed_voidage_jeschar(diameterRatio, out, detail) }
  }

  public static func randomBedVoidageJeschar(diameterRatio: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_random_bed_voidage_jeschar_f32(diameterRatio, out, detail) }
  }

  public static func randomBedVoidageDixon(diameterRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_random_bed_voidage_dixon(diameterRatio, out, detail) }
  }

  public static func randomBedVoidageDixon(diameterRatio: Float) throws -> Float {
    return try invoke(Float(0)) { out, detail in rm_fluidparticles_random_bed_voidage_dixon_f32(diameterRatio, out, detail) }
  }

  public static func particleReynoldsNumberRatio(velocity: Double, diameter: Double, rhoFluid: Double, mu: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_particle_reynolds_number_ratio(velocity, diameter, rhoFluid, mu, out, detail) }
  }

  public static func particleReynoldsNumberI64(velocity: Double, diameter: Double, rhoFluid: Double, mu: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_particle_reynolds_number_i64(velocity, diameter, rhoFluid, mu, out, detail) }
  }

  public static func packedBedReynoldsNumberRatio(velocity: Double, diameter: Double, rhoFluid: Double, mu: Double, voidage: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_packed_bed_reynolds_number_ratio(velocity, diameter, rhoFluid, mu, voidage, out, detail) }
  }

  public static func packedBedReynoldsNumberI64(velocity: Double, diameter: Double, rhoFluid: Double, mu: Double, voidage: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_packed_bed_reynolds_number_i64(velocity, diameter, rhoFluid, mu, voidage, out, detail) }
  }

  public static func archimedesNumberRatio(diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_archimedes_number_ratio(diameter, rhoParticle, rhoFluid, mu, g, out, detail) }
  }

  public static func archimedesNumberI64(diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_archimedes_number_i64(diameter, rhoParticle, rhoFluid, mu, g, out, detail) }
  }

  public static func stokesDragCoefficientRatio(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_stokes_drag_coefficient_ratio(re, out, detail) }
  }

  public static func stokesDragCoefficientI64(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_stokes_drag_coefficient_i64(re, out, detail) }
  }

  public static func oseenDragCoefficientRatio(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_oseen_drag_coefficient_ratio(re, out, detail) }
  }

  public static func oseenDragCoefficientI64(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_oseen_drag_coefficient_i64(re, out, detail) }
  }

  public static func schillerNaumannDragCoefficientRatio(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_schiller_naumann_drag_coefficient_ratio(re, out, detail) }
  }

  public static func schillerNaumannDragCoefficientI64(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_schiller_naumann_drag_coefficient_i64(re, out, detail) }
  }

  public static func cliftGauvinDragCoefficientRatio(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_clift_gauvin_drag_coefficient_ratio(re, out, detail) }
  }

  public static func cliftGauvinDragCoefficientI64(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_clift_gauvin_drag_coefficient_i64(re, out, detail) }
  }

  public static func haiderLevenspielDragCoefficientRatio(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_haider_levenspiel_drag_coefficient_ratio(re, out, detail) }
  }

  public static func haiderLevenspielDragCoefficientI64(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_haider_levenspiel_drag_coefficient_i64(re, out, detail) }
  }

  public static func morrisonDragCoefficientRatio(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_morrison_drag_coefficient_ratio(re, out, detail) }
  }

  public static func morrisonDragCoefficientI64(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_morrison_drag_coefficient_i64(re, out, detail) }
  }

  public static func almedeijDragCoefficientRatio(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_almedeij_drag_coefficient_ratio(re, out, detail) }
  }

  public static func almedeijDragCoefficientI64(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_almedeij_drag_coefficient_i64(re, out, detail) }
  }

  public static func ceylanDragCoefficientRatio(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_ceylan_drag_coefficient_ratio(re, out, detail) }
  }

  public static func ceylanDragCoefficientI64(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_ceylan_drag_coefficient_i64(re, out, detail) }
  }

  public static func chengDragCoefficientRatio(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_cheng_drag_coefficient_ratio(re, out, detail) }
  }

  public static func chengDragCoefficientI64(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_cheng_drag_coefficient_i64(re, out, detail) }
  }

  public static func khanRichardsonDragCoefficientRatio(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_khan_richardson_drag_coefficient_ratio(re, out, detail) }
  }

  public static func khanRichardsonDragCoefficientI64(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_khan_richardson_drag_coefficient_i64(re, out, detail) }
  }

  public static func swameeOjhaDragCoefficientRatio(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_swamee_ojha_drag_coefficient_ratio(re, out, detail) }
  }

  public static func swameeOjhaDragCoefficientI64(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_swamee_ojha_drag_coefficient_i64(re, out, detail) }
  }

  public static func rouseDragCoefficientRatio(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_rouse_drag_coefficient_ratio(re, out, detail) }
  }

  public static func rouseDragCoefficientI64(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_rouse_drag_coefficient_i64(re, out, detail) }
  }

  public static func engelundHansenDragCoefficientRatio(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_engelund_hansen_drag_coefficient_ratio(re, out, detail) }
  }

  public static func engelundHansenDragCoefficientI64(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_engelund_hansen_drag_coefficient_i64(re, out, detail) }
  }

  public static func grafDragCoefficientRatio(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_graf_drag_coefficient_ratio(re, out, detail) }
  }

  public static func grafDragCoefficientI64(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_graf_drag_coefficient_i64(re, out, detail) }
  }

  public static func mikhailovFreireDragCoefficientRatio(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_mikhailov_freire_drag_coefficient_ratio(re, out, detail) }
  }

  public static func mikhailovFreireDragCoefficientI64(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_mikhailov_freire_drag_coefficient_i64(re, out, detail) }
  }

  public static func haiderLevenspielShapeDragCoefficientRatio(re: Double, sphericity: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_ratio(re, sphericity, out, detail) }
  }

  public static func haiderLevenspielShapeDragCoefficientI64(re: Double, sphericity: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_i64(re, sphericity, out, detail) }
  }

  public static func ganserDragCoefficientRatio(re: Double, sphericity: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_ganser_drag_coefficient_ratio(re, sphericity, out, detail) }
  }

  public static func ganserDragCoefficientI64(re: Double, sphericity: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_ganser_drag_coefficient_i64(re, sphericity, out, detail) }
  }

  public static func ergunMinimumFluidizationReynoldsRatio(ar: Double, voidage: Double, sphericity: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_ergun_minimum_fluidization_reynolds_ratio(ar, voidage, sphericity, out, detail) }
  }

  public static func ergunMinimumFluidizationReynoldsI64(ar: Double, voidage: Double, sphericity: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_ergun_minimum_fluidization_reynolds_i64(ar, voidage, sphericity, out, detail) }
  }

  public static func wenYuMinimumFluidizationReynoldsRatio(ar: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_ratio(ar, out, detail) }
  }

  public static func wenYuMinimumFluidizationReynoldsI64(ar: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_i64(ar, out, detail) }
  }

  public static func chitesterMinimumFluidizationReynoldsRatio(ar: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_chitester_minimum_fluidization_reynolds_ratio(ar, out, detail) }
  }

  public static func chitesterMinimumFluidizationReynoldsI64(ar: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_chitester_minimum_fluidization_reynolds_i64(ar, out, detail) }
  }

  public static func graceMinimumFluidizationReynoldsRatio(ar: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_grace_minimum_fluidization_reynolds_ratio(ar, out, detail) }
  }

  public static func graceMinimumFluidizationReynoldsI64(ar: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_grace_minimum_fluidization_reynolds_i64(ar, out, detail) }
  }

  public static func wenYuVoidageInertialRatio(sphericity: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_wen_yu_voidage_inertial_ratio(sphericity, out, detail) }
  }

  public static func wenYuVoidageInertialI64(sphericity: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_wen_yu_voidage_inertial_i64(sphericity, out, detail) }
  }

  public static func wenYuVoidageViscousRatio(sphericity: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_wen_yu_voidage_viscous_ratio(sphericity, out, detail) }
  }

  public static func wenYuVoidageViscousI64(sphericity: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_wen_yu_voidage_viscous_i64(sphericity, out, detail) }
  }

  public static func richardsonZakiExponentRatio(re: Double, wallRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_richardson_zaki_exponent_ratio(re, wallRatio, out, detail) }
  }

  public static func richardsonZakiExponentI64(re: Double, wallRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_richardson_zaki_exponent_i64(re, wallRatio, out, detail) }
  }

  public static func garsideAlDibouniExponentRatio(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_garside_al_dibouni_exponent_ratio(re, out, detail) }
  }

  public static func garsideAlDibouniExponentI64(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_garside_al_dibouni_exponent_i64(re, out, detail) }
  }

  public static func roweExponentRatio(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_rowe_exponent_ratio(re, out, detail) }
  }

  public static func roweExponentI64(re: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_rowe_exponent_i64(re, out, detail) }
  }

  public static func hinderedSettlingVelocityRatio(vTerminal: Double, voidage: Double, n: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_hindered_settling_velocity_ratio(vTerminal, voidage, n, out, detail) }
  }

  public static func hinderedSettlingVelocityI64(vTerminal: Double, voidage: Double, n: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_hindered_settling_velocity_i64(vTerminal, voidage, n, out, detail) }
  }

  public static func expandedBedVoidageRatio(velocity: Double, vTerminal: Double, n: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_expanded_bed_voidage_ratio(velocity, vTerminal, n, out, detail) }
  }

  public static func expandedBedVoidageI64(velocity: Double, vTerminal: Double, n: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_expanded_bed_voidage_i64(velocity, vTerminal, n, out, detail) }
  }

  public static func ergunPressureGradientRatio(diameter: Double, voidage: Double, velocity: Double, rhoFluid: Double, mu: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_ergun_pressure_gradient_ratio(diameter, voidage, velocity, rhoFluid, mu, out, detail) }
  }

  public static func ergunPressureGradientI64(diameter: Double, voidage: Double, velocity: Double, rhoFluid: Double, mu: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_ergun_pressure_gradient_i64(diameter, voidage, velocity, rhoFluid, mu, out, detail) }
  }

  public static func ktaPressureGradientRatio(diameter: Double, voidage: Double, velocity: Double, rhoFluid: Double, mu: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_kta_pressure_gradient_ratio(diameter, voidage, velocity, rhoFluid, mu, out, detail) }
  }

  public static func ktaPressureGradientI64(diameter: Double, voidage: Double, velocity: Double, rhoFluid: Double, mu: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_kta_pressure_gradient_i64(diameter, voidage, velocity, rhoFluid, mu, out, detail) }
  }

  public static func kozenyCarmanPressureGradientRatio(diameter: Double, voidage: Double, velocity: Double, rhoFluid: Double, mu: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_kozeny_carman_pressure_gradient_ratio(diameter, voidage, velocity, rhoFluid, mu, out, detail) }
  }

  public static func kozenyCarmanPressureGradientI64(diameter: Double, voidage: Double, velocity: Double, rhoFluid: Double, mu: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_kozeny_carman_pressure_gradient_i64(diameter, voidage, velocity, rhoFluid, mu, out, detail) }
  }

  public static func ergunSuperficialVelocityRatio(diameter: Double, voidage: Double, gradient: Double, rhoFluid: Double, mu: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_ergun_superficial_velocity_ratio(diameter, voidage, gradient, rhoFluid, mu, out, detail) }
  }

  public static func ergunSuperficialVelocityI64(diameter: Double, voidage: Double, gradient: Double, rhoFluid: Double, mu: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_ergun_superficial_velocity_i64(diameter, voidage, gradient, rhoFluid, mu, out, detail) }
  }

  public static func stokesRelaxationTimeRatio(diameter: Double, rhoParticle: Double, mu: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_stokes_relaxation_time_ratio(diameter, rhoParticle, mu, out, detail) }
  }

  public static func stokesRelaxationTimeI64(diameter: Double, rhoParticle: Double, mu: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_stokes_relaxation_time_i64(diameter, rhoParticle, mu, out, detail) }
  }

  public static func stokesTransientVelocityRatio(time: Double, tau: Double, v0: Double, vTerminal: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_stokes_transient_velocity_ratio(time, tau, v0, vTerminal, out, detail) }
  }

  public static func stokesTransientVelocityI64(time: Double, tau: Double, v0: Double, vTerminal: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_stokes_transient_velocity_i64(time, tau, v0, vTerminal, out, detail) }
  }

  public static func stokesTransientDistanceRatio(time: Double, tau: Double, v0: Double, vTerminal: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_stokes_transient_distance_ratio(time, tau, v0, vTerminal, out, detail) }
  }

  public static func stokesTransientDistanceI64(time: Double, tau: Double, v0: Double, vTerminal: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_stokes_transient_distance_i64(time, tau, v0, vTerminal, out, detail) }
  }

  public static func stokesTerminalVelocityRatio(diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_stokes_terminal_velocity_ratio(diameter, rhoParticle, rhoFluid, mu, g, out, detail) }
  }

  public static func stokesTerminalVelocityI64(diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_stokes_terminal_velocity_i64(diameter, rhoParticle, rhoFluid, mu, g, out, detail) }
  }

  public static func fluidizedBedPressureDropRatio(height: Double, voidage: Double, rhoParticle: Double, rhoFluid: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_fluidized_bed_pressure_drop_ratio(height, voidage, rhoParticle, rhoFluid, g, out, detail) }
  }

  public static func fluidizedBedPressureDropI64(height: Double, voidage: Double, rhoParticle: Double, rhoFluid: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_fluidized_bed_pressure_drop_i64(height, voidage, rhoParticle, rhoFluid, g, out, detail) }
  }

  public static func bedHeightAtVoidageRatio(height0: Double, voidage0: Double, voidage: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_bed_height_at_voidage_ratio(height0, voidage0, voidage, out, detail) }
  }

  public static func bedHeightAtVoidageI64(height0: Double, voidage0: Double, voidage: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_bed_height_at_voidage_i64(height0, voidage0, voidage, out, detail) }
  }

  public static func richardsonMinimumFluidizationReynoldsRatio(ar: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_richardson_minimum_fluidization_reynolds_ratio(ar, out, detail) }
  }

  public static func richardsonMinimumFluidizationReynoldsI64(ar: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_richardson_minimum_fluidization_reynolds_i64(ar, out, detail) }
  }

  public static func saxenaVogelMinimumFluidizationReynoldsRatio(ar: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_ratio(ar, out, detail) }
  }

  public static func saxenaVogelMinimumFluidizationReynoldsI64(ar: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_i64(ar, out, detail) }
  }

  public static func babuMinimumFluidizationReynoldsRatio(ar: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_babu_minimum_fluidization_reynolds_ratio(ar, out, detail) }
  }

  public static func babuMinimumFluidizationReynoldsI64(ar: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_babu_minimum_fluidization_reynolds_i64(ar, out, detail) }
  }

  public static func thonglimpMinimumFluidizationReynoldsRatio(ar: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_ratio(ar, out, detail) }
  }

  public static func thonglimpMinimumFluidizationReynoldsI64(ar: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_i64(ar, out, detail) }
  }

  public static func francisWallFactorRatio(wallRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_francis_wall_factor_ratio(wallRatio, out, detail) }
  }

  public static func francisWallFactorI64(wallRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_francis_wall_factor_i64(wallRatio, out, detail) }
  }

  public static func habermanSayreWallFactorRatio(wallRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_haberman_sayre_wall_factor_ratio(wallRatio, out, detail) }
  }

  public static func habermanSayreWallFactorI64(wallRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_haberman_sayre_wall_factor_i64(wallRatio, out, detail) }
  }

  public static func munroeWallFactorRatio(wallRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_munroe_wall_factor_ratio(wallRatio, out, detail) }
  }

  public static func munroeWallFactorI64(wallRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_munroe_wall_factor_i64(wallRatio, out, detail) }
  }

  public static func diFeliceWallFactorRatio(re: Double, wallRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_di_felice_wall_factor_ratio(re, wallRatio, out, detail) }
  }

  public static func diFeliceWallFactorI64(re: Double, wallRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_di_felice_wall_factor_i64(re, wallRatio, out, detail) }
  }

  public static func dimensionlessDiameterRatio(diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_dimensionless_diameter_ratio(diameter, rhoParticle, rhoFluid, mu, g, out, detail) }
  }

  public static func dimensionlessDiameterI64(diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_dimensionless_diameter_i64(diameter, rhoParticle, rhoFluid, mu, g, out, detail) }
  }

  public static func dimensionlessVelocityRatio(velocity: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_dimensionless_velocity_ratio(velocity, rhoParticle, rhoFluid, mu, g, out, detail) }
  }

  public static func dimensionlessVelocityI64(velocity: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_dimensionless_velocity_i64(velocity, rhoParticle, rhoFluid, mu, g, out, detail) }
  }

  public static func stokesNumberRatio(velocity: Double, diameter: Double, rhoParticle: Double, mu: Double, length: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_stokes_number_ratio(velocity, diameter, rhoParticle, mu, length, out, detail) }
  }

  public static func stokesNumberI64(velocity: Double, diameter: Double, rhoParticle: Double, mu: Double, length: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_stokes_number_i64(velocity, diameter, rhoParticle, mu, length, out, detail) }
  }

  public static func fergusonChurchDimensionlessVelocityRatio(dStar: Double, c1: Double, c2: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_ferguson_church_dimensionless_velocity_ratio(dStar, c1, c2, out, detail) }
  }

  public static func fergusonChurchDimensionlessVelocityI64(dStar: Double, c1: Double, c2: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_ferguson_church_dimensionless_velocity_i64(dStar, c1, c2, out, detail) }
  }

  public static func hadamardRybczynskiFactorRatio(viscosityRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_hadamard_rybczynski_factor_ratio(viscosityRatio, out, detail) }
  }

  public static func hadamardRybczynskiFactorI64(viscosityRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_hadamard_rybczynski_factor_i64(viscosityRatio, out, detail) }
  }

  public static func hadamardRybczynskiDragCoefficientRatio(re: Double, viscosityRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_hadamard_rybczynski_drag_coefficient_ratio(re, viscosityRatio, out, detail) }
  }

  public static func hadamardRybczynskiDragCoefficientI64(re: Double, viscosityRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_hadamard_rybczynski_drag_coefficient_i64(re, viscosityRatio, out, detail) }
  }

  public static func hadamardRybczynskiTerminalVelocityRatio(diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, muParticle: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_hadamard_rybczynski_terminal_velocity_ratio(diameter, rhoParticle, rhoFluid, mu, muParticle, g, out, detail) }
  }

  public static func hadamardRybczynskiTerminalVelocityI64(diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, muParticle: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_hadamard_rybczynski_terminal_velocity_i64(diameter, rhoParticle, rhoFluid, mu, muParticle, g, out, detail) }
  }

  public static func holzerSommerfeldDragCoefficientRatio(re: Double, sphericity: Double, crosswiseSphericity: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_holzer_sommerfeld_drag_coefficient_ratio(re, sphericity, crosswiseSphericity, out, detail) }
  }

  public static func holzerSommerfeldDragCoefficientI64(re: Double, sphericity: Double, crosswiseSphericity: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_holzer_sommerfeld_drag_coefficient_i64(re, sphericity, crosswiseSphericity, out, detail) }
  }

  public static func tranCongDragCoefficientRatio(re: Double, diameterRatio: Double, circularity: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_tran_cong_drag_coefficient_ratio(re, diameterRatio, circularity, out, detail) }
  }

  public static func tranCongDragCoefficientI64(re: Double, diameterRatio: Double, circularity: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_tran_cong_drag_coefficient_i64(re, diameterRatio, circularity, out, detail) }
  }

  public static func powerLawParticleReynoldsNumberRatio(velocity: Double, diameter: Double, rhoFluid: Double, consistency: Double, flowIndex: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_power_law_particle_reynolds_number_ratio(velocity, diameter, rhoFluid, consistency, flowIndex, out, detail) }
  }

  public static func powerLawParticleReynoldsNumberI64(velocity: Double, diameter: Double, rhoFluid: Double, consistency: Double, flowIndex: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_power_law_particle_reynolds_number_i64(velocity, diameter, rhoFluid, consistency, flowIndex, out, detail) }
  }

  public static func powerLawDragCoefficientAmuRatio(re: Double, flowIndex: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_power_law_drag_coefficient_amu_ratio(re, flowIndex, out, detail) }
  }

  public static func powerLawDragCoefficientAmuI64(re: Double, flowIndex: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_power_law_drag_coefficient_amu_i64(re, flowIndex, out, detail) }
  }

  public static func powerLawDragCoefficientKmyRatio(re: Double, flowIndex: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_power_law_drag_coefficient_kmy_ratio(re, flowIndex, out, detail) }
  }

  public static func powerLawDragCoefficientKmyI64(re: Double, flowIndex: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_power_law_drag_coefficient_kmy_i64(re, flowIndex, out, detail) }
  }

  public static func powerLawTerminalVelocityAmuRatio(diameter: Double, rhoParticle: Double, rhoFluid: Double, consistency: Double, flowIndex: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_power_law_terminal_velocity_amu_ratio(diameter, rhoParticle, rhoFluid, consistency, flowIndex, g, out, detail) }
  }

  public static func powerLawTerminalVelocityAmuI64(diameter: Double, rhoParticle: Double, rhoFluid: Double, consistency: Double, flowIndex: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_power_law_terminal_velocity_amu_i64(diameter, rhoParticle, rhoFluid, consistency, flowIndex, g, out, detail) }
  }

  public static func powerLawTerminalVelocityKmyRatio(diameter: Double, rhoParticle: Double, rhoFluid: Double, consistency: Double, flowIndex: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_power_law_terminal_velocity_kmy_ratio(diameter, rhoParticle, rhoFluid, consistency, flowIndex, g, out, detail) }
  }

  public static func powerLawTerminalVelocityKmyI64(diameter: Double, rhoParticle: Double, rhoFluid: Double, consistency: Double, flowIndex: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_power_law_terminal_velocity_kmy_i64(diameter, rhoParticle, rhoFluid, consistency, flowIndex, g, out, detail) }
  }

  public static func gravityYieldNumberRatio(yieldStress: Double, diameter: Double, rhoParticle: Double, rhoFluid: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_gravity_yield_number_ratio(yieldStress, diameter, rhoParticle, rhoFluid, g, out, detail) }
  }

  public static func gravityYieldNumberI64(yieldStress: Double, diameter: Double, rhoParticle: Double, rhoFluid: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_gravity_yield_number_i64(yieldStress, diameter, rhoParticle, rhoFluid, g, out, detail) }
  }

  public static func eotvosNumberRatio(diameter: Double, rhoParticle: Double, rhoFluid: Double, surfaceTension: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_eotvos_number_ratio(diameter, rhoParticle, rhoFluid, surfaceTension, g, out, detail) }
  }

  public static func eotvosNumberI64(diameter: Double, rhoParticle: Double, rhoFluid: Double, surfaceTension: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_eotvos_number_i64(diameter, rhoParticle, rhoFluid, surfaceTension, g, out, detail) }
  }

  public static func mortonNumberRatio(rhoParticle: Double, rhoFluid: Double, mu: Double, surfaceTension: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_morton_number_ratio(rhoParticle, rhoFluid, mu, surfaceTension, g, out, detail) }
  }

  public static func mortonNumberI64(rhoParticle: Double, rhoFluid: Double, mu: Double, surfaceTension: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_morton_number_i64(rhoParticle, rhoFluid, mu, surfaceTension, g, out, detail) }
  }

  public static func mendelsonBubbleVelocityRatio(diameter: Double, rhoFluid: Double, surfaceTension: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_mendelson_bubble_velocity_ratio(diameter, rhoFluid, surfaceTension, g, out, detail) }
  }

  public static func mendelsonBubbleVelocityI64(diameter: Double, rhoFluid: Double, surfaceTension: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_mendelson_bubble_velocity_i64(diameter, rhoFluid, surfaceTension, g, out, detail) }
  }

  public static func daviesTaylorBubbleVelocityRatio(curvatureRadius: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_davies_taylor_bubble_velocity_ratio(curvatureRadius, g, out, detail) }
  }

  public static func daviesTaylorBubbleVelocityI64(curvatureRadius: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_davies_taylor_bubble_velocity_i64(curvatureRadius, g, out, detail) }
  }

  public static func bubbleDragCoefficientTomiyamaCleanRatio(re: Double, eotvos: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_ratio(re, eotvos, out, detail) }
  }

  public static func bubbleDragCoefficientTomiyamaCleanI64(re: Double, eotvos: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_i64(re, eotvos, out, detail) }
  }

  public static func bubbleDragCoefficientTomiyamaContaminatedRatio(re: Double, eotvos: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_ratio(re, eotvos, out, detail) }
  }

  public static func bubbleDragCoefficientTomiyamaContaminatedI64(re: Double, eotvos: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_i64(re, eotvos, out, detail) }
  }

  public static func distortedDragCoefficientIshiiZuberRatio(eotvos: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_ratio(eotvos, out, detail) }
  }

  public static func distortedDragCoefficientIshiiZuberI64(eotvos: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_i64(eotvos, out, detail) }
  }

  public static func graceTerminalVelocityRatio(diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, surfaceTension: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_grace_terminal_velocity_ratio(diameter, rhoParticle, rhoFluid, mu, surfaceTension, g, out, detail) }
  }

  public static func graceTerminalVelocityI64(diameter: Double, rhoParticle: Double, rhoFluid: Double, mu: Double, surfaceTension: Double, g: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_grace_terminal_velocity_i64(diameter, rhoParticle, rhoFluid, mu, surfaceTension, g, out, detail) }
  }

  public static func randomBedVoidageJescharRatio(diameterRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_random_bed_voidage_jeschar_ratio(diameterRatio, out, detail) }
  }

  public static func randomBedVoidageJescharI64(diameterRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_random_bed_voidage_jeschar_i64(diameterRatio, out, detail) }
  }

  public static func randomBedVoidageDixonRatio(diameterRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_random_bed_voidage_dixon_ratio(diameterRatio, out, detail) }
  }

  public static func randomBedVoidageDixonI64(diameterRatio: Double) throws -> Double {
    return try invoke(Double(0)) { out, detail in rm_fluidparticles_random_bed_voidage_dixon_i64(diameterRatio, out, detail) }
  }
}
