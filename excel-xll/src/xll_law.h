/* A drag law chosen by a law code and a sphericity: the callback of the terminal Reynolds number. */
#ifndef FLUIDPARTICLES_XLL_LAW_H
#define FLUIDPARTICLES_XLL_LAW_H

#include <math.h>
#include <stdint.h>
#include "ricemath_fluidparticles.h"

typedef struct { int32_t law; double shape; } law_context;
/* The drag of the chosen law at re; a failure gives NaN, so the error never crosses the C call. */
// cppcheck-suppress constParameterCallback ; the C callback type takes a non-const context
static double law_drag(double re, void *context) {
  const law_context *chosen = context;
  double output = 0;
  return rm_fluidparticles_drag_coefficient(chosen->law, chosen->shape, re, &output, NULL) == 0 ? output : (double)NAN;
}

#endif
