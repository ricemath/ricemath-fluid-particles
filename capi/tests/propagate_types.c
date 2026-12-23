/* Given both headers in either order, the four measured types have the frozen layout (C99 and C++). */
#ifdef OTHER_FIRST
#include "other_measured.h"
#include "ricemath_fluid_particles_uncertain.h"
#else
#include "ricemath_fluid_particles_uncertain.h"
#include "other_measured.h"
#endif
#include <stddef.h>
typedef char size_measured[(sizeof(rm_measured) == 16) ? 1 : -1];
typedef char off_measured_sd[(offsetof(rm_measured, std_dev) == 8) ? 1 : -1];
typedef char size_out[(sizeof(rm_measured_out) == 24) ? 1 : -1];
typedef char off_out_sd[(offsetof(rm_measured_out, std_dev) == 8) ? 1 : -1];
typedef char off_out_note[(offsetof(rm_measured_out, note) == 16) ? 1 : -1];
typedef char size_f32[(sizeof(rm_measured_f32) == 8) ? 1 : -1];
typedef char off_f32_sd[(offsetof(rm_measured_f32, std_dev) == 4) ? 1 : -1];
typedef char size_out_f32[(sizeof(rm_measured_out_f32) == 12) ? 1 : -1];
typedef char off_out_f32_sd[(offsetof(rm_measured_out_f32, std_dev) == 4) ? 1 : -1];
typedef char off_out_f32_note[(offsetof(rm_measured_out_f32, note) == 8) ? 1 : -1];
int main(void) { return 0; }
