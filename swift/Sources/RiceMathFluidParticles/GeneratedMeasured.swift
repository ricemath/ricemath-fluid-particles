// DO NOT EDIT. Written by python3 -I tools/gen_swift.py from the C headers.
// Swift wrappers of the C functions of the measured group.

import CRiceMathFluidParticles

extension FluidParticles {
  public static func particleReynoldsNumber(velocity: Measured<Double>, diameter: Measured<Double>, rhoFluid: Measured<Double>, mu: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_particle_reynolds_number_u(cMeasured(velocity), cMeasured(diameter), cMeasured(rhoFluid), cMeasured(mu), out, detail)
    }
    return makeResult(raw)
  }

  public static func particleReynoldsNumber(velocity: Measured<Float>, diameter: Measured<Float>, rhoFluid: Measured<Float>, mu: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_particle_reynolds_number_f32_u(cMeasured(velocity), cMeasured(diameter), cMeasured(rhoFluid), cMeasured(mu), out, detail)
    }
    return makeResult(raw)
  }

  public static func packedBedReynoldsNumber(velocity: Measured<Double>, diameter: Measured<Double>, rhoFluid: Measured<Double>, mu: Measured<Double>, voidage: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_packed_bed_reynolds_number_u(cMeasured(velocity), cMeasured(diameter), cMeasured(rhoFluid), cMeasured(mu), cMeasured(voidage), out, detail)
    }
    return makeResult(raw)
  }

  public static func packedBedReynoldsNumber(velocity: Measured<Float>, diameter: Measured<Float>, rhoFluid: Measured<Float>, mu: Measured<Float>, voidage: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_packed_bed_reynolds_number_f32_u(cMeasured(velocity), cMeasured(diameter), cMeasured(rhoFluid), cMeasured(mu), cMeasured(voidage), out, detail)
    }
    return makeResult(raw)
  }

  public static func archimedesNumber(diameter: Measured<Double>, rhoParticle: Measured<Double>, rhoFluid: Measured<Double>, mu: Measured<Double>, g: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_archimedes_number_u(cMeasured(diameter), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(mu), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func archimedesNumber(diameter: Measured<Float>, rhoParticle: Measured<Float>, rhoFluid: Measured<Float>, mu: Measured<Float>, g: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_archimedes_number_f32_u(cMeasured(diameter), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(mu), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func stokesDragCoefficient(re: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_stokes_drag_coefficient_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func stokesDragCoefficient(re: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_stokes_drag_coefficient_f32_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func oseenDragCoefficient(re: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_oseen_drag_coefficient_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func oseenDragCoefficient(re: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_oseen_drag_coefficient_f32_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func schillerNaumannDragCoefficient(re: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_schiller_naumann_drag_coefficient_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func schillerNaumannDragCoefficient(re: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_schiller_naumann_drag_coefficient_f32_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func cliftGauvinDragCoefficient(re: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_clift_gauvin_drag_coefficient_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func cliftGauvinDragCoefficient(re: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_clift_gauvin_drag_coefficient_f32_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func haiderLevenspielDragCoefficient(re: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_haider_levenspiel_drag_coefficient_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func haiderLevenspielDragCoefficient(re: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_haider_levenspiel_drag_coefficient_f32_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func morrisonDragCoefficient(re: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_morrison_drag_coefficient_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func morrisonDragCoefficient(re: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_morrison_drag_coefficient_f32_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func almedeijDragCoefficient(re: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_almedeij_drag_coefficient_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func almedeijDragCoefficient(re: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_almedeij_drag_coefficient_f32_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func ceylanDragCoefficient(re: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_ceylan_drag_coefficient_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func ceylanDragCoefficient(re: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_ceylan_drag_coefficient_f32_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func chengDragCoefficient(re: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_cheng_drag_coefficient_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func chengDragCoefficient(re: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_cheng_drag_coefficient_f32_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func khanRichardsonDragCoefficient(re: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_khan_richardson_drag_coefficient_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func khanRichardsonDragCoefficient(re: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_khan_richardson_drag_coefficient_f32_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func swameeOjhaDragCoefficient(re: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_swamee_ojha_drag_coefficient_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func swameeOjhaDragCoefficient(re: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_swamee_ojha_drag_coefficient_f32_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func rouseDragCoefficient(re: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_rouse_drag_coefficient_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func rouseDragCoefficient(re: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_rouse_drag_coefficient_f32_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func engelundHansenDragCoefficient(re: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_engelund_hansen_drag_coefficient_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func engelundHansenDragCoefficient(re: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_engelund_hansen_drag_coefficient_f32_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func grafDragCoefficient(re: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_graf_drag_coefficient_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func grafDragCoefficient(re: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_graf_drag_coefficient_f32_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func mikhailovFreireDragCoefficient(re: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_mikhailov_freire_drag_coefficient_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func mikhailovFreireDragCoefficient(re: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_mikhailov_freire_drag_coefficient_f32_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func haiderLevenspielShapeDragCoefficient(re: Measured<Double>, sphericity: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_u(cMeasured(re), cMeasured(sphericity), out, detail)
    }
    return makeResult(raw)
  }

  public static func haiderLevenspielShapeDragCoefficient(re: Measured<Float>, sphericity: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_f32_u(cMeasured(re), cMeasured(sphericity), out, detail)
    }
    return makeResult(raw)
  }

  public static func ganserDragCoefficient(re: Measured<Double>, sphericity: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_ganser_drag_coefficient_u(cMeasured(re), cMeasured(sphericity), out, detail)
    }
    return makeResult(raw)
  }

  public static func ganserDragCoefficient(re: Measured<Float>, sphericity: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_ganser_drag_coefficient_f32_u(cMeasured(re), cMeasured(sphericity), out, detail)
    }
    return makeResult(raw)
  }

  public static func ergunMinimumFluidizationReynolds(ar: Measured<Double>, voidage: Measured<Double>, sphericity: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_ergun_minimum_fluidization_reynolds_u(cMeasured(ar), cMeasured(voidage), cMeasured(sphericity), out, detail)
    }
    return makeResult(raw)
  }

  public static func ergunMinimumFluidizationReynolds(ar: Measured<Float>, voidage: Measured<Float>, sphericity: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_ergun_minimum_fluidization_reynolds_f32_u(cMeasured(ar), cMeasured(voidage), cMeasured(sphericity), out, detail)
    }
    return makeResult(raw)
  }

  public static func wenYuMinimumFluidizationReynolds(ar: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_u(cMeasured(ar), out, detail)
    }
    return makeResult(raw)
  }

  public static func wenYuMinimumFluidizationReynolds(ar: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_f32_u(cMeasured(ar), out, detail)
    }
    return makeResult(raw)
  }

  public static func chitesterMinimumFluidizationReynolds(ar: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_chitester_minimum_fluidization_reynolds_u(cMeasured(ar), out, detail)
    }
    return makeResult(raw)
  }

  public static func chitesterMinimumFluidizationReynolds(ar: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_chitester_minimum_fluidization_reynolds_f32_u(cMeasured(ar), out, detail)
    }
    return makeResult(raw)
  }

  public static func graceMinimumFluidizationReynolds(ar: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_grace_minimum_fluidization_reynolds_u(cMeasured(ar), out, detail)
    }
    return makeResult(raw)
  }

  public static func graceMinimumFluidizationReynolds(ar: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_grace_minimum_fluidization_reynolds_f32_u(cMeasured(ar), out, detail)
    }
    return makeResult(raw)
  }

  public static func wenYuVoidageInertial(sphericity: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_wen_yu_voidage_inertial_u(cMeasured(sphericity), out, detail)
    }
    return makeResult(raw)
  }

  public static func wenYuVoidageInertial(sphericity: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_wen_yu_voidage_inertial_f32_u(cMeasured(sphericity), out, detail)
    }
    return makeResult(raw)
  }

  public static func wenYuVoidageViscous(sphericity: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_wen_yu_voidage_viscous_u(cMeasured(sphericity), out, detail)
    }
    return makeResult(raw)
  }

  public static func wenYuVoidageViscous(sphericity: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_wen_yu_voidage_viscous_f32_u(cMeasured(sphericity), out, detail)
    }
    return makeResult(raw)
  }

  public static func richardsonZakiExponent(re: Measured<Double>, wallRatio: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_richardson_zaki_exponent_u(cMeasured(re), cMeasured(wallRatio), out, detail)
    }
    return makeResult(raw)
  }

  public static func richardsonZakiExponent(re: Measured<Float>, wallRatio: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_richardson_zaki_exponent_f32_u(cMeasured(re), cMeasured(wallRatio), out, detail)
    }
    return makeResult(raw)
  }

  public static func garsideAlDibouniExponent(re: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_garside_al_dibouni_exponent_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func garsideAlDibouniExponent(re: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_garside_al_dibouni_exponent_f32_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func roweExponent(re: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_rowe_exponent_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func roweExponent(re: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_rowe_exponent_f32_u(cMeasured(re), out, detail)
    }
    return makeResult(raw)
  }

  public static func hinderedSettlingVelocity(vTerminal: Measured<Double>, voidage: Measured<Double>, n: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_hindered_settling_velocity_u(cMeasured(vTerminal), cMeasured(voidage), cMeasured(n), out, detail)
    }
    return makeResult(raw)
  }

  public static func hinderedSettlingVelocity(vTerminal: Measured<Float>, voidage: Measured<Float>, n: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_hindered_settling_velocity_f32_u(cMeasured(vTerminal), cMeasured(voidage), cMeasured(n), out, detail)
    }
    return makeResult(raw)
  }

  public static func expandedBedVoidage(velocity: Measured<Double>, vTerminal: Measured<Double>, n: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_expanded_bed_voidage_u(cMeasured(velocity), cMeasured(vTerminal), cMeasured(n), out, detail)
    }
    return makeResult(raw)
  }

  public static func expandedBedVoidage(velocity: Measured<Float>, vTerminal: Measured<Float>, n: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_expanded_bed_voidage_f32_u(cMeasured(velocity), cMeasured(vTerminal), cMeasured(n), out, detail)
    }
    return makeResult(raw)
  }

  public static func ergunPressureGradient(diameter: Measured<Double>, voidage: Measured<Double>, velocity: Measured<Double>, rhoFluid: Measured<Double>, mu: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_ergun_pressure_gradient_u(cMeasured(diameter), cMeasured(voidage), cMeasured(velocity), cMeasured(rhoFluid), cMeasured(mu), out, detail)
    }
    return makeResult(raw)
  }

  public static func ergunPressureGradient(diameter: Measured<Float>, voidage: Measured<Float>, velocity: Measured<Float>, rhoFluid: Measured<Float>, mu: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_ergun_pressure_gradient_f32_u(cMeasured(diameter), cMeasured(voidage), cMeasured(velocity), cMeasured(rhoFluid), cMeasured(mu), out, detail)
    }
    return makeResult(raw)
  }

  public static func ktaPressureGradient(diameter: Measured<Double>, voidage: Measured<Double>, velocity: Measured<Double>, rhoFluid: Measured<Double>, mu: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_kta_pressure_gradient_u(cMeasured(diameter), cMeasured(voidage), cMeasured(velocity), cMeasured(rhoFluid), cMeasured(mu), out, detail)
    }
    return makeResult(raw)
  }

  public static func ktaPressureGradient(diameter: Measured<Float>, voidage: Measured<Float>, velocity: Measured<Float>, rhoFluid: Measured<Float>, mu: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_kta_pressure_gradient_f32_u(cMeasured(diameter), cMeasured(voidage), cMeasured(velocity), cMeasured(rhoFluid), cMeasured(mu), out, detail)
    }
    return makeResult(raw)
  }

  public static func kozenyCarmanPressureGradient(diameter: Measured<Double>, voidage: Measured<Double>, velocity: Measured<Double>, rhoFluid: Measured<Double>, mu: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_kozeny_carman_pressure_gradient_u(cMeasured(diameter), cMeasured(voidage), cMeasured(velocity), cMeasured(rhoFluid), cMeasured(mu), out, detail)
    }
    return makeResult(raw)
  }

  public static func kozenyCarmanPressureGradient(diameter: Measured<Float>, voidage: Measured<Float>, velocity: Measured<Float>, rhoFluid: Measured<Float>, mu: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_kozeny_carman_pressure_gradient_f32_u(cMeasured(diameter), cMeasured(voidage), cMeasured(velocity), cMeasured(rhoFluid), cMeasured(mu), out, detail)
    }
    return makeResult(raw)
  }

  public static func ergunSuperficialVelocity(diameter: Measured<Double>, voidage: Measured<Double>, gradient: Measured<Double>, rhoFluid: Measured<Double>, mu: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_ergun_superficial_velocity_u(cMeasured(diameter), cMeasured(voidage), cMeasured(gradient), cMeasured(rhoFluid), cMeasured(mu), out, detail)
    }
    return makeResult(raw)
  }

  public static func ergunSuperficialVelocity(diameter: Measured<Float>, voidage: Measured<Float>, gradient: Measured<Float>, rhoFluid: Measured<Float>, mu: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_ergun_superficial_velocity_f32_u(cMeasured(diameter), cMeasured(voidage), cMeasured(gradient), cMeasured(rhoFluid), cMeasured(mu), out, detail)
    }
    return makeResult(raw)
  }

  public static func stokesRelaxationTime(diameter: Measured<Double>, rhoParticle: Measured<Double>, mu: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_stokes_relaxation_time_u(cMeasured(diameter), cMeasured(rhoParticle), cMeasured(mu), out, detail)
    }
    return makeResult(raw)
  }

  public static func stokesRelaxationTime(diameter: Measured<Float>, rhoParticle: Measured<Float>, mu: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_stokes_relaxation_time_f32_u(cMeasured(diameter), cMeasured(rhoParticle), cMeasured(mu), out, detail)
    }
    return makeResult(raw)
  }

  public static func stokesTransientVelocity(time: Measured<Double>, tau: Measured<Double>, v0: Measured<Double>, vTerminal: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_stokes_transient_velocity_u(cMeasured(time), cMeasured(tau), cMeasured(v0), cMeasured(vTerminal), out, detail)
    }
    return makeResult(raw)
  }

  public static func stokesTransientVelocity(time: Measured<Float>, tau: Measured<Float>, v0: Measured<Float>, vTerminal: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_stokes_transient_velocity_f32_u(cMeasured(time), cMeasured(tau), cMeasured(v0), cMeasured(vTerminal), out, detail)
    }
    return makeResult(raw)
  }

  public static func stokesTransientDistance(time: Measured<Double>, tau: Measured<Double>, v0: Measured<Double>, vTerminal: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_stokes_transient_distance_u(cMeasured(time), cMeasured(tau), cMeasured(v0), cMeasured(vTerminal), out, detail)
    }
    return makeResult(raw)
  }

  public static func stokesTransientDistance(time: Measured<Float>, tau: Measured<Float>, v0: Measured<Float>, vTerminal: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_stokes_transient_distance_f32_u(cMeasured(time), cMeasured(tau), cMeasured(v0), cMeasured(vTerminal), out, detail)
    }
    return makeResult(raw)
  }

  public static func stokesTerminalVelocity(diameter: Measured<Double>, rhoParticle: Measured<Double>, rhoFluid: Measured<Double>, mu: Measured<Double>, g: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_stokes_terminal_velocity_u(cMeasured(diameter), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(mu), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func stokesTerminalVelocity(diameter: Measured<Float>, rhoParticle: Measured<Float>, rhoFluid: Measured<Float>, mu: Measured<Float>, g: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_stokes_terminal_velocity_f32_u(cMeasured(diameter), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(mu), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func fluidizedBedPressureDrop(height: Measured<Double>, voidage: Measured<Double>, rhoParticle: Measured<Double>, rhoFluid: Measured<Double>, g: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_fluidized_bed_pressure_drop_u(cMeasured(height), cMeasured(voidage), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func fluidizedBedPressureDrop(height: Measured<Float>, voidage: Measured<Float>, rhoParticle: Measured<Float>, rhoFluid: Measured<Float>, g: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_fluidized_bed_pressure_drop_f32_u(cMeasured(height), cMeasured(voidage), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func bedHeightAtVoidage(height0: Measured<Double>, voidage0: Measured<Double>, voidage: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_bed_height_at_voidage_u(cMeasured(height0), cMeasured(voidage0), cMeasured(voidage), out, detail)
    }
    return makeResult(raw)
  }

  public static func bedHeightAtVoidage(height0: Measured<Float>, voidage0: Measured<Float>, voidage: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_bed_height_at_voidage_f32_u(cMeasured(height0), cMeasured(voidage0), cMeasured(voidage), out, detail)
    }
    return makeResult(raw)
  }

  public static func richardsonMinimumFluidizationReynolds(ar: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_richardson_minimum_fluidization_reynolds_u(cMeasured(ar), out, detail)
    }
    return makeResult(raw)
  }

  public static func richardsonMinimumFluidizationReynolds(ar: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_richardson_minimum_fluidization_reynolds_f32_u(cMeasured(ar), out, detail)
    }
    return makeResult(raw)
  }

  public static func saxenaVogelMinimumFluidizationReynolds(ar: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_u(cMeasured(ar), out, detail)
    }
    return makeResult(raw)
  }

  public static func saxenaVogelMinimumFluidizationReynolds(ar: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_f32_u(cMeasured(ar), out, detail)
    }
    return makeResult(raw)
  }

  public static func babuMinimumFluidizationReynolds(ar: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_babu_minimum_fluidization_reynolds_u(cMeasured(ar), out, detail)
    }
    return makeResult(raw)
  }

  public static func babuMinimumFluidizationReynolds(ar: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_babu_minimum_fluidization_reynolds_f32_u(cMeasured(ar), out, detail)
    }
    return makeResult(raw)
  }

  public static func thonglimpMinimumFluidizationReynolds(ar: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_u(cMeasured(ar), out, detail)
    }
    return makeResult(raw)
  }

  public static func thonglimpMinimumFluidizationReynolds(ar: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_f32_u(cMeasured(ar), out, detail)
    }
    return makeResult(raw)
  }

  public static func francisWallFactor(wallRatio: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_francis_wall_factor_u(cMeasured(wallRatio), out, detail)
    }
    return makeResult(raw)
  }

  public static func francisWallFactor(wallRatio: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_francis_wall_factor_f32_u(cMeasured(wallRatio), out, detail)
    }
    return makeResult(raw)
  }

  public static func habermanSayreWallFactor(wallRatio: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_haberman_sayre_wall_factor_u(cMeasured(wallRatio), out, detail)
    }
    return makeResult(raw)
  }

  public static func habermanSayreWallFactor(wallRatio: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_haberman_sayre_wall_factor_f32_u(cMeasured(wallRatio), out, detail)
    }
    return makeResult(raw)
  }

  public static func munroeWallFactor(wallRatio: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_munroe_wall_factor_u(cMeasured(wallRatio), out, detail)
    }
    return makeResult(raw)
  }

  public static func munroeWallFactor(wallRatio: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_munroe_wall_factor_f32_u(cMeasured(wallRatio), out, detail)
    }
    return makeResult(raw)
  }

  public static func diFeliceWallFactor(re: Measured<Double>, wallRatio: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_di_felice_wall_factor_u(cMeasured(re), cMeasured(wallRatio), out, detail)
    }
    return makeResult(raw)
  }

  public static func diFeliceWallFactor(re: Measured<Float>, wallRatio: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_di_felice_wall_factor_f32_u(cMeasured(re), cMeasured(wallRatio), out, detail)
    }
    return makeResult(raw)
  }

  public static func dimensionlessDiameter(diameter: Measured<Double>, rhoParticle: Measured<Double>, rhoFluid: Measured<Double>, mu: Measured<Double>, g: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_dimensionless_diameter_u(cMeasured(diameter), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(mu), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func dimensionlessDiameter(diameter: Measured<Float>, rhoParticle: Measured<Float>, rhoFluid: Measured<Float>, mu: Measured<Float>, g: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_dimensionless_diameter_f32_u(cMeasured(diameter), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(mu), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func dimensionlessVelocity(velocity: Measured<Double>, rhoParticle: Measured<Double>, rhoFluid: Measured<Double>, mu: Measured<Double>, g: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_dimensionless_velocity_u(cMeasured(velocity), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(mu), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func dimensionlessVelocity(velocity: Measured<Float>, rhoParticle: Measured<Float>, rhoFluid: Measured<Float>, mu: Measured<Float>, g: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_dimensionless_velocity_f32_u(cMeasured(velocity), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(mu), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func stokesNumber(velocity: Measured<Double>, diameter: Measured<Double>, rhoParticle: Measured<Double>, mu: Measured<Double>, length: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_stokes_number_u(cMeasured(velocity), cMeasured(diameter), cMeasured(rhoParticle), cMeasured(mu), cMeasured(length), out, detail)
    }
    return makeResult(raw)
  }

  public static func stokesNumber(velocity: Measured<Float>, diameter: Measured<Float>, rhoParticle: Measured<Float>, mu: Measured<Float>, length: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_stokes_number_f32_u(cMeasured(velocity), cMeasured(diameter), cMeasured(rhoParticle), cMeasured(mu), cMeasured(length), out, detail)
    }
    return makeResult(raw)
  }

  public static func fergusonChurchDimensionlessVelocity(dStar: Measured<Double>, c1: Measured<Double>, c2: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_ferguson_church_dimensionless_velocity_u(cMeasured(dStar), cMeasured(c1), cMeasured(c2), out, detail)
    }
    return makeResult(raw)
  }

  public static func fergusonChurchDimensionlessVelocity(dStar: Measured<Float>, c1: Measured<Float>, c2: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_ferguson_church_dimensionless_velocity_f32_u(cMeasured(dStar), cMeasured(c1), cMeasured(c2), out, detail)
    }
    return makeResult(raw)
  }

  public static func hadamardRybczynskiFactor(viscosityRatio: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_hadamard_rybczynski_factor_u(cMeasured(viscosityRatio), out, detail)
    }
    return makeResult(raw)
  }

  public static func hadamardRybczynskiFactor(viscosityRatio: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_hadamard_rybczynski_factor_f32_u(cMeasured(viscosityRatio), out, detail)
    }
    return makeResult(raw)
  }

  public static func hadamardRybczynskiDragCoefficient(re: Measured<Double>, viscosityRatio: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_hadamard_rybczynski_drag_coefficient_u(cMeasured(re), cMeasured(viscosityRatio), out, detail)
    }
    return makeResult(raw)
  }

  public static func hadamardRybczynskiDragCoefficient(re: Measured<Float>, viscosityRatio: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_hadamard_rybczynski_drag_coefficient_f32_u(cMeasured(re), cMeasured(viscosityRatio), out, detail)
    }
    return makeResult(raw)
  }

  public static func hadamardRybczynskiTerminalVelocity(diameter: Measured<Double>, rhoParticle: Measured<Double>, rhoFluid: Measured<Double>, mu: Measured<Double>, muParticle: Measured<Double>, g: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_hadamard_rybczynski_terminal_velocity_u(cMeasured(diameter), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(mu), cMeasured(muParticle), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func hadamardRybczynskiTerminalVelocity(diameter: Measured<Float>, rhoParticle: Measured<Float>, rhoFluid: Measured<Float>, mu: Measured<Float>, muParticle: Measured<Float>, g: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_hadamard_rybczynski_terminal_velocity_f32_u(cMeasured(diameter), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(mu), cMeasured(muParticle), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func holzerSommerfeldDragCoefficient(re: Measured<Double>, sphericity: Measured<Double>, crosswiseSphericity: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_holzer_sommerfeld_drag_coefficient_u(cMeasured(re), cMeasured(sphericity), cMeasured(crosswiseSphericity), out, detail)
    }
    return makeResult(raw)
  }

  public static func holzerSommerfeldDragCoefficient(re: Measured<Float>, sphericity: Measured<Float>, crosswiseSphericity: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_holzer_sommerfeld_drag_coefficient_f32_u(cMeasured(re), cMeasured(sphericity), cMeasured(crosswiseSphericity), out, detail)
    }
    return makeResult(raw)
  }

  public static func tranCongDragCoefficient(re: Measured<Double>, diameterRatio: Measured<Double>, circularity: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_tran_cong_drag_coefficient_u(cMeasured(re), cMeasured(diameterRatio), cMeasured(circularity), out, detail)
    }
    return makeResult(raw)
  }

  public static func tranCongDragCoefficient(re: Measured<Float>, diameterRatio: Measured<Float>, circularity: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_tran_cong_drag_coefficient_f32_u(cMeasured(re), cMeasured(diameterRatio), cMeasured(circularity), out, detail)
    }
    return makeResult(raw)
  }

  public static func powerLawParticleReynoldsNumber(velocity: Measured<Double>, diameter: Measured<Double>, rhoFluid: Measured<Double>, consistency: Measured<Double>, flowIndex: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_power_law_particle_reynolds_number_u(cMeasured(velocity), cMeasured(diameter), cMeasured(rhoFluid), cMeasured(consistency), cMeasured(flowIndex), out, detail)
    }
    return makeResult(raw)
  }

  public static func powerLawParticleReynoldsNumber(velocity: Measured<Float>, diameter: Measured<Float>, rhoFluid: Measured<Float>, consistency: Measured<Float>, flowIndex: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_power_law_particle_reynolds_number_f32_u(cMeasured(velocity), cMeasured(diameter), cMeasured(rhoFluid), cMeasured(consistency), cMeasured(flowIndex), out, detail)
    }
    return makeResult(raw)
  }

  public static func powerLawDragCoefficientAmu(re: Measured<Double>, flowIndex: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_power_law_drag_coefficient_amu_u(cMeasured(re), cMeasured(flowIndex), out, detail)
    }
    return makeResult(raw)
  }

  public static func powerLawDragCoefficientAmu(re: Measured<Float>, flowIndex: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_power_law_drag_coefficient_amu_f32_u(cMeasured(re), cMeasured(flowIndex), out, detail)
    }
    return makeResult(raw)
  }

  public static func powerLawDragCoefficientKmy(re: Measured<Double>, flowIndex: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_power_law_drag_coefficient_kmy_u(cMeasured(re), cMeasured(flowIndex), out, detail)
    }
    return makeResult(raw)
  }

  public static func powerLawDragCoefficientKmy(re: Measured<Float>, flowIndex: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_power_law_drag_coefficient_kmy_f32_u(cMeasured(re), cMeasured(flowIndex), out, detail)
    }
    return makeResult(raw)
  }

  public static func powerLawTerminalVelocityAmu(diameter: Measured<Double>, rhoParticle: Measured<Double>, rhoFluid: Measured<Double>, consistency: Measured<Double>, flowIndex: Measured<Double>, g: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_power_law_terminal_velocity_amu_u(cMeasured(diameter), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(consistency), cMeasured(flowIndex), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func powerLawTerminalVelocityAmu(diameter: Measured<Float>, rhoParticle: Measured<Float>, rhoFluid: Measured<Float>, consistency: Measured<Float>, flowIndex: Measured<Float>, g: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_power_law_terminal_velocity_amu_f32_u(cMeasured(diameter), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(consistency), cMeasured(flowIndex), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func powerLawTerminalVelocityKmy(diameter: Measured<Double>, rhoParticle: Measured<Double>, rhoFluid: Measured<Double>, consistency: Measured<Double>, flowIndex: Measured<Double>, g: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_power_law_terminal_velocity_kmy_u(cMeasured(diameter), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(consistency), cMeasured(flowIndex), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func powerLawTerminalVelocityKmy(diameter: Measured<Float>, rhoParticle: Measured<Float>, rhoFluid: Measured<Float>, consistency: Measured<Float>, flowIndex: Measured<Float>, g: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_power_law_terminal_velocity_kmy_f32_u(cMeasured(diameter), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(consistency), cMeasured(flowIndex), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func gravityYieldNumber(yieldStress: Measured<Double>, diameter: Measured<Double>, rhoParticle: Measured<Double>, rhoFluid: Measured<Double>, g: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_gravity_yield_number_u(cMeasured(yieldStress), cMeasured(diameter), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func gravityYieldNumber(yieldStress: Measured<Float>, diameter: Measured<Float>, rhoParticle: Measured<Float>, rhoFluid: Measured<Float>, g: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_gravity_yield_number_f32_u(cMeasured(yieldStress), cMeasured(diameter), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func eotvosNumber(diameter: Measured<Double>, rhoParticle: Measured<Double>, rhoFluid: Measured<Double>, surfaceTension: Measured<Double>, g: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_eotvos_number_u(cMeasured(diameter), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(surfaceTension), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func eotvosNumber(diameter: Measured<Float>, rhoParticle: Measured<Float>, rhoFluid: Measured<Float>, surfaceTension: Measured<Float>, g: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_eotvos_number_f32_u(cMeasured(diameter), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(surfaceTension), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func mortonNumber(rhoParticle: Measured<Double>, rhoFluid: Measured<Double>, mu: Measured<Double>, surfaceTension: Measured<Double>, g: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_morton_number_u(cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(mu), cMeasured(surfaceTension), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func mortonNumber(rhoParticle: Measured<Float>, rhoFluid: Measured<Float>, mu: Measured<Float>, surfaceTension: Measured<Float>, g: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_morton_number_f32_u(cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(mu), cMeasured(surfaceTension), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func mendelsonBubbleVelocity(diameter: Measured<Double>, rhoFluid: Measured<Double>, surfaceTension: Measured<Double>, g: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_mendelson_bubble_velocity_u(cMeasured(diameter), cMeasured(rhoFluid), cMeasured(surfaceTension), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func mendelsonBubbleVelocity(diameter: Measured<Float>, rhoFluid: Measured<Float>, surfaceTension: Measured<Float>, g: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_mendelson_bubble_velocity_f32_u(cMeasured(diameter), cMeasured(rhoFluid), cMeasured(surfaceTension), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func daviesTaylorBubbleVelocity(curvatureRadius: Measured<Double>, g: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_davies_taylor_bubble_velocity_u(cMeasured(curvatureRadius), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func daviesTaylorBubbleVelocity(curvatureRadius: Measured<Float>, g: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_davies_taylor_bubble_velocity_f32_u(cMeasured(curvatureRadius), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func bubbleDragCoefficientTomiyamaClean(re: Measured<Double>, eotvos: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_u(cMeasured(re), cMeasured(eotvos), out, detail)
    }
    return makeResult(raw)
  }

  public static func bubbleDragCoefficientTomiyamaClean(re: Measured<Float>, eotvos: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_f32_u(cMeasured(re), cMeasured(eotvos), out, detail)
    }
    return makeResult(raw)
  }

  public static func bubbleDragCoefficientTomiyamaContaminated(re: Measured<Double>, eotvos: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_u(cMeasured(re), cMeasured(eotvos), out, detail)
    }
    return makeResult(raw)
  }

  public static func bubbleDragCoefficientTomiyamaContaminated(re: Measured<Float>, eotvos: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_f32_u(cMeasured(re), cMeasured(eotvos), out, detail)
    }
    return makeResult(raw)
  }

  public static func distortedDragCoefficientIshiiZuber(eotvos: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_u(cMeasured(eotvos), out, detail)
    }
    return makeResult(raw)
  }

  public static func distortedDragCoefficientIshiiZuber(eotvos: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_f32_u(cMeasured(eotvos), out, detail)
    }
    return makeResult(raw)
  }

  public static func graceTerminalVelocity(diameter: Measured<Double>, rhoParticle: Measured<Double>, rhoFluid: Measured<Double>, mu: Measured<Double>, surfaceTension: Measured<Double>, g: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_grace_terminal_velocity_u(cMeasured(diameter), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(mu), cMeasured(surfaceTension), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func graceTerminalVelocity(diameter: Measured<Float>, rhoParticle: Measured<Float>, rhoFluid: Measured<Float>, mu: Measured<Float>, surfaceTension: Measured<Float>, g: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_grace_terminal_velocity_f32_u(cMeasured(diameter), cMeasured(rhoParticle), cMeasured(rhoFluid), cMeasured(mu), cMeasured(surfaceTension), cMeasured(g), out, detail)
    }
    return makeResult(raw)
  }

  public static func randomBedVoidageJeschar(diameterRatio: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_random_bed_voidage_jeschar_u(cMeasured(diameterRatio), out, detail)
    }
    return makeResult(raw)
  }

  public static func randomBedVoidageJeschar(diameterRatio: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_random_bed_voidage_jeschar_f32_u(cMeasured(diameterRatio), out, detail)
    }
    return makeResult(raw)
  }

  public static func randomBedVoidageDixon(diameterRatio: Measured<Double>) throws -> MeasuredResult<Double> {
    let raw = try invoke(rm_measured_out()) { out, detail in
      rm_fluidparticles_random_bed_voidage_dixon_u(cMeasured(diameterRatio), out, detail)
    }
    return makeResult(raw)
  }

  public static func randomBedVoidageDixon(diameterRatio: Measured<Float>) throws -> MeasuredResult<Float> {
    let raw = try invoke(rm_measured_out_f32()) { out, detail in
      rm_fluidparticles_random_bed_voidage_dixon_f32_u(cMeasured(diameterRatio), out, detail)
    }
    return makeResult(raw)
  }
}
