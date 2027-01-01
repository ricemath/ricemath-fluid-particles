/* Given the XLL, opening it registers every UDF; calls preserve C result bits. */
#include <float.h>
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include "xll_abi.h"
#include "ricemath_fluidparticles.h"

#include "replay.h"
#include "udf_u.h"

static unsigned failures;
static unsigned registrations;
static unsigned frees;
static int reject_registration;
static XCHAR module_name[] = {3, 'x', 'l', 'l'};
typedef struct { const char *procedure; const char *name; const char *help; unsigned seen; } row;
#define UDF(name, id, shape, help) {"xll_" #name, "FLUIDPARTICLES." #id, help, 0},
static row rows[] = {
#include "udf_list.h"
};
#undef UDF
typedef struct { const char *procedure; const char *name; const char *type; const char *arguments; const char *help; unsigned seen; } row_u;
#define UREG(name, id, type, names, help) {"xll_" #name "_u", "FLUIDPARTICLES." #id "_U", type, names, help, 0},
#define UDF(name, id, shape, help) UREG_##shape(name, id, help)
static row_u rows_u[] = {
#include "udf_list.h"
};
#undef UDF
#undef UREG
static void check(int condition) {
  if (!condition) { ++failures; (void)fprintf(stderr, "Check failed\n"); }
}
static int text_equal(const XLOPER12 *value, const char *text) {
  const uint64_t length = strlen(text);
  if (value->xltype != xltypeStr || value->val.str == NULL ||
      (uint64_t)value->val.str[0] != length) { return 0; }
  for (uint64_t index = 0; index < length; ++index) {
    if (value->val.str[index + 1] != (XCHAR)(unsigned char)text[index]) { return 0; }
  }
  return 1;
}
/* Given a registration call, count the _U row it matches and check its type, name, arguments and help. */
static unsigned match_u(XLOPER12 **args) {
  unsigned matched = 0;
  for (uint64_t index = 0; index < sizeof rows_u / sizeof rows_u[0]; ++index) {
    if (!text_equal(args[1], rows_u[index].procedure)) { continue; }
    ++matched;
    ++rows_u[index].seen;
    check(text_equal(args[2], rows_u[index].type) && text_equal(args[3], rows_u[index].name));
    check(text_equal(args[9], rows_u[index].help) && text_equal(args[4], rows_u[index].arguments));
  }
  return matched;
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result) {
  if (function == xlGetName && count == 0 && result != NULL) {
    result->xltype = xltypeStr;
    result->val.str = module_name;
    return xlretSuccess;
  }
  if (function == xlFree && count == 1 && args != NULL) { ++frees; return xlretSuccess; }
  if (function == xlCoerce && (count == 1 || count == 2) && args != NULL && result != NULL) {
    *result = *args[0];
    return xlretSuccess;
  }
  if (function != xlfRegister || count != 11 || args == NULL || result == NULL) { return 1; }
  ++registrations;
  check(text_equal(args[0], "xll"));
  check(args[4]->xltype == xltypeStr && args[5]->xltype == xltypeNum && args[5]->val.num == 1);
  check(text_equal(args[6], "ricemath fluidparticles"));
  check(text_equal(args[7], "") && text_equal(args[8], ""));
  check(text_equal(args[10], "Inputs follow the C API order; units are given in function help."));
  unsigned matched = 0;
  for (uint64_t index = 0; index < sizeof rows / sizeof rows[0]; ++index) {
    if (text_equal(args[1], rows[index].procedure)) {
      const replay_row *entry = &replay_rows[index];
      check(text_equal(args[2], entry->type));
      ++matched;
      ++rows[index].seen;
      check(text_equal(args[3], rows[index].name) && text_equal(args[9], rows[index].help));
    }
  }
  if (text_equal(args[1], "xll_version")) {
    check(text_equal(args[2], "Q$") && text_equal(args[3], "FLUIDPARTICLES.VERSION"));
    check(text_equal(args[4], "") && text_equal(args[9], "Version text of the C library."));
    ++matched;
  }
  matched += match_u(args);
  check(matched == 1);
  result->xltype = xltypeNum;
  result->val.num = (double)registrations;
  return reject_registration != 0 ? 1 : xlretSuccess;
}
static FARPROC symbol(HMODULE module, const char *name) {
  FARPROC result = GetProcAddress(module, name);
  check(result != NULL);
  return result;
}
static void check_error(const XLOPER12 *actual, int error) {
  check(actual != NULL && actual->xltype == xltypeErr && actual->val.err == error);
}
static void check_law(const replay_row *dispatch, FARPROC address, double *a) {
  if (strcmp(dispatch->name, "drag_coefficient") == 0 || strcmp(dispatch->name, "terminal_reynolds_number") == 0 || strlen(dispatch->type) == 9) {
    const double invalid[] = {-1, 0.5, 12, 1e300, NAN, INFINITY};
    const double saved = a[0];
    for (uint64_t i = 0; i < sizeof invalid / sizeof invalid[0]; ++i) {
      a[0] = invalid[i]; check_error(dispatch->call(address, a), xlerrNum);
    }
    a[0] = saved;
  }
}
/* Valid inputs of the X34 functions, whose domains exclude the shared defaults. */
typedef struct { const char *name; double a[6]; } sample;
static const sample samples[] = {
  {"power_law_particle_reynolds_number", {0.01, 0.002, 1000, 0.5, 0.6}},
  {"power_law_terminal_velocity_amu", {0.001, 2500, 1000, 1, 0.5, 9.81}},
  {"power_law_terminal_velocity_kmy", {0.001, 2500, 1000, 1, 0.5, 9.81}},
  {"gravity_yield_number", {5, 0.01, 2500, 1000, 9.81}},
  {"eotvos_number", {0.004, 1.2, 998, 0.072, 9.81}},
  {"morton_number", {1.2, 998, 0.001, 0.072, 9.81}},
  {"grace_terminal_velocity", {0.002, 1.2, 998, 0.001, 0.072, 9.81}},
  {"fluidized_bed_pressure_drop", {1, 0.4, 2650, 1000, 9.81}},
  {"terminal_reynolds_number", {2, 1, 100, 1000}},
};
static void sample_inputs(const char *name, double *a) {
  for (uint64_t i = 0; i < sizeof samples / sizeof samples[0]; ++i) {
    if (strcmp(name, samples[i].name) == 0) { memcpy(a, samples[i].a, sizeof samples[i].a); }
  }
}
/* A one-argument drag function: zero and negative are invalid, a tiny value is invalid or below the range, and above 1e6 is out of range. */
static void check_drag_limits(const replay_row *dispatch, FARPROC address, uint64_t count) {
  if (count != 1 || strstr(dispatch->name, "drag_coefficient") == NULL || strstr(dispatch->name, "distorted") != NULL) { return; }
  /* Ceylan has a lower Reynolds limit of 0.1, so a tiny value is out of range, not invalid. */
  const int tiny = strcmp(dispatch->name, "ceylan_drag_coefficient") == 0 ? xlerrValue : xlerrNum;
  check_error(dispatch->call(address, (double[]){0}), xlerrNum);
  check_error(dispatch->call(address, (double[]){-1}), xlerrNum);
  check_error(dispatch->call(address, (double[]){DBL_MIN}), tiny);
  check_error(dispatch->call(address, (double[]){1000001}), xlerrValue);
}
static void check_udf(HMODULE module, const row *entry) {
  const unsigned before = failures;
  const replay_row *dispatch = lookup(entry->procedure + 4);
  FARPROC address = symbol(module, entry->procedure);
  if (address == NULL || dispatch == NULL) { return; }
  double a[7] = {0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5};
  const uint64_t count = strlen(dispatch->type) - 2;
  if (count == 5 || count == 6) {
    a[0] = 1e-4; a[1] = 2650; a[2] = 1000; a[3] = 1e-3; a[4] = 9.81;
    if (strstr(entry->procedure, "pressure_gradient") != NULL || strstr(entry->procedure, "superficial_velocity") != NULL) {
      a[0] = 1e-3; a[1] = 0.4; a[2] = 1; a[3] = 1000; a[4] = 1e-3;
    }
    if (strstr(entry->procedure, "kozeny_carman") != NULL) { a[2] = 1e-4; }
    if (strstr(entry->procedure, "packed_bed_reynolds") != NULL) {
      a[0] = 0.01; a[1] = 1e-4; a[4] = 0.4;
    }
    if (strstr(entry->procedure, "stokes_number") != NULL) { a[2] = 2650; a[4] = 1; }
    if (count == 6) { a[0] = 1e-6; a[4] = 1e-3; a[5] = 9.81; }
  }
  if (count == 7) { a[0] = 2; a[1] = 1; a[2] = 1e-4; a[3] = 2650; a[4] = 1000; a[5] = 1e-3; a[6] = 9.81; }
  if (strcmp(dispatch->name, "drag_coefficient") == 0) { a[0] = 0; a[1] = 1; }
  sample_inputs(dispatch->name, a);
  check_law(dispatch, address, a);
  double expected = 0;
  const int32_t status = dispatch->core(a, &expected);
  check(status == 0);
  check(same_result(dispatch->call(address, a), status, number_bits(expected)));
  check_drag_limits(dispatch, address, count);
  if (failures != before) { (void)fprintf(stderr, "%s: smoke check failed\n", dispatch->name); }
}

/* Given the reference table, when each _U UDF runs, then value and std_dev agree and the note cell is a text. */
static int close_to(double actual, double expected) {
  return fabs(actual - expected) <= 1e-9 * fabs(expected) + 1e-300;
}
static unsigned split_list(char *text, double *list) {
  unsigned count = 0;
  for (const char *part = strtok(text, ","); part != NULL && count < 6; part = strtok(NULL, ",")) { list[count++] = strtod(part, NULL); }
  return count;
}
typedef XLOPER12 *(WINAPI *call_row12)(double, double, double, double, double, double, double, double, double, double, double, double);
/* One reference row: call the UDF with the values then the std_devs and compare both numbers. */
static int check_reference_row(HMODULE module, char **fields) {
  char procedure[200];
  (void)snprintf(procedure, sizeof procedure, "xll_%s", fields[0]);
  int known = 0;
  for (uint64_t index = 0; index < sizeof rows_u / sizeof rows_u[0]; ++index) {
    known |= strcmp(rows_u[index].procedure, procedure) == 0;
  }
  FARPROC address = known ? symbol(module, procedure) : NULL;
  if (address == NULL) { return 0; }
  double args[12] = {0};
  double deviations[6] = {0};
  const unsigned count = split_list(fields[1], args);
  check(split_list(fields[2], deviations) == count);
  for (unsigned k = 0; k < count; ++k) { args[count + k] = deviations[k]; }
  call_row12 call = NULL;
  memcpy((void *)&call, (const void *)&address, sizeof call);
  const XLOPER12 *cell_row = call(args[0], args[1], args[2], args[3], args[4], args[5], args[6], args[7], args[8], args[9], args[10], args[11]);
  const int shape = cell_row->xltype == xltypeMulti && cell_row->val.array.rows == 1 && cell_row->val.array.columns == 3;
  check(shape);
  if (!shape) { return 0; }
  const XLOPER12 *cells = cell_row->val.array.lparray;
  check(cells[0].xltype == xltypeNum && cells[1].xltype == xltypeNum && cells[2].xltype == xltypeStr);
  check(close_to(cells[0].val.num, strtod(fields[3], NULL)));
  check(close_to(cells[1].val.num, strtod(fields[5], NULL)));
  return 1;
}
/* A bad std_dev is #NUM!; a 0 std_dev gives std_dev 0 and an empty note; near a limit the note is text. */
static void check_uncertain_edges(HMODULE module) {
  FARPROC address = symbol(module, "xll_stokes_drag_coefficient_u");
  XLOPER12 *(WINAPI *call)(double, double) = NULL;
  memcpy((void *)&call, (const void *)&address, sizeof call);
  check_error(call(0.5, -1), xlerrNum);
  check_error(call(0.5, NAN), xlerrNum);
  check_error(call(0.5, INFINITY), xlerrNum);
  check_error(call(0, 0.1), xlerrNum);
  const XLOPER12 *exact = call(0.5, 0);
  check(exact->xltype == xltypeMulti && exact->val.array.lparray[1].val.num == 0 && text_equal(&exact->val.array.lparray[2], ""));
  const XLOPER12 *near_limit = call(0.99, 0.01);
  check(near_limit->xltype == xltypeMulti && near_limit->val.array.lparray[2].val.str[0] != 0);
}
static void check_uncertain(HMODULE module) {
  FILE *table = fopen("tests/data/uncertain_reference.tsv", "r");
  check(table != NULL);
  if (table == NULL) { return; }
  char line[4096];
  unsigned compared = 0;
  while (fgets(line, sizeof line, table) != NULL) {
    char *fields[6] = {0};
    char *cursor = line;
    for (unsigned k = 0; k < 6 && cursor != NULL; ++k) {
      fields[k] = cursor;
      cursor = strchr(cursor, '\t');
      if (cursor != NULL) { *cursor++ = 0; }
    }
    const size_t length = line[0] == '#' ? 0 : strlen(fields[0]);
    if (length > 2 && fields[5] != NULL && strcmp(fields[0] + length - 2, "_u") == 0) { compared += (unsigned)check_reference_row(module, fields); }
  }
  (void)fclose(table);
  check(compared >= 60);
  check_uncertain_edges(module);
}

#include "docs.h"

int main(int argc, char **argv) {
  failures += coverage();
  XCHAR path[1024] = {0};
  if (argc < 2 || MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
  HMODULE module = LoadLibraryW(path);
  if (module == NULL) { (void)fprintf(stderr, "LoadLibrary failed: %lu\n", GetLastError()); return 1; }
  int (WINAPI *open_addin)(void) = NULL;
  int (WINAPI *close_addin)(void) = NULL;
  XLOPER12 *(WINAPI *info)(XLOPER12 *) = NULL;
  FARPROC address = symbol(module, "xlAutoOpen");
  memcpy((void *)&open_addin, (const void *)&address, sizeof open_addin);
  address = symbol(module, "xlAutoClose");
  memcpy((void *)&close_addin, (const void *)&address, sizeof close_addin);
  address = symbol(module, "xlAddInManagerInfo12");
  memcpy((void *)&info, (const void *)&address, sizeof info);
  if (open_addin != NULL) {
    check(open_addin() == 1);
    check(registrations == sizeof rows / sizeof rows[0] + sizeof rows_u / sizeof rows_u[0] + 1 && frees == 1);
    for (uint64_t index = 0; index < sizeof rows / sizeof rows[0]; ++index) { check(rows[index].seen == 1); }
    for (uint64_t index = 0; index < sizeof rows_u / sizeof rows_u[0]; ++index) { check(rows_u[index].seen == 1); }
    reject_registration = 1;
    check(open_addin() == 0 && frees == 2);
  }
  if (info != NULL) {
    XLOPER12 query = {.val.num = 1, .xltype = xltypeNum};
    check(text_equal(info(&query), "ricemath fluidparticles"));
    query.xltype = xltypeInt;
    query.val.w = 1;
    check(text_equal(info(&query), "ricemath fluidparticles"));
    check(info(NULL)->xltype == xltypeErr);
  }
  for (uint64_t index = 0; index < sizeof rows / sizeof rows[0]; ++index) { check_udf(module, &rows[index]); }
  /* Given a loaded XLL, VERSION preserves the native string on repeated calls. */
  XLOPER12 *(WINAPI *get_version)(void) = NULL;
  address = symbol(module, "xll_version");
  memcpy((void *)&get_version, (const void *)&address, sizeof get_version);
  if (get_version != NULL) {
    check(text_equal(get_version(), rm_fluidparticles_version()));
    check(text_equal(get_version(), rm_fluidparticles_version()));
  }
  check_uncertain(module);
  failures += replay(module, argc > 2 ? argv[2] : NULL);
  failures += docs(module);
  if (close_addin != NULL) { check(close_addin() == 1); }
  check(FreeLibrary(module) != 0);
  (void)printf("XLL: %u UDFs, %u failures\n", (unsigned)(sizeof rows / sizeof rows[0]), failures);
  return failures == 0 ? 0 : 1;
}
#undef UDF
