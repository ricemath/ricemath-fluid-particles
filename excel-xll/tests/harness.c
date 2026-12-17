/* Given the XLL, opening it registers every UDF; calls preserve C result bits. */
#include <float.h>
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include "xll_abi.h"

#define XLL_TEST_IMPLEMENTATION(name) name // NOLINT(bugprone-suspicious-include): The fixed gate compiles one harness translation unit.
#include XLL_TEST_IMPLEMENTATION("replay.c")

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
  if (strcmp(dispatch->name, "drag_coefficient") == 0 || strlen(dispatch->type) == 9) {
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
};
static void sample_inputs(const char *name, double *a) {
  for (uint64_t i = 0; i < sizeof samples / sizeof samples[0]; ++i) {
    if (strcmp(name, samples[i].name) == 0) { memcpy(a, samples[i].a, sizeof samples[i].a); }
  }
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
  if (count == 1 && strstr(dispatch->name, "drag_coefficient") != NULL && strstr(dispatch->name, "distorted") == NULL) {
    check_error(dispatch->call(address, (double[]){0}), xlerrNum);
    check_error(dispatch->call(address, (double[]){-1}), xlerrNum);
    check_error(dispatch->call(address, (double[]){DBL_MIN}), xlerrNum);
    check_error(dispatch->call(address, (double[]){1000001}), xlerrValue);
  }
  if (failures != before) { (void)fprintf(stderr, "%s: smoke check failed\n", dispatch->name); }
}

#include XLL_TEST_IMPLEMENTATION("docs.c")
#undef XLL_TEST_IMPLEMENTATION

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
    check(registrations == sizeof rows / sizeof rows[0] && frees == 1);
    for (uint64_t index = 0; index < sizeof rows / sizeof rows[0]; ++index) { check(rows[index].seen == 1); }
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
  failures += replay(module, argc > 2 ? argv[2] : NULL);
  failures += docs(module);
  if (close_addin != NULL) { check(close_addin() == 1); }
  check(FreeLibrary(module) != 0);
  (void)printf("XLL: %u UDFs, %u failures\n", (unsigned)(sizeof rows / sizeof rows[0]), failures);
  return failures == 0 ? 0 : 1;
}
#undef UDF
