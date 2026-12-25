/* Test implementation of the fixture replay; only harness.c includes it. */
#ifndef FLUIDPARTICLES_XLL_TEST_REPLAY_H
#define FLUIDPARTICLES_XLL_TEST_REPLAY_H

#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"

/* Given native R records, replay registered f64 UDFs with exact result bits. */
#include <stdlib.h>
#include "ricemath_fluidparticles.h"
#include "xll_law.h"

#define ARGS_UNARY a[0]
static const XLOPER12 *call_UNARY(FARPROC address, const double *a) {
  XLOPER12 *(WINAPI *call)(double) = NULL;
  memcpy((void *)&call, (const void *)&address, sizeof call); return call(a[0]);
}
#define ARGS_BINARY a[0], a[1]
static const XLOPER12 *call_BINARY(FARPROC address, const double *a) {
  XLOPER12 *(WINAPI *call)(double, double) = NULL;
  memcpy((void *)&call, (const void *)&address, sizeof call); return call(a[0], a[1]);
}
#define ARGS_TERNARY a[0], a[1], a[2]
static const XLOPER12 *call_TERNARY(FARPROC address, const double *a) {
  XLOPER12 *(WINAPI *call)(double, double, double) = NULL;
  memcpy((void *)&call, (const void *)&address, sizeof call); return call(a[0], a[1], a[2]);
}
#define ARGS_QUATERNARY a[0], a[1], a[2], a[3]
static const XLOPER12 *call_QUATERNARY(FARPROC address, const double *a) {
  XLOPER12 *(WINAPI *call)(double, double, double, double) = NULL;
  memcpy((void *)&call, (const void *)&address, sizeof call); return call(a[0], a[1], a[2], a[3]);
}
#define ARGS_QUINARY a[0], a[1], a[2], a[3], a[4]
static const XLOPER12 *call_QUINARY(FARPROC address, const double *a) {
  XLOPER12 *(WINAPI *call)(double, double, double, double, double) = NULL;
  memcpy((void *)&call, (const void *)&address, sizeof call); return call(a[0], a[1], a[2], a[3], a[4]);
}
#define ARGS_SENARY a[0], a[1], a[2], a[3], a[4], a[5]
static const XLOPER12 *call_SENARY(FARPROC address, const double *a) {
  XLOPER12 *(WINAPI *call)(double, double, double, double, double, double) = NULL;
  memcpy((void *)&call, (const void *)&address, sizeof call); return call(a[0], a[1], a[2], a[3], a[4], a[5]);
}
#define ARGS_LAW3 (int32_t)a[0], a[1], a[2]
#define call_LAW3 call_TERNARY
#define ARGS_LAW4 law_drag, &(law_context){(int32_t)a[0], a[1], 0}, a[2], a[3]
#define call_LAW4 call_QUATERNARY
#define ARGS_LAW7 (int32_t)a[0], a[1], a[2], a[3], a[4], a[5], a[6]
static const XLOPER12 *call_LAW7(FARPROC address, const double *a) {
  XLOPER12 *(WINAPI *call)(double, double, double, double, double, double, double) = NULL;
  memcpy((void *)&call, (const void *)&address, sizeof call); return call(a[0], a[1], a[2], a[3], a[4], a[5], a[6]);
}
#define UDF(name, id, shape, help) \
  static int32_t core_##name(const double *a, double *out) { return rm_fluidparticles_##name(ARGS_##shape, out, NULL); }
#include "udf_list.h"
#undef UDF
typedef struct {
  const char *name;
  int32_t (*core)(const double *, double *);
  const XLOPER12 *(*call)(FARPROC, const double *);
  const char *type;
} replay_row;
#define TYPE_UNARY "QB$"
#define TYPE_BINARY "QBB$"
#define TYPE_TERNARY "QBBB$"
#define TYPE_QUATERNARY "QBBBB$"
#define TYPE_QUINARY "QBBBBB$"
#define TYPE_SENARY "QBBBBBB$"
#define TYPE_LAW3 "QBBB$"
#define TYPE_LAW4 "QBBBB$"
#define TYPE_LAW7 "QBBBBBBB$"
#define UDF(name, id, shape, help) {#name, core_##name, call_##shape, TYPE_##shape},
static const replay_row replay_rows[] = {
#include "udf_list.h"
};
#undef UDF
static uint64_t number_bits(double value) {
  uint64_t bits = 0;
  memcpy(&bits, &value, sizeof bits);
  return bits;
}
static int same_result(const XLOPER12 *actual, int32_t status, uint64_t bits) {
  const int32_t kind = rm_fluidparticles_error_kind(status);
  if (actual == NULL) { return 0; }
  if (status == 0) { return actual->xltype == xltypeNum && number_bits(actual->val.num) == bits; }
  const int error = kind == RM_FLUIDPARTICLES_INVALID_INPUT || kind == RM_FLUIDPARTICLES_NO_VALUE ? xlerrNum : xlerrValue;
  return actual->xltype == xltypeErr && actual->val.err == error;
}
static const replay_row *lookup(const char *name) {
  for (uint64_t i = 0; i < sizeof replay_rows / sizeof replay_rows[0]; ++i) {
    if (strcmp(name, replay_rows[i].name) == 0) { return &replay_rows[i]; }
  }
  return NULL;
}
/* Independent required exports: deleting a UDF row must fail by name. */
static unsigned coverage(void) {
  static const char *const required[] = {
    "particle_reynolds_number", "packed_bed_reynolds_number", "archimedes_number",
    "stokes_drag_coefficient", "oseen_drag_coefficient", "schiller_naumann_drag_coefficient",
    "clift_gauvin_drag_coefficient", "haider_levenspiel_drag_coefficient", "morrison_drag_coefficient",
    "cheng_drag_coefficient", "khan_richardson_drag_coefficient", "swamee_ojha_drag_coefficient",
    "rouse_drag_coefficient", "haider_levenspiel_shape_drag_coefficient", "ganser_drag_coefficient",
    "ergun_minimum_fluidization_reynolds", "wen_yu_minimum_fluidization_reynolds", "chitester_minimum_fluidization_reynolds",
    "grace_minimum_fluidization_reynolds", "richardson_zaki_exponent", "garside_al_dibouni_exponent",
    "rowe_exponent", "hindered_settling_velocity", "expanded_bed_voidage",
    "ergun_pressure_gradient", "kta_pressure_gradient", "kozeny_carman_pressure_gradient",
    "ergun_superficial_velocity", "stokes_relaxation_time", "stokes_transient_velocity",
    "stokes_transient_distance", "stokes_terminal_velocity", "drag_coefficient",
    "settling_velocity", "francis_wall_factor", "haberman_sayre_wall_factor",
    "munroe_wall_factor", "di_felice_wall_factor", "dimensionless_diameter",
    "dimensionless_velocity", "stokes_number", "ferguson_church_dimensionless_velocity",
    "hadamard_rybczynski_factor", "hadamard_rybczynski_drag_coefficient", "hadamard_rybczynski_terminal_velocity",
    "holzer_sommerfeld_drag_coefficient", "tran_cong_drag_coefficient",
    "power_law_particle_reynolds_number",
    "power_law_drag_coefficient_amu",
    "power_law_drag_coefficient_kmy",
    "power_law_terminal_velocity_amu",
    "power_law_terminal_velocity_kmy",
    "gravity_yield_number",
    "eotvos_number",
    "morton_number",
    "mendelson_bubble_velocity",
    "davies_taylor_bubble_velocity",
    "bubble_drag_coefficient_tomiyama_clean",
    "bubble_drag_coefficient_tomiyama_contaminated",
    "distorted_drag_coefficient_ishii_zuber",
    "grace_terminal_velocity",
    "random_bed_voidage_jeschar",
    "random_bed_voidage_dixon",
    "almedeij_drag_coefficient",
    "ceylan_drag_coefficient",
    "engelund_hansen_drag_coefficient",
    "graf_drag_coefficient",
    "mikhailov_freire_drag_coefficient",
    "wen_yu_voidage_inertial",
    "wen_yu_voidage_viscous",
    "fluidized_bed_pressure_drop",
    "bed_height_at_voidage",
    "richardson_minimum_fluidization_reynolds",
    "saxena_vogel_minimum_fluidization_reynolds",
    "babu_minimum_fluidization_reynolds",
    "thonglimp_minimum_fluidization_reynolds",
    "terminal_reynolds_number",
  };
  unsigned missing = 0;
  for (uint64_t i = 0; i < sizeof required / sizeof required[0]; ++i) {
    if (lookup(required[i]) == NULL) {
      (void)fprintf(stderr, "Missing UDF for rm_fluidparticles_%s\n", required[i]);
      ++missing;
    }
  }
  return missing;
}
static int decode(const char *text, uint64_t *bits) {
  char *end = NULL;
  if (strlen(text) != 16 || strspn(text, "0123456789abcdefABCDEF") != 16) { return 0; }
  *bits = strtoull(text, &end, 16);
  return *end == '\0';
}
static int replay_record(HMODULE module, char **cells) {
  const replay_row *entry = lookup(cells[2]);
  if (entry == NULL) { return -1; }
  double args[7] = {0};
  uint64_t count = 0;
  char *context = NULL;
  for (const char *v = strtok_s(cells[4], ",", &context); v != NULL; v = strtok_s(NULL, ",", &context)) {
    uint64_t bits = 0;
    if (count == 7 || !decode(v, &bits)) { return 0; }
    memcpy(&args[count], &bits, sizeof bits);
    ++count;
  }
  if (count != strlen(entry->type) - 2) { return 0; }
  char *end = NULL;
  const long status = strtol(cells[5], &end, 10);
  if (*end != '\0' || status < 0) { return 0; }
  uint64_t expected = 0;
  if (status == 0 ? !decode(cells[6], &expected) : strcmp(cells[6], "-") != 0) { return 0; }
  FARPROC address = NULL;
  char procedure[128] = {0};
  (void)snprintf(procedure, sizeof procedure, "xll_%s", cells[2]);
  address = GetProcAddress(module, procedure);
  return address != NULL && same_result(entry->call(address, args), (int32_t)status, expected);
}
static uint64_t columns(char *line, char **cells) {
  char *context = NULL;
  uint64_t count = 0;
  for (char *v = strtok_s(line, "\t\r\n", &context); v != NULL && count < 9; v = strtok_s(NULL, "\t\r\n", &context)) { cells[count++] = v; }
  return count;
}
static int record_match(HMODULE module, char **cells) {
  if (strcmp(cells[1], "f32") == 0) { return -2; }
  return strcmp(cells[1], "f64") == 0 ? replay_record(module, cells) : 0;
}
static unsigned replay(HMODULE module, const char *path) {
  FILE *file = path == NULL ? NULL : fopen(path, "r");
  if (file == NULL) { (void)fprintf(stderr, "Missing results file\n"); return 1; }
  char line[2048] = {0};
  unsigned total = 0;
  unsigned checked = 0;
  unsigned skipped = 0;
  unsigned differences = 0;
  unsigned long end_count = 0;
  int ended = 0;
  while (fgets(line, sizeof line, file) != NULL) {
    if (strncmp(line, "END ", 4) == 0) {
      char *end = NULL;
      end_count = strtoul(line + 4, &end, 10);
      differences += (unsigned)(ended || strspn(end, "\r\n") != strlen(end));
      ended = 1;
      continue;
    }
    char *cells[9] = {0};
    const uint64_t count = columns(line, cells);
    ++total;
    if (ended || count != 8 || strcmp(cells[0], "R") != 0) { ++differences; continue; }
    const int match = record_match(module, cells);
    if (match == -2) { continue; }
    if (match < 0) { ++skipped; continue; }
    ++checked;
    if (!match) {
      if (differences < 10) { (void)fprintf(stderr, "%s %s: replay differs\n", cells[2], cells[3]); }
      ++differences;
    }
  }
  const int read_error = ferror(file);
  (void)fclose(file);
  if (read_error || !ended || total != end_count || checked == 0) { ++differences; }
  (void)printf("XLL replay: %u f64 rows, %u unregistered, %u differences (%u total records)\n", checked, skipped, differences, total);
  return differences;
}

#endif
