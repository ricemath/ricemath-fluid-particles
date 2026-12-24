#include "ricemath_fluid_particles_uncertain.h"
#include <stdio.h>

static int show(const char *label, double re, double re_sd) {
    double plain = 0.0;
    rm_measured_out out = {0.0, 0.0, 0};
    rm_measured input;
    input.value = re;
    input.std_dev = re_sd;
    if (rm_fluidparticles_stokes_drag_coefficient(re, &plain, NULL) != 0) { return 1; }
    if (rm_fluidparticles_stokes_drag_coefficient_u(input, &out, NULL) != 0) { return 1; }
    /* Status 0 can still carry a note: always read it. */
    (void)printf("%s: plain=%.6g value=%.6g std_dev=%.6g note=%d (%s)\n", label, plain,
        out.value, out.std_dev, (int)out.note, out.note == 0 ? "none" : rm_fluidparticles_note_text(out.note));
    return 0;
}

int main(void) {
    const double values[1] = {0.5};
    const double std_devs[1] = {0.0005};
    double gradient[1] = {0.0};
    rm_measured_out out = {0.0, 0.0, 0};
    if (show("ordinary", 0.5, 0.0005) != 0) { return 1; }
    if (show("near limit", 0.99, 0.01) != 0) { return 1; }
    if (rm_fluidparticles_stokes_drag_coefficient_propagate(values, std_devs, NULL, &out, gradient, NULL) != 0) { return 1; }
    (void)printf("propagate: value=%.6g std_dev=%.6g gradient=%.6g\n", out.value, out.std_dev, gradient[0]);
    return 0;
}
