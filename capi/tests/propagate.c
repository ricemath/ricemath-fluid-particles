/* Given the uncertainty header and the C library, these calls check propagation in C99. */
#include "ricemath_fluid_particles_uncertain.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
static int failures = 0;
static void check(const char *label, int condition) {
    if (!condition) {
        (void)printf("FAIL: %s\n", label);
        failures = 1;
    }
}
static int close_to(double a, double b) { return fabs(a - b) <= (1e-12 * fabs(b)) + 1e-300; }
static void set_sentinel(rm_measured_out *o) {
    o->value = -17.0;
    o->std_dev = -18.0;
    o->note = -19;
}
static int untouched(const rm_measured_out *o) { return o->value == -17.0 && o->std_dev == -18.0 && o->note == -19; }

static void independent_and_exact(void) {
    const double v[1] = {0.5};
    const double s[1] = {0.0005};
    const double zero[1] = {0.0};
    rm_measured_out o;
    double g[1] = {0.0};
    set_sentinel(&o);
    check("stokes status", rm_fluidparticles_stokes_drag_coefficient_propagate(v, s, NULL, &o, g, NULL) == 0);
    check("stokes value", close_to(o.value, 48.0));
    check("stokes sd", close_to(o.std_dev, 0.048));
    check("stokes gradient", close_to(g[0], -96.0));
    check("stokes note", o.note == 0);
    set_sentinel(&o);
    check("exact status", rm_fluidparticles_stokes_drag_coefficient_propagate(v, zero, NULL, &o, NULL, NULL) == 0);
    check("exact sd", o.std_dev == 0.0 && o.note == 0);
}

static void correlation(void) {
    const double v[4] = {0.1, 0.001, 1000.0, 0.001};
    const double s[4] = {1e-4, 1e-6, 0.5, 1e-6};
    double c[16];
    double g[4];
    double var = 0.0;
    int i;
    int j;
    rm_measured_out ind;
    rm_measured_out cor;
    rm_measured_out nograd;
    for (i = 0; i < 16; ++i) {
        c[i] = (i / 4 == i % 4) ? 1.0 : 0.3;
    }
    check("ind", rm_fluidparticles_particle_reynolds_number_propagate(v, s, NULL, &ind, g, NULL) == 0);
    check("cor", rm_fluidparticles_particle_reynolds_number_propagate(v, s, c, &cor, g, NULL) == 0);
    for (i = 0; i < 4; ++i) {
        for (j = 0; j < 4; ++j) {
            var += g[i] * g[j] * s[i] * s[j] * c[(i * 4) + j];
        }
    }
    check("full correlated variance", close_to(cor.std_dev, sqrt(var)));
    check("correlated differs from independent", !close_to(cor.std_dev, ind.std_dev));
    check("no gradient", rm_fluidparticles_particle_reynolds_number_propagate(v, s, c, &nograd, NULL, NULL) == 0);
    check("same sd without gradient", nograd.std_dev == cor.std_dev && nograd.value == ind.value);
}

static void limits_and_jumps(void) {
    const double near_v[1] = {0.9995};
    const double nsd[1] = {0.001};
    const double rv[2] = {199.8, 0.0};
    const double rs[2] = {0.5, 0.001};
    const double jv[2] = {200.0, 0.1};
    const double js[2] = {2.0, 0.001};
    double g[2] = {-1.0, -1.0};
    rm_measured_out o;
    rm_measured_out base;
    rm_fluidparticles_error_detail d;
    int32_t st;
    check("near limit status", rm_fluidparticles_stokes_drag_coefficient_propagate(near_v, nsd, NULL, &o, NULL, NULL) == 0);
    check("near limit note", o.note == RM_FLUIDPARTICLES_NOTE_NEAR_LIMIT + 256);
    check("corner status", rm_fluidparticles_richardson_zaki_exponent_propagate(rv, rs, NULL, &o, g, NULL) == 0);
    check("corner note", o.note == RM_FLUIDPARTICLES_NOTE_NEAR_LIMIT + 256 && o.std_dev > 0.0 && isfinite(g[0]));
    set_sentinel(&base);
    g[0] = -5.0;
    g[1] = -5.0;
    st = rm_fluidparticles_richardson_zaki_exponent_propagate(jv, js, NULL, &base, g, &d);
    check("jump error", (st & 255) == RM_FLUIDPARTICLES_UNAVAILABLE);
    check("jump leaves outputs", untouched(&base) && g[0] == -5.0 && g[1] == -5.0);
}

static void errors_are_atomic(void) {
    const double ok[1] = {0.5};
    const double bad_sd[3][1] = {{-1.0}, {INFINITY}, {NAN}};
    const double sd[1] = {0.001};
    const double bad_nominal[1] = {-1.0};
    const double c[1] = {2.0};
    double g[1] = {-5.0};
    double plain = 0.0;
    rm_measured_out o;
    rm_fluidparticles_error_detail d;
    int i;
    int32_t st;
    int32_t plain_st;
    for (i = 0; i < 3; ++i) {
        set_sentinel(&o);
        st = rm_fluidparticles_stokes_drag_coefficient_propagate(ok, bad_sd[i], NULL, &o, g, &d);
        check("bad std_dev", (st & 255) == RM_FLUIDPARTICLES_BAD_STD_DEV && st == d.code);
        check("bad std_dev field", strcmp(d.field, "std_dev") == 0);
        check("bad std_dev atomic", untouched(&o) && g[0] == -5.0);
    }
    set_sentinel(&o);
    plain_st = rm_fluidparticles_stokes_drag_coefficient(bad_nominal[0], &plain, NULL);
    st = rm_fluidparticles_stokes_drag_coefficient_propagate(bad_nominal, sd, NULL, &o, g, NULL);
    check("plain nominal error", st == plain_st && st != 0 && untouched(&o) && g[0] == -5.0);
    st = rm_fluidparticles_stokes_drag_coefficient_propagate(ok, sd, c, &o, g, NULL);
    check("bad correlation", (st & 255) == RM_FLUIDPARTICLES_BAD_CORRELATION && untouched(&o));
    st = rm_fluidparticles_stokes_drag_coefficient_propagate(NULL, sd, NULL, &o, g, NULL);
    check("null values", (st & 255) == RM_FLUIDPARTICLES_NULL_POINTER && untouched(&o));
    st = rm_fluidparticles_stokes_drag_coefficient_propagate(ok, NULL, NULL, &o, g, NULL);
    check("null std_devs", (st & 255) == RM_FLUIDPARTICLES_NULL_POINTER && untouched(&o));
    st = rm_fluidparticles_stokes_drag_coefficient_propagate(ok, sd, NULL, NULL, g, NULL);
    check("null out", (st & 255) == RM_FLUIDPARTICLES_NULL_POINTER && g[0] == -5.0);
}

static void single_precision_and_notes(void) {
    const float v[1] = {0.5F};
    const float s[1] = {0.0005F};
    rm_measured_out_f32 o;
    float g[1] = {0.0F};
    float plain = 0.0F;
    uint32_t bits_a = 0;
    uint32_t bits_b = 1;
    check("f32 status", rm_fluidparticles_stokes_drag_coefficient_propagate_f32(v, s, NULL, &o, g, NULL) == 0);
    check("f32 plain status", rm_fluidparticles_stokes_drag_coefficient_f32(0.5F, &plain, NULL) == 0);
    (void)memcpy(&bits_a, &plain, sizeof bits_a);
    (void)memcpy(&bits_b, &o.value, sizeof bits_b);
    check("f32 plain bits", bits_a == bits_b);
    check("f32 sd", fabsf(o.std_dev - 0.048F) < 1e-6F && o.note == 0);
    check("note 0 text", rm_fluidparticles_note_text(0) != NULL && rm_fluidparticles_note_text(0)[0] == '\0');
    check("near_limit text", strncmp(rm_fluidparticles_note_text(257), "near_limit", 10) == 0);
    check("unavailable text", strncmp(rm_fluidparticles_note_text(2), "unavailable", 11) == 0);
}

int main(void) {
    independent_and_exact();
    correlation();
    limits_and_jumps();
    errors_are_atomic();
    single_precision_and_notes();
    if (failures == 0) {
        (void)printf("propagate: ok\n");
    }
    return failures;
}
