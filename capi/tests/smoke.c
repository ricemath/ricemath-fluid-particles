/* Given the generated header, these calls check the C ABI in both precisions. */
#include "ricemath_fluidparticles.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stdint.h>

static int failures = 0;
static int checks = 0;
static void check(const char *label, int condition)
{
    ++checks;
    if (!condition) {
        (void)printf("FAIL: %s\n", label);
        failures = 1;
    }
}

static void check_value(const char *label, int32_t status, double out)
{
    check(label, status == 0 && isfinite(out));
}

#define APPLY(fn, ...) fn(__VA_ARGS__, &out, NULL)
#define RUN(type, fn, args) { type out = (type)-17; \
    int32_t status = APPLY(fn, UNPACK args); \
    check_value(#fn, status, (double)out); }
#define BOTH(name, args64, args32) \
    RUN(double, rm_fluidparticles_##name, args64); \
    RUN(float, rm_fluidparticles_##name##_f32, args32)
#define UNPACK(...) __VA_ARGS__

#define CALLBACKS(type, suffix, literal) \
static type stokes##suffix(type re, void *ctx) { \
    (void)ctx; return literal(24.0) / re; } \
static type schiller##suffix(type re, void *ctx) { \
    type out = literal(0.0); (void)ctx; \
    return rm_fluidparticles_schiller_naumann_drag_coefficient##suffix(re, &out, NULL) == 0 \
        ? out : (type)NAN; } \
static type nan_drag##suffix(type re, void *ctx) { \
    (void)re; (void)ctx; return (type)NAN; }
#define DOUBLE(x) x
#define SINGLE(x) x##f
CALLBACKS(double, , DOUBLE)
CALLBACKS(float, _f32, SINGLE)

static void valid_scalars(void)
{
    BOTH(particle_reynolds_number, (-0.5, 0.0001, 1000.0, 0.001), (-0.5f, 9.999999747378752e-05f, 1000.0f, 0.0010000000474974513f));
    BOTH(packed_bed_reynolds_number, (-0.5, 0.0001, 1000.0, 0.001, 0.4), (-0.5f, 9.999999747378752e-05f, 1000.0f, 0.0010000000474974513f, 0.4000000059604645f));
    BOTH(archimedes_number, (1e-06, 2650.0, 1000.0, 0.001, 9.80665), (9.999999974752427e-07f, 2650.0f, 1000.0f, 0.0010000000474974513f, 9.806650161743164f));
    BOTH(stokes_drag_coefficient, (1e-38), (1.0000000031710769e-30f));
    BOTH(oseen_drag_coefficient, (1e-38), (1.0000000031710769e-30f));
    BOTH(schiller_naumann_drag_coefficient, (1e-38), (1.0000000031710769e-30f));
    BOTH(clift_gauvin_drag_coefficient, (1e-38), (1.0000000031710769e-30f));
    BOTH(haider_levenspiel_drag_coefficient, (1e-38), (1.0000000031710769e-30f));
    BOTH(morrison_drag_coefficient, (1e-38), (1.0000000031710769e-30f));
    BOTH(cheng_drag_coefficient, (1e-38), (1.0000000031710769e-30f));
    BOTH(khan_richardson_drag_coefficient, (1e-38), (1.0000000031710769e-30f));
    BOTH(swamee_ojha_drag_coefficient, (1e-38), (1.0000000031710769e-30f));
    BOTH(rouse_drag_coefficient, (1e-38), (1.0000000031710769e-30f));
    BOTH(haider_levenspiel_shape_drag_coefficient, (1e-06, 1.0), (9.999999974752427e-07f, 1.0f));
    BOTH(ganser_drag_coefficient, (1e-06, 1.0), (9.999999974752427e-07f, 1.0f));
    BOTH(ergun_minimum_fluidization_reynolds, (0.0, 0.4, 1.0), (0.0f, 0.4000000059604645f, 1.0f));
    BOTH(wen_yu_minimum_fluidization_reynolds, (0.0), (0.0f));
    BOTH(chitester_minimum_fluidization_reynolds, (0.0), (0.0f));
    BOTH(grace_minimum_fluidization_reynolds, (0.0), (0.0f));
    BOTH(richardson_zaki_exponent, (0.0, 0.0), (0.0f, 0.0f));
    BOTH(garside_al_dibouni_exponent, (0.0), (0.0f));
    BOTH(rowe_exponent, (0.0), (0.0f));
    BOTH(hindered_settling_velocity, (0.01, 0.001, 0.0), (0.009999999776482582f, 0.0010000000474974513f, 0.0f));
    BOTH(expanded_bed_voidage, (0.0, 0.01, 2.39), (0.0f, 0.009999999776482582f, 2.390000104904175f));
    BOTH(ergun_pressure_gradient, (0.0001, 0.36, 0.0, 1000.0, 0.001), (9.999999747378752e-05f, 0.36000001430511475f, 0.0f, 1000.0f, 0.0010000000474974513f));
    BOTH(kta_pressure_gradient, (0.0001, 0.36, 0.1, 1000.0, 0.001), (9.999999747378752e-05f, 0.36000001430511475f, 0.10000000149011612f, 1000.0f, 0.0010000000474974513f));
    BOTH(kozeny_carman_pressure_gradient, (0.0001, 0.36, 0.0, 1000.0, 0.001), (9.999999747378752e-05f, 0.36000001430511475f, 0.0f, 1000.0f, 0.0010000000474974513f));
    BOTH(ergun_superficial_velocity, (0.0001, 0.36, 0.0, 1000.0, 0.001), (9.999999747378752e-05f, 0.36000001430511475f, 0.0f, 1000.0f, 0.0010000000474974513f));
    BOTH(stokes_relaxation_time, (1e-06, 2650.0, 0.001), (9.999999974752427e-07f, 2650.0f, 0.0010000000474974513f));
    BOTH(stokes_transient_velocity, (0.0, 0.001, 0.0, 0.1), (0.0f, 0.0010000000474974513f, 0.0f, 0.10000000149011612f));
    BOTH(stokes_transient_distance, (0.0, 0.001, 0.0, 0.1), (0.0f, 0.0010000000474974513f, 0.0f, 0.10000000149011612f));
    BOTH(stokes_terminal_velocity, (1e-06, 2650.0, 1000.0, 0.001, 9.80665), (9.999999974752427e-07f, 2650.0f, 1000.0f, 0.0010000000474974513f, 9.806650161743164f));
}

/* Given valid law fixtures, each dispatch and callback export must return a finite value. */
static void valid_dispatch(void)
{
    BOTH(drag_coefficient, (RM_FLUIDPARTICLES_LAW_STOKES, NAN, 0.01), (RM_FLUIDPARTICLES_LAW_STOKES, NAN, 0.009999999776482582f));
    BOTH(drag_coefficient, (RM_FLUIDPARTICLES_LAW_OSEEN, NAN, 0.01), (RM_FLUIDPARTICLES_LAW_OSEEN, NAN, 0.009999999776482582f));
    BOTH(drag_coefficient, (RM_FLUIDPARTICLES_LAW_SCHILLER_NAUMANN, NAN, 0.01), (RM_FLUIDPARTICLES_LAW_SCHILLER_NAUMANN, NAN, 0.009999999776482582f));
    BOTH(drag_coefficient, (RM_FLUIDPARTICLES_LAW_CLIFT_GAUVIN, NAN, 0.01), (RM_FLUIDPARTICLES_LAW_CLIFT_GAUVIN, NAN, 0.009999999776482582f));
    BOTH(drag_coefficient, (RM_FLUIDPARTICLES_LAW_HAIDER_LEVENSPIEL, NAN, 0.01), (RM_FLUIDPARTICLES_LAW_HAIDER_LEVENSPIEL, NAN, 0.009999999776482582f));
    BOTH(drag_coefficient, (RM_FLUIDPARTICLES_LAW_MORRISON, NAN, 0.01), (RM_FLUIDPARTICLES_LAW_MORRISON, NAN, 0.009999999776482582f));
    BOTH(drag_coefficient, (RM_FLUIDPARTICLES_LAW_CHENG, NAN, 0.01), (RM_FLUIDPARTICLES_LAW_CHENG, NAN, 0.009999999776482582f));
    BOTH(drag_coefficient, (RM_FLUIDPARTICLES_LAW_KHAN_RICHARDSON, NAN, 0.01), (RM_FLUIDPARTICLES_LAW_KHAN_RICHARDSON, NAN, 0.009999999776482582f));
    BOTH(drag_coefficient, (RM_FLUIDPARTICLES_LAW_SWAMEE_OJHA, NAN, 0.01), (RM_FLUIDPARTICLES_LAW_SWAMEE_OJHA, NAN, 0.009999999776482582f));
    BOTH(drag_coefficient, (RM_FLUIDPARTICLES_LAW_ROUSE, NAN, 0.01), (RM_FLUIDPARTICLES_LAW_ROUSE, NAN, 0.009999999776482582f));
    BOTH(drag_coefficient, (RM_FLUIDPARTICLES_LAW_HAIDER_LEVENSPIEL_SHAPE, 0.7, 0.01), (RM_FLUIDPARTICLES_LAW_HAIDER_LEVENSPIEL_SHAPE, 0.7f, 0.009999999776482582f));
    BOTH(drag_coefficient, (RM_FLUIDPARTICLES_LAW_GANSER, 0.7, 0.01), (RM_FLUIDPARTICLES_LAW_GANSER, 0.7f, 0.009999999776482582f));
    RUN(double, rm_fluidparticles_terminal_velocity, (schiller, NULL, 1e-06, 2650.0, 1000.0, 0.001, 9.80665, 1000.0));
    RUN(float, rm_fluidparticles_terminal_velocity_f32, (schiller_f32, NULL, 9.999999974752427e-07f, 2650.0f, 1000.0f, 0.0010000000474974513f, 9.806650161743164f, 1000.0f));
}

#define CONTRACT(type, suffix, literal) \
static void contract##suffix(void) \
{ \
    type out = literal(-17.0); \
    check("Stokes exact" #suffix, rm_fluidparticles_stokes_drag_coefficient##suffix(literal(0.5), &out, NULL) == 0 && out == literal(48.0)); \
    check("settling exact" #suffix, rm_fluidparticles_settling_velocity##suffix(RM_FLUIDPARTICLES_LAW_STOKES, (type)NAN, literal(0.5), literal(3.0), literal(1.0), literal(0.5), literal(18.0), &out, NULL) == 0 && out == literal(1.0)); \
    check("terminal exact" #suffix, rm_fluidparticles_stokes_terminal_velocity##suffix(literal(0.5), literal(3.0), literal(1.0), literal(0.5), literal(18.0), &out, NULL) == 0 && out == literal(1.0)); \
    check("Re exact" #suffix, rm_fluidparticles_terminal_reynolds_number##suffix(stokes##suffix, NULL, literal(9.0), literal(1.0), &out, NULL) == 0 && out == literal(0.5)); \
    out = literal(-17.0); \
    check("range" #suffix, rm_fluidparticles_stokes_drag_coefficient##suffix(literal(2.0), &out, NULL) == 258 && out == literal(-17.0)); \
    check("zero" #suffix, rm_fluidparticles_stokes_drag_coefficient##suffix(literal(0.0), &out, NULL) == 257 && out == literal(-17.0)); \
    check("null output" #suffix, rm_fluidparticles_stokes_drag_coefficient##suffix(literal(0.5), NULL, NULL) == 517); \
    check("bad law" #suffix, rm_fluidparticles_drag_coefficient##suffix(12, literal(1.0), literal(0.5), &out, NULL) == 257 && out == literal(-17.0)); \
    check("NaN callback" #suffix, rm_fluidparticles_terminal_reynolds_number##suffix(nan_drag##suffix, NULL, literal(9.0), literal(1.0), &out, NULL) == 3 && out == literal(-17.0)); \
    check("null callback" #suffix, rm_fluidparticles_terminal_reynolds_number##suffix(NULL, NULL, literal(9.0), literal(1.0), &out, NULL) == 261 && out == literal(-17.0)); \
}
CONTRACT(double, , DOUBLE)
CONTRACT(float, _f32, SINGLE)

int main(void)
{
    static const char *const names[] = {"ok", "invalid_input", "out_of_range", "no_value",
        "no_convergence", "null_pointer", "panic", "unknown_error"};
    valid_scalars();
    valid_dispatch();
    contract();
    contract_f32();
    check("error kind", rm_fluidparticles_error_kind(258) == 2);
    check("range name", strcmp(rm_fluidparticles_error_kind_name(258), "out_of_range") == 0);
    for (int32_t i = 0; i < 8; ++i) {
        check(names[i], strcmp(rm_fluidparticles_error_kind_name(i), names[i]) == 0);
    }
    check("unknown", strcmp(rm_fluidparticles_error_kind_name(99), "unknown") == 0);
    check("version", rm_fluidparticles_version()[0] != '\0');
    (void)printf("%d checks\n", checks);
    return failures;
}
