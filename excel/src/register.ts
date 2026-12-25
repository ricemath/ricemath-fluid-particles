import { load } from "../../wasm/js/fluid-particles.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
import { registrations_u } from "./functions_u.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: number[]) => number | (number | string)[][]): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

export const registrations = {
  STOKES_DRAG_COEFFICIENT: functions.stokes_drag_coefficient,
  OSEEN_DRAG_COEFFICIENT: functions.oseen_drag_coefficient,
  SCHILLER_NAUMANN_DRAG_COEFFICIENT: functions.schiller_naumann_drag_coefficient,
  CLIFT_GAUVIN_DRAG_COEFFICIENT: functions.clift_gauvin_drag_coefficient,
  HAIDER_LEVENSPIEL_DRAG_COEFFICIENT: functions.haider_levenspiel_drag_coefficient,
  MORRISON_DRAG_COEFFICIENT: functions.morrison_drag_coefficient,
  ALMEDEIJ_DRAG_COEFFICIENT: functions.almedeij_drag_coefficient,
  CEYLAN_DRAG_COEFFICIENT: functions.ceylan_drag_coefficient,
  CHENG_DRAG_COEFFICIENT: functions.cheng_drag_coefficient,
  KHAN_RICHARDSON_DRAG_COEFFICIENT: functions.khan_richardson_drag_coefficient,
  SWAMEE_OJHA_DRAG_COEFFICIENT: functions.swamee_ojha_drag_coefficient,
  ROUSE_DRAG_COEFFICIENT: functions.rouse_drag_coefficient,
  ENGELUND_HANSEN_DRAG_COEFFICIENT: functions.engelund_hansen_drag_coefficient,
  GRAF_DRAG_COEFFICIENT: functions.graf_drag_coefficient,
  MIKHAILOV_FREIRE_DRAG_COEFFICIENT: functions.mikhailov_freire_drag_coefficient,
  WEN_YU_VOIDAGE_INERTIAL: functions.wen_yu_voidage_inertial,
  WEN_YU_VOIDAGE_VISCOUS: functions.wen_yu_voidage_viscous,
  FLUIDIZED_BED_PRESSURE_DROP: functions.fluidized_bed_pressure_drop,
  BED_HEIGHT_AT_VOIDAGE: functions.bed_height_at_voidage,
  ERGUN_MINIMUM_FLUIDIZATION_REYNOLDS: functions.ergun_minimum_fluidization_reynolds,
  WEN_YU_MINIMUM_FLUIDIZATION_REYNOLDS: functions.wen_yu_minimum_fluidization_reynolds,
  CHITESTER_MINIMUM_FLUIDIZATION_REYNOLDS: functions.chitester_minimum_fluidization_reynolds,
  GRACE_MINIMUM_FLUIDIZATION_REYNOLDS: functions.grace_minimum_fluidization_reynolds,
  RICHARDSON_MINIMUM_FLUIDIZATION_REYNOLDS: functions.richardson_minimum_fluidization_reynolds,
  SAXENA_VOGEL_MINIMUM_FLUIDIZATION_REYNOLDS: functions.saxena_vogel_minimum_fluidization_reynolds,
  BABU_MINIMUM_FLUIDIZATION_REYNOLDS: functions.babu_minimum_fluidization_reynolds,
  THONGLIMP_MINIMUM_FLUIDIZATION_REYNOLDS: functions.thonglimp_minimum_fluidization_reynolds,
  RICHARDSON_ZAKI_EXPONENT: functions.richardson_zaki_exponent,
  GARSIDE_AL_DIBOUNI_EXPONENT: functions.garside_al_dibouni_exponent,
  ROWE_EXPONENT: functions.rowe_exponent,
  HINDERED_SETTLING_VELOCITY: functions.hindered_settling_velocity,
  EXPANDED_BED_VOIDAGE: functions.expanded_bed_voidage,
  PARTICLE_REYNOLDS_NUMBER: functions.particle_reynolds_number,
  PACKED_BED_REYNOLDS_NUMBER: functions.packed_bed_reynolds_number,
  ARCHIMEDES_NUMBER: functions.archimedes_number,
  ERGUN_PRESSURE_GRADIENT: functions.ergun_pressure_gradient,
  KTA_PRESSURE_GRADIENT: functions.kta_pressure_gradient,
  KOZENY_CARMAN_PRESSURE_GRADIENT: functions.kozeny_carman_pressure_gradient,
  ERGUN_SUPERFICIAL_VELOCITY: functions.ergun_superficial_velocity,
  STOKES_TERMINAL_VELOCITY: functions.stokes_terminal_velocity,
  HAIDER_LEVENSPIEL_SHAPE_DRAG_COEFFICIENT: functions.haider_levenspiel_shape_drag_coefficient,
  GANSER_DRAG_COEFFICIENT: functions.ganser_drag_coefficient,
  DRAG_COEFFICIENT: functions.drag_coefficient,
  SETTLING_VELOCITY: functions.settling_velocity,
  TERMINAL_REYNOLDS_NUMBER: functions.terminal_reynolds_number,
  TERMINAL_VELOCITY: functions.terminal_velocity,
  STOKES_RELAXATION_TIME: functions.stokes_relaxation_time,
  STOKES_TRANSIENT_VELOCITY: functions.stokes_transient_velocity,
  STOKES_TRANSIENT_DISTANCE: functions.stokes_transient_distance,
  POWER_LAW_PARTICLE_REYNOLDS_NUMBER: functions.power_law_particle_reynolds_number,
  POWER_LAW_DRAG_COEFFICIENT_AMU: functions.power_law_drag_coefficient_amu,
  POWER_LAW_DRAG_COEFFICIENT_KMY: functions.power_law_drag_coefficient_kmy,
  POWER_LAW_TERMINAL_VELOCITY_AMU: functions.power_law_terminal_velocity_amu,
  POWER_LAW_TERMINAL_VELOCITY_KMY: functions.power_law_terminal_velocity_kmy,
  GRAVITY_YIELD_NUMBER: functions.gravity_yield_number,
  EOTVOS_NUMBER: functions.eotvos_number,
  MORTON_NUMBER: functions.morton_number,
  MENDELSON_BUBBLE_VELOCITY: functions.mendelson_bubble_velocity,
  DAVIES_TAYLOR_BUBBLE_VELOCITY: functions.davies_taylor_bubble_velocity,
  BUBBLE_DRAG_COEFFICIENT_TOMIYAMA_CLEAN: functions.bubble_drag_coefficient_tomiyama_clean,
  BUBBLE_DRAG_COEFFICIENT_TOMIYAMA_CONTAMINATED:
    functions.bubble_drag_coefficient_tomiyama_contaminated,
  DISTORTED_DRAG_COEFFICIENT_ISHII_ZUBER: functions.distorted_drag_coefficient_ishii_zuber,
  GRACE_TERMINAL_VELOCITY: functions.grace_terminal_velocity,
  RANDOM_BED_VOIDAGE_JESCHAR: functions.random_bed_voidage_jeschar,
  RANDOM_BED_VOIDAGE_DIXON: functions.random_bed_voidage_dixon,
  DI_FELICE_WALL_FACTOR: functions.di_felice_wall_factor,
  DIMENSIONLESS_DIAMETER: functions.dimensionless_diameter,
  DIMENSIONLESS_VELOCITY: functions.dimensionless_velocity,
  FERGUSON_CHURCH_DIMENSIONLESS_VELOCITY: functions.ferguson_church_dimensionless_velocity,
  FRANCIS_WALL_FACTOR: functions.francis_wall_factor,
  HABERMAN_SAYRE_WALL_FACTOR: functions.haberman_sayre_wall_factor,
  HADAMARD_RYBCZYNSKI_DRAG_COEFFICIENT: functions.hadamard_rybczynski_drag_coefficient,
  HADAMARD_RYBCZYNSKI_FACTOR: functions.hadamard_rybczynski_factor,
  HADAMARD_RYBCZYNSKI_TERMINAL_VELOCITY: functions.hadamard_rybczynski_terminal_velocity,
  HOLZER_SOMMERFELD_DRAG_COEFFICIENT: functions.holzer_sommerfeld_drag_coefficient,
  MUNROE_WALL_FACTOR: functions.munroe_wall_factor,
  STOKES_NUMBER: functions.stokes_number,
  TRAN_CONG_DRAG_COEFFICIENT: functions.tran_cong_drag_coefficient,
  ...registrations_u,
};

Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_fluid_particles_wasm.wasm", import.meta.url));
  if (!response.ok)
    throw new Error(`Cannot load fluid particles module: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  setErrorFactory((code, message): Error => {
    const codes = {
      "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
      "#N/A": CustomFunctions.ErrorCode.notAvailable,
      "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
    };
    return new CustomFunctions.Error(codes[code], message);
  });
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
