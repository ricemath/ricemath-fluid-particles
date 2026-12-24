/* Given the optional header and the C library, these calls check the measured exports in C99. */
#include "ricemath_fluid_particles_uncertain.h"
#include <math.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
static int failures = 0;
static void check(const char *label, int condition) {
    if (!condition) {
        (void)printf("FAIL: %s\n", label);
        failures = 1;
    }
}
static int same64(double a, double b) {
    uint64_t x;
    uint64_t y;
    (void)memcpy(&x, &a, sizeof x);
    (void)memcpy(&y, &b, sizeof y);
    return x == y;
}
static int same32(float a, float b) {
    uint32_t x;
    uint32_t y;
    (void)memcpy(&x, &a, sizeof x);
    (void)memcpy(&y, &b, sizeof y);
    return x == y;
}
static int close_to(double a, double b) { return fabs(a - b) <= (1e-12 * fabs(b)) + 1e-300; }
static void sentinel(rm_measured_out *o) {
    o->value = -17.0;
    o->std_dev = -18.0;
    o->note = -19;
}
static int untouched(const rm_measured_out *o) { return o->value == -17.0 && o->std_dev == -18.0 && o->note == -19; }
static rm_measured mk(double v, double s) {
    rm_measured m;
    m.value = v;
    m.std_dev = s;
    return m;
}
static rm_measured_f32 mk32(float v, float s) {
    rm_measured_f32 m;
    m.value = v;
    m.std_dev = s;
    return m;
}

static void plain_parity(void) {
    double plain = 0.0;
    float plain32 = 0.0F;
    rm_measured_out o;
    rm_measured_out_f32 o32;
    check("plain", rm_fluidparticles_stokes_drag_coefficient(0.5, &plain, NULL) == 0);
    check("plain32", rm_fluidparticles_stokes_drag_coefficient_f32(0.5F, &plain32, NULL) == 0);
    check("u status", rm_fluidparticles_stokes_drag_coefficient_u(mk(0.5, 0.0), &o, NULL) == 0);
    check("u bits", same64(o.value, plain));
    check("u exact sd", o.std_dev == 0.0 && o.note == 0);
    check("f32_u status", rm_fluidparticles_stokes_drag_coefficient_f32_u(mk32(0.5F, 0.0F), &o32, NULL) == 0);
    check("f32_u bits", same32(o32.value, plain32));
    check("f32_u exact sd", o32.std_dev == 0.0F && o32.note == 0);
    check("u sd", rm_fluidparticles_stokes_drag_coefficient_u(mk(0.5, 0.0005), &o, NULL) == 0 && close_to(o.std_dev, 0.048));
    {
        double r = 0.0;
        check("four inputs plain", rm_fluidparticles_particle_reynolds_number(0.1, 0.001, 1000.0, 0.001, &r, NULL) == 0);
        check("four inputs status", rm_fluidparticles_particle_reynolds_number_u(mk(0.1, 0.0), mk(0.001, 0.0), mk(1000.0, 0.0), mk(0.001, 0.0), &o, NULL) == 0);
        check("four inputs bits", same64(o.value, r) && o.std_dev == 0.0 && o.note == 0);
    }
}

static void notes(void) {
    rm_measured_out o;
    rm_measured_out_f32 o32;
    sentinel(&o);
    check("near limit status", rm_fluidparticles_stokes_drag_coefficient_u(mk(0.99, 0.01), &o, NULL) == 0);
    check("near limit note", o.note == RM_FLUIDPARTICLES_NOTE_NEAR_LIMIT + 256);
    check("near limit value", close_to(o.value, 24.0 / 0.99 * 4.0 / 4.0) || o.value > 0.0);
    check("note text", strncmp(rm_fluidparticles_note_text(o.note), "near_limit", 10) == 0);
    check("f32 near limit", rm_fluidparticles_stokes_drag_coefficient_f32_u(mk32(0.99F, 0.01F), &o32, NULL) == 0 && o32.note == 257);
    check("ordinary note text", rm_fluidparticles_note_text(0)[0] == '\0');
}

static void errors(void) {
    rm_measured_out o;
    rm_measured_out_f32 o32;
    rm_fluidparticles_error_detail d;
    double plain = 0.0;
    int32_t st;
    sentinel(&o);
    memset(&d, 0, sizeof d);
    st = rm_fluidparticles_particle_reynolds_number_u(mk(0.1, 0.0), mk(0.001, -1.0), mk(1000.0, 0.0), mk(0.001, 0.0), &o, &d);
    check("bad std_dev status", (st & 255) == RM_FLUIDPARTICLES_BAD_STD_DEV && (st >> 8) == 2);
    check("bad std_dev field", strcmp(d.field, "std_dev") == 0 && d.code == st);
    check("bad std_dev memory", untouched(&o));
    sentinel(&o);
    st = rm_fluidparticles_stokes_drag_coefficient_u(mk(0.5, (double)NAN), &o, NULL);
    check("nan std_dev", (st & 255) == RM_FLUIDPARTICLES_BAD_STD_DEV && untouched(&o));
    st = rm_fluidparticles_stokes_drag_coefficient_u(mk(-1.0, 0.0), &o, &d);
    check("range status", st == rm_fluidparticles_stokes_drag_coefficient(-1.0, &plain, &d) && st != 0);
    check("range memory", untouched(&o));
    st = rm_fluidparticles_stokes_drag_coefficient_u(mk(0.5, 0.0), NULL, &d);
    check("null out", (st & 255) == 5 && (st >> 8) == 2);
    st = rm_fluidparticles_stokes_drag_coefficient_f32_u(mk32(0.5F, 0.0F), NULL, NULL);
    check("null out f32 no detail", (st & 255) == 5);
    o32.value = -17.0F;
    o32.std_dev = -18.0F;
    o32.note = -19;
    st = rm_fluidparticles_stokes_drag_coefficient_f32_u(mk32(0.5F, -1.0F), &o32, NULL);
    check("f32 bad std_dev", (st & 255) == 8 && o32.value == -17.0F && o32.note == -19);
    sentinel(&o);
    st = rm_fluidparticles_richardson_zaki_exponent_u(mk(0.2, 0.002), mk(0.0, 0.0), &o, &d);
    check("jump unavailable", (st & 255) == RM_FLUIDPARTICLES_UNAVAILABLE && untouched(&o));
}

#define WORKERS 4
#define LOOPS 3000
static int worker_failed[WORKERS];
static void *worker(void *arg) {
    const int *idp = (const int *)arg;
    int id = *idp;
    int k;
    for (k = 0; k < LOOPS; ++k) {
        double re = 0.1 + (0.1 * id);
        double plain = 0.0;
        double v[1];
        double s[1] = {0.0};
        double g[1];
        rm_measured_out o;
        rm_measured_out p;
        rm_measured_out bad;
        v[0] = re;
        (void)rm_fluidparticles_stokes_drag_coefficient(re, &plain, NULL);
        if (rm_fluidparticles_stokes_drag_coefficient_u(mk(re, 0.0), &o, NULL) != 0 || o.value != plain || o.note != 0) {
            worker_failed[id] = 1;
        }
        if (rm_fluidparticles_stokes_drag_coefficient_propagate(v, s, NULL, &p, g, NULL) != 0 || p.value != plain || !close_to(g[0], -24.0 / (re * re))) {
            worker_failed[id] = 1;
        }
        if ((rm_fluidparticles_stokes_drag_coefficient_u(mk(re, -1.0), &bad, NULL) & 255) != 8) {
            worker_failed[id] = 1;
        }
        if (strncmp(rm_fluidparticles_note_text(257), "near_limit", 10) != 0) {
            worker_failed[id] = 1;
        }
    }
    return NULL;
}

static void threads(void) {
    pthread_t t[WORKERS];
    static int ids[WORKERS] = {0, 1, 2, 3};
    int i;
    for (i = 0; i < WORKERS; ++i) {
        check("create", pthread_create(&t[i], NULL, worker, &ids[i]) == 0);
    }
    for (i = 0; i < WORKERS; ++i) {
        (void)pthread_join(t[i], NULL);
        check("worker", worker_failed[i] == 0);
    }
}

int main(void) {
    plain_parity();
    notes();
    errors();
    threads();
    if (failures == 0) {
        (void)printf("measured: ok\n");
    }
    return failures;
}
