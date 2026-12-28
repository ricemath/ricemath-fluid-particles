// DO NOT EDIT. Written by python3 -I tools/gen_swift.py from the C headers.
// Swift wrappers of the C functions of the propagate group.

import CRiceMathFluidParticles

extension FluidParticles {
  public static func particleReynoldsNumberPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 4, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_particle_reynolds_number_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func particleReynoldsNumberPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 4, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_particle_reynolds_number_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func packedBedReynoldsNumberPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_packed_bed_reynolds_number_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func packedBedReynoldsNumberPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_packed_bed_reynolds_number_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func archimedesNumberPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_archimedes_number_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func archimedesNumberPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_archimedes_number_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func stokesDragCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_stokes_drag_coefficient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func stokesDragCoefficientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_stokes_drag_coefficient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func oseenDragCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_oseen_drag_coefficient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func oseenDragCoefficientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_oseen_drag_coefficient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func schillerNaumannDragCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_schiller_naumann_drag_coefficient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func schillerNaumannDragCoefficientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_schiller_naumann_drag_coefficient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func cliftGauvinDragCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_clift_gauvin_drag_coefficient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func cliftGauvinDragCoefficientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_clift_gauvin_drag_coefficient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func haiderLevenspielDragCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_haider_levenspiel_drag_coefficient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func haiderLevenspielDragCoefficientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_haider_levenspiel_drag_coefficient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func morrisonDragCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_morrison_drag_coefficient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func morrisonDragCoefficientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_morrison_drag_coefficient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func almedeijDragCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_almedeij_drag_coefficient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func almedeijDragCoefficientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_almedeij_drag_coefficient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func ceylanDragCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_ceylan_drag_coefficient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func ceylanDragCoefficientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_ceylan_drag_coefficient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func chengDragCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_cheng_drag_coefficient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func chengDragCoefficientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_cheng_drag_coefficient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func khanRichardsonDragCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_khan_richardson_drag_coefficient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func khanRichardsonDragCoefficientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_khan_richardson_drag_coefficient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func swameeOjhaDragCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_swamee_ojha_drag_coefficient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func swameeOjhaDragCoefficientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_swamee_ojha_drag_coefficient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func rouseDragCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_rouse_drag_coefficient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func rouseDragCoefficientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_rouse_drag_coefficient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func engelundHansenDragCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_engelund_hansen_drag_coefficient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func engelundHansenDragCoefficientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_engelund_hansen_drag_coefficient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func grafDragCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_graf_drag_coefficient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func grafDragCoefficientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_graf_drag_coefficient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func mikhailovFreireDragCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_mikhailov_freire_drag_coefficient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func mikhailovFreireDragCoefficientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_mikhailov_freire_drag_coefficient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func haiderLevenspielShapeDragCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 2, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func haiderLevenspielShapeDragCoefficientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 2, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func ganserDragCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 2, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_ganser_drag_coefficient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func ganserDragCoefficientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 2, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_ganser_drag_coefficient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func ergunMinimumFluidizationReynoldsPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 3, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_ergun_minimum_fluidization_reynolds_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func ergunMinimumFluidizationReynoldsPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 3, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_ergun_minimum_fluidization_reynolds_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func wenYuMinimumFluidizationReynoldsPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func wenYuMinimumFluidizationReynoldsPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func chitesterMinimumFluidizationReynoldsPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_chitester_minimum_fluidization_reynolds_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func chitesterMinimumFluidizationReynoldsPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_chitester_minimum_fluidization_reynolds_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func graceMinimumFluidizationReynoldsPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_grace_minimum_fluidization_reynolds_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func graceMinimumFluidizationReynoldsPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_grace_minimum_fluidization_reynolds_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func wenYuVoidageInertialPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_wen_yu_voidage_inertial_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func wenYuVoidageInertialPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_wen_yu_voidage_inertial_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func wenYuVoidageViscousPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_wen_yu_voidage_viscous_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func wenYuVoidageViscousPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_wen_yu_voidage_viscous_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func richardsonZakiExponentPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 2, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_richardson_zaki_exponent_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func richardsonZakiExponentPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 2, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_richardson_zaki_exponent_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func garsideAlDibouniExponentPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_garside_al_dibouni_exponent_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func garsideAlDibouniExponentPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_garside_al_dibouni_exponent_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func roweExponentPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_rowe_exponent_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func roweExponentPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_rowe_exponent_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func hinderedSettlingVelocityPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 3, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_hindered_settling_velocity_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func hinderedSettlingVelocityPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 3, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_hindered_settling_velocity_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func expandedBedVoidagePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 3, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_expanded_bed_voidage_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func expandedBedVoidagePropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 3, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_expanded_bed_voidage_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func ergunPressureGradientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_ergun_pressure_gradient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func ergunPressureGradientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_ergun_pressure_gradient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func ktaPressureGradientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_kta_pressure_gradient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func ktaPressureGradientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_kta_pressure_gradient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func kozenyCarmanPressureGradientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_kozeny_carman_pressure_gradient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func kozenyCarmanPressureGradientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_kozeny_carman_pressure_gradient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func ergunSuperficialVelocityPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_ergun_superficial_velocity_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func ergunSuperficialVelocityPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_ergun_superficial_velocity_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func stokesRelaxationTimePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 3, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_stokes_relaxation_time_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func stokesRelaxationTimePropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 3, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_stokes_relaxation_time_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func stokesTransientVelocityPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 4, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_stokes_transient_velocity_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func stokesTransientVelocityPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 4, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_stokes_transient_velocity_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func stokesTransientDistancePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 4, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_stokes_transient_distance_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func stokesTransientDistancePropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 4, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_stokes_transient_distance_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func stokesTerminalVelocityPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_stokes_terminal_velocity_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func stokesTerminalVelocityPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_stokes_terminal_velocity_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func fluidizedBedPressureDropPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_fluidized_bed_pressure_drop_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func fluidizedBedPressureDropPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_fluidized_bed_pressure_drop_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func bedHeightAtVoidagePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 3, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_bed_height_at_voidage_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func bedHeightAtVoidagePropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 3, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_bed_height_at_voidage_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func richardsonMinimumFluidizationReynoldsPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_richardson_minimum_fluidization_reynolds_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func richardsonMinimumFluidizationReynoldsPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_richardson_minimum_fluidization_reynolds_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func saxenaVogelMinimumFluidizationReynoldsPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func saxenaVogelMinimumFluidizationReynoldsPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func babuMinimumFluidizationReynoldsPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_babu_minimum_fluidization_reynolds_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func babuMinimumFluidizationReynoldsPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_babu_minimum_fluidization_reynolds_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func thonglimpMinimumFluidizationReynoldsPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func thonglimpMinimumFluidizationReynoldsPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func francisWallFactorPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_francis_wall_factor_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func francisWallFactorPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_francis_wall_factor_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func habermanSayreWallFactorPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_haberman_sayre_wall_factor_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func habermanSayreWallFactorPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_haberman_sayre_wall_factor_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func munroeWallFactorPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_munroe_wall_factor_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func munroeWallFactorPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_munroe_wall_factor_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func diFeliceWallFactorPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 2, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_di_felice_wall_factor_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func diFeliceWallFactorPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 2, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_di_felice_wall_factor_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func dimensionlessDiameterPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_dimensionless_diameter_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func dimensionlessDiameterPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_dimensionless_diameter_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func dimensionlessVelocityPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_dimensionless_velocity_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func dimensionlessVelocityPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_dimensionless_velocity_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func stokesNumberPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_stokes_number_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func stokesNumberPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_stokes_number_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func fergusonChurchDimensionlessVelocityPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 3, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_ferguson_church_dimensionless_velocity_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func fergusonChurchDimensionlessVelocityPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 3, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_ferguson_church_dimensionless_velocity_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func hadamardRybczynskiFactorPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_hadamard_rybczynski_factor_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func hadamardRybczynskiFactorPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_hadamard_rybczynski_factor_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func hadamardRybczynskiDragCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 2, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_hadamard_rybczynski_drag_coefficient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func hadamardRybczynskiDragCoefficientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 2, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_hadamard_rybczynski_drag_coefficient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func hadamardRybczynskiTerminalVelocityPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 6, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_hadamard_rybczynski_terminal_velocity_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func hadamardRybczynskiTerminalVelocityPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 6, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_hadamard_rybczynski_terminal_velocity_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func holzerSommerfeldDragCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 3, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_holzer_sommerfeld_drag_coefficient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func holzerSommerfeldDragCoefficientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 3, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_holzer_sommerfeld_drag_coefficient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func tranCongDragCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 3, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_tran_cong_drag_coefficient_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func tranCongDragCoefficientPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 3, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_tran_cong_drag_coefficient_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func powerLawParticleReynoldsNumberPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_power_law_particle_reynolds_number_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func powerLawParticleReynoldsNumberPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_power_law_particle_reynolds_number_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func powerLawDragCoefficientAmuPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 2, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_power_law_drag_coefficient_amu_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func powerLawDragCoefficientAmuPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 2, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_power_law_drag_coefficient_amu_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func powerLawDragCoefficientKmyPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 2, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_power_law_drag_coefficient_kmy_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func powerLawDragCoefficientKmyPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 2, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_power_law_drag_coefficient_kmy_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func powerLawTerminalVelocityAmuPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 6, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_power_law_terminal_velocity_amu_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func powerLawTerminalVelocityAmuPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 6, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_power_law_terminal_velocity_amu_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func powerLawTerminalVelocityKmyPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 6, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_power_law_terminal_velocity_kmy_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func powerLawTerminalVelocityKmyPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 6, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_power_law_terminal_velocity_kmy_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func gravityYieldNumberPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_gravity_yield_number_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func gravityYieldNumberPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_gravity_yield_number_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func eotvosNumberPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_eotvos_number_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func eotvosNumberPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_eotvos_number_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func mortonNumberPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_morton_number_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func mortonNumberPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 5, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_morton_number_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func mendelsonBubbleVelocityPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 4, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_mendelson_bubble_velocity_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func mendelsonBubbleVelocityPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 4, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_mendelson_bubble_velocity_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func daviesTaylorBubbleVelocityPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 2, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_davies_taylor_bubble_velocity_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func daviesTaylorBubbleVelocityPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 2, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_davies_taylor_bubble_velocity_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func bubbleDragCoefficientTomiyamaCleanPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 2, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func bubbleDragCoefficientTomiyamaCleanPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 2, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func bubbleDragCoefficientTomiyamaContaminatedPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 2, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func bubbleDragCoefficientTomiyamaContaminatedPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 2, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func distortedDragCoefficientIshiiZuberPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func distortedDragCoefficientIshiiZuberPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func graceTerminalVelocityPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 6, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_grace_terminal_velocity_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func graceTerminalVelocityPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 6, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_grace_terminal_velocity_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func randomBedVoidageJescharPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_random_bed_voidage_jeschar_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func randomBedVoidageJescharPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_random_bed_voidage_jeschar_propagate_f32(v, s, c, out, gradient, detail)
    }
  }

  public static func randomBedVoidageDixonPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_random_bed_voidage_dixon_propagate(v, s, c, out, gradient, detail)
    }
  }

  public static func randomBedVoidageDixonPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> Propagation<Float> {
    try propagate(values: values, stdDevs: stdDevs, correlation: correlation, arity: 1, zero: rm_measured_out_f32()) { v, s, c, out, gradient, detail in
      rm_fluidparticles_random_bed_voidage_dixon_propagate_f32(v, s, c, out, gradient, detail)
    }
  }
}
