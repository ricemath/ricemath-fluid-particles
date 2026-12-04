/* Given the generated header, these calls check the C ABI in both precisions. */
#include "ricemath_fluidparticles.h"
#include <math.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
static int failures = 0;
static int checks = 0;
static void check(const char *label, int condition) {
    ++checks;
    if (!condition) {
        (void)printf("FAIL: %s\n", label);
        failures = 1;
    }
}
static void check_value(const char *label, int32_t status, double out) { check(label, status == 0 && isfinite(out)); }
#define RUN(type, fn, args) { type out = (type)-17; int32_t status = fn(UNPACK args, &out, NULL); \
    check_value(#fn, status, (double)out); }
#define BOTH(name, args64, args32) RUN(double, rm_fluidparticles_##name, args64); RUN(float, rm_fluidparticles_##name##_f32, args32)
#define UNPACK(...) __VA_ARGS__
#define CALLBACKS(type, suffix, literal) \
static type stokes##suffix(type re, void *ctx) { (void)ctx; return literal(24.0) / re; } \
static type schiller##suffix(type re, void *ctx) { \
    type out = literal(0.0); (void)ctx; \
    return rm_fluidparticles_schiller_naumann_drag_coefficient##suffix(re, &out, NULL) == 0 ? out : (type)NAN; } \
static type nan_drag##suffix(type re, void *ctx) { (void)re; (void)ctx; return (type)NAN; }
#define DOUBLE(x) x
#define SINGLE(x) x##f
#define CONTRACT(type, suffix, literal) static void contract##suffix(void) { \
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
CALLBACKS(double, , DOUBLE) CONTRACT(double, , DOUBLE)
CALLBACKS(float, _f32, SINGLE) CONTRACT(float, _f32, SINGLE)
/* Given generated tests/data/drag_more_{curve,simple} and bed_voidage rows,
 * when called through C, then each export returns an exact value and error code. */
#define NEW_SCALAR(type, suffix, literal, name, input, expected) \
static void test_##name##suffix(void) { \
    type out = literal(-17.0); \
    check(#name " exact" #suffix, rm_fluidparticles_##name##suffix(literal(input), &out, NULL) == 0 && out == literal(expected)); \
    out = literal(-17.0); \
    check(#name " error" #suffix, rm_fluidparticles_##name##suffix(literal(0.0), &out, NULL) == 257 && out == literal(-17.0)); \
}
NEW_SCALAR(double, , DOUBLE, almedeij_drag_coefficient, 1.0, 24.56711597419962)
NEW_SCALAR(double, , DOUBLE, ceylan_drag_coefficient, 1.0, 26.452458467515473)
NEW_SCALAR(double, , DOUBLE, engelund_hansen_drag_coefficient, 1.0, 25.5)
NEW_SCALAR(double, , DOUBLE, graf_drag_coefficient, 1.0, 27.9)
NEW_SCALAR(double, , DOUBLE, mikhailov_freire_drag_coefficient, 1.0, 27.34969383391652)
NEW_SCALAR(double, , DOUBLE, wen_yu_voidage_inertial, 0.7, 0.467232872835526)
NEW_SCALAR(double, , DOUBLE, wen_yu_voidage_viscous, 0.99, 0.3848323272690063)
NEW_SCALAR(float, _f32, SINGLE, almedeij_drag_coefficient, 1.0, 24.567115783691406)
NEW_SCALAR(float, _f32, SINGLE, ceylan_drag_coefficient, 1.0, 26.45245933532715)
NEW_SCALAR(float, _f32, SINGLE, engelund_hansen_drag_coefficient, 1.0, 25.5)
NEW_SCALAR(float, _f32, SINGLE, graf_drag_coefficient, 1.0, 27.899999618530273)
NEW_SCALAR(float, _f32, SINGLE, mikhailov_freire_drag_coefficient, 0.10000000149011612, 245.84768676757812)
NEW_SCALAR(float, _f32, SINGLE, wen_yu_voidage_inertial, 1.0, 0.4148579239845276)
NEW_SCALAR(float, _f32, SINGLE, wen_yu_voidage_viscous, 0.9900000095367432, 0.38483232259750366)
/* Given fluidization inputs, when C is called, then exact values and error codes agree. */
#define FLUIDIZATION(type, suffix, name, good, bad, expected, code) \
static void test_##name##suffix(void) { \
    type out = (type)-17; \
    check(#name " exact" #suffix, rm_fluidparticles_##name##suffix(UNPACK good, &out, NULL) == 0 && out == (expected)); \
    out = (type)-17; \
    check(#name " error" #suffix, rm_fluidparticles_##name##suffix(UNPACK bad, &out, NULL) == (code) && out == (type)-17); \
}
FLUIDIZATION(double, , fluidized_bed_pressure_drop, (1.0, 0.5, 2000.0, 1000.0, 10.0), (1.0, 0.5, 1000.0, 1000.0, 10.0), 5000.0, 769)
FLUIDIZATION(double, , bed_height_at_voidage, (2.0, 0.4, 0.4), (2.0, 0.4, 1.0), 2.0, 769)
FLUIDIZATION(double, , richardson_minimum_fluidization_reynolds, (0.0), (-1.0), 0.0, 257)
FLUIDIZATION(double, , saxena_vogel_minimum_fluidization_reynolds, (0.0), (-1.0), 0.0, 257)
FLUIDIZATION(double, , babu_minimum_fluidization_reynolds, (0.0), (-1.0), 0.0, 257)
FLUIDIZATION(double, , thonglimp_minimum_fluidization_reynolds, (0.0), (-1.0), 0.0, 257)
FLUIDIZATION(float, _f32, fluidized_bed_pressure_drop, (1.0f, 0.5f, 2000.0f, 1000.0f, 10.0f), (1.0f, 0.5f, 1000.0f, 1000.0f, 10.0f), 5000.0f, 769)
FLUIDIZATION(float, _f32, bed_height_at_voidage, (2.0f, 0.4f, 0.4f), (2.0f, 0.4f, 1.0f), 2.0f, 769)
FLUIDIZATION(float, _f32, richardson_minimum_fluidization_reynolds, (0.0f), (-1.0f), 0.0f, 257)
FLUIDIZATION(float, _f32, saxena_vogel_minimum_fluidization_reynolds, (0.0f), (-1.0f), 0.0f, 257)
FLUIDIZATION(float, _f32, babu_minimum_fluidization_reynolds, (0.0f), (-1.0f), 0.0f, 257)
FLUIDIZATION(float, _f32, thonglimp_minimum_fluidization_reynolds, (0.0f), (-1.0f), 0.0f, 257)
#define TEST_BOTH(name) { test_##name(); test_##name##_f32(); }
static void new_scalars(void) {
    TEST_BOTH(fluidized_bed_pressure_drop)
    TEST_BOTH(bed_height_at_voidage)
    TEST_BOTH(richardson_minimum_fluidization_reynolds)
    TEST_BOTH(saxena_vogel_minimum_fluidization_reynolds)
    TEST_BOTH(babu_minimum_fluidization_reynolds)
    TEST_BOTH(thonglimp_minimum_fluidization_reynolds)

    TEST_BOTH(almedeij_drag_coefficient)
    TEST_BOTH(ceylan_drag_coefficient)
    TEST_BOTH(engelund_hansen_drag_coefficient)
    TEST_BOTH(graf_drag_coefficient)
    TEST_BOTH(mikhailov_freire_drag_coefficient)
    TEST_BOTH(wen_yu_voidage_inertial)
    TEST_BOTH(wen_yu_voidage_viscous)
}
static void valid_scalars(void) {
    BOTH(particle_reynolds_number, (-0.5, 0.0001, 1000.0, 0.001), (-0.5f, 9.999999747378752e-05f, 1000.0f, 0.0010000000474974513f));
    BOTH(packed_bed_reynolds_number, (-0.5, 0.0001, 1000.0, 0.001, 0.4), (-0.5f, 9.999999747378752e-05f, 1000.0f, 0.0010000000474974513f, 0.4000000059604645f));
    BOTH(archimedes_number, (1e-06, 2650.0, 1000.0, 0.001, 9.80665), (9.999999974752427e-07f, 2650.0f, 1000.0f, 0.0010000000474974513f, 9.806650161743164f));
    BOTH(francis_wall_factor, (0.1), (0.1f));
    BOTH(haberman_sayre_wall_factor, (0.1), (0.1f));
    BOTH(munroe_wall_factor, (0.1), (0.1f));
    BOTH(di_felice_wall_factor, (10.0, 0.1), (10.0f, 0.1f));
    BOTH(dimensionless_diameter, (1e-04, 2650.0, 1000.0, 0.001, 9.81), (1e-04f, 2650.0f, 1000.0f, 0.001f, 9.81f));
    BOTH(dimensionless_velocity, (0.01, 2650.0, 1000.0, 0.001, 9.81), (0.01f, 2650.0f, 1000.0f, 0.001f, 9.81f));
    BOTH(stokes_number, (1.0, 1e-04, 2650.0, 1e-05, 0.1), (1.0f, 1e-04f, 2650.0f, 1e-05f, 0.1f));
    BOTH(ferguson_church_dimensionless_velocity, (2.0, 18.0, 1.0), (2.0f, 18.0f, 1.0f));
    BOTH(hadamard_rybczynski_factor, (0.5), (0.5f));
    BOTH(hadamard_rybczynski_drag_coefficient, (0.1, 0.5), (0.1f, 0.5f));
    /* Keep the terminal Reynolds number within the creeping-flow range. */
    BOTH(hadamard_rybczynski_terminal_velocity, (1e-05, 2650.0, 1000.0, 0.001, 0.0005, 9.81), (1e-05f, 2650.0f, 1000.0f, 0.001f, 0.0005f, 9.81f));
    BOTH(holzer_sommerfeld_drag_coefficient, (10.0, 0.8, 0.8), (10.0f, 0.8f, 0.8f));
    BOTH(tran_cong_drag_coefficient, (10.0, 1.0, 0.9), (10.0f, 1.0f, 0.9f));
#define DRAG(name) BOTH(name##_drag_coefficient, (1e-38), (1.0000000031710769e-30f))
    DRAG(stokes); DRAG(oseen); DRAG(schiller_naumann); DRAG(clift_gauvin);
    DRAG(haider_levenspiel); DRAG(morrison); DRAG(cheng); DRAG(khan_richardson);
    DRAG(swamee_ojha); DRAG(rouse);
#undef DRAG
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
    for (int32_t law = RM_FLUIDPARTICLES_LAW_STOKES; law <= RM_FLUIDPARTICLES_LAW_GANSER; ++law) {
        BOTH(drag_coefficient, (law, law < 10 ? (double)NAN : 0.7, 0.01), (law, law < 10 ? NAN : 0.7f, 0.009999999776482582f));
    }
    RUN(double, rm_fluidparticles_terminal_velocity, (schiller, NULL, 1e-06, 2650.0, 1000.0, 0.001, 9.80665, 1000.0));
    RUN(float, rm_fluidparticles_terminal_velocity_f32, (schiller_f32, NULL, 9.999999974752427e-07f, 2650.0f, 1000.0f, 0.0010000000474974513f, 9.806650161743164f, 1000.0f));
}
/* Given caller storage, errors describe it and success clears every byte. */
static void error_details(void) {
    rm_fluidparticles_error_detail detail;
    const unsigned char *bytes = (const unsigned char *)&detail;
    double out = 0.0;
    int cleared = 1;
    check("detail size", sizeof(detail) == 208);
    check("detail code offset", offsetof(rm_fluidparticles_error_detail, code) == 0);
    check("detail set offset", offsetof(rm_fluidparticles_error_detail, set) == 4);
    check("detail expected offset", offsetof(rm_fluidparticles_error_detail, expected) == 8);
    check("detail found offset", offsetof(rm_fluidparticles_error_detail, found) == 16);
    check("detail index offset", offsetof(rm_fluidparticles_error_detail, index) == 24);
    check("detail expected value offset", offsetof(rm_fluidparticles_error_detail, expected_value) == 32);
    check("detail found value offset", offsetof(rm_fluidparticles_error_detail, found_value) == 40);
    check("detail field offset", offsetof(rm_fluidparticles_error_detail, field) == 48);
    check("detail reason offset", offsetof(rm_fluidparticles_error_detail, reason) == 80);
    check("detail range status", rm_fluidparticles_stokes_drag_coefficient(2.0, &out, &detail) == 258);
    check("detail range", detail.code == 258 && detail.set == 0 && strcmp(detail.field, "re") == 0 && detail.reason[0] != '\0');
    check("detail null status", rm_fluidparticles_archimedes_number(1e-4, 2650.0, 1000.0, 1e-3, 9.81, NULL, &detail) == 1541);
    check("detail null field", detail.code == 1541 && strcmp(detail.field, "out") == 0);
    check("detail success", rm_fluidparticles_stokes_drag_coefficient(0.5, &out, &detail) == 0);
    for (size_t i = 0; i < sizeof(detail); ++i) { if (bytes[i] != 0) { cleared = 0; } }
    check("detail cleared", cleared);
}
int main(void) {
    static const char *const names[] = {"ok", "invalid_input", "out_of_range", "no_value", "no_convergence", "null_pointer", "panic", "unknown_error"};
    valid_scalars(); contract(); contract_f32();
    error_details(); new_scalars();
    check("error kind", rm_fluidparticles_error_kind(258) == 2);
    check("range name", strcmp(rm_fluidparticles_error_kind_name(258), "out_of_range") == 0);
    for (int32_t i = 0; i < 8; ++i) { check(names[i], strcmp(rm_fluidparticles_error_kind_name(i), names[i]) == 0); }
    check("unknown", strcmp(rm_fluidparticles_error_kind_name(99), "unknown") == 0);
    check("version", rm_fluidparticles_version()[0] != '\0');
    (void)printf("%d checks\n", checks);
    return failures;
}
