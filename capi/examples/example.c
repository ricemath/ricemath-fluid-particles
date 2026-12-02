#include "ricemath_fluidparticles.h"
#include <math.h>
#include <stdio.h>

static double schiller_naumann(double re, void *ctx) {
    double cd = 0.0;
    (void)ctx;
    return rm_fluidparticles_schiller_naumann_drag_coefficient(re, &cd, NULL) == 0
        ? cd : (double)NAN;
}

int main(void) {
    const double diameter = 1e-4;
    const double rho_particle = 2650.0;
    const double rho_fluid = 1000.0;
    const double mu = 1e-3;
    const double g = 9.81;
    double out = 0.0;
    float out_f32 = 0.0f;
    int32_t status;
    rm_fluidparticles_error_detail detail;
    if (rm_fluidparticles_stokes_drag_coefficient(0.5, &out, NULL) != 0) { return 1; }
    (void)printf("Stokes Cd: %.15g\n", out);
    if (rm_fluidparticles_archimedes_number(diameter, rho_particle, rho_fluid, mu, g, &out, NULL) != 0) { return 1; }
    (void)printf("Archimedes number: %.15g\n", out);
    if (rm_fluidparticles_settling_velocity(RM_FLUIDPARTICLES_LAW_SCHILLER_NAUMANN,
            1.0, diameter, rho_particle, rho_fluid, mu, g, &out, NULL) != 0) { return 1; }
    (void)printf("Settling velocity: %.15g m/s\n", out);
    if (rm_fluidparticles_stokes_terminal_velocity(diameter, rho_particle, rho_fluid, mu, g, &out, NULL) != 0) { return 1; }
    (void)printf("Stokes terminal velocity: %.15g m/s\n", out);
    if (rm_fluidparticles_terminal_velocity(schiller_naumann, NULL, diameter,
            rho_particle, rho_fluid, mu, g, 1000.0, &out, NULL) != 0) { return 1; }
    (void)printf("Callback terminal velocity: %.15g m/s\n", out);
    if (rm_fluidparticles_ergun_pressure_gradient(1e-3, 0.4, 0.01, 1000.0, 1e-3, &out, NULL) != 0) { return 1; }
    (void)printf("Ergun pressure gradient: %.15g Pa/m\n", out);
    if (rm_fluidparticles_settling_velocity_f32(RM_FLUIDPARTICLES_LAW_SCHILLER_NAUMANN,
            1.0f, (float)diameter, (float)rho_particle, (float)rho_fluid,
            (float)mu, (float)g, &out_f32, NULL) != 0) { return 1; }
    (void)printf("Settling velocity f32: %.6g m/s\n", (double)out_f32);
    status = rm_fluidparticles_stokes_drag_coefficient(2.0, &out, &detail);
    (void)printf("Stokes at Re=2: status=%d kind=%d name=%s position=%d field=%s reason=%s\n",
        (int)status, (int)rm_fluidparticles_error_kind(status),
        rm_fluidparticles_error_kind_name(status), (int)((status >> 8) - 1),
        detail.field, detail.reason);
    return 0;
}
