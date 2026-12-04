/* Given the XLL, opening it registers every UDF; calls preserve C result bits. */
#include <float.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include "ricemath_fluidparticles.h"
#include "xll_abi.h"

#include "replay.c"

static unsigned failures;
static unsigned registrations;
static unsigned frees;
static int reject_registration;
static XCHAR module_name[] = {3, 'x', 'l', 'l'};
typedef int32_t (*core_unary)(double, double *, rm_fluidparticles_error_detail *);
typedef struct { core_unary core; const char *procedure; const char *name; const char *help; unsigned seen; } row;
#define UDF(name, id, shape, help) {rm_fluidparticles_##name, "xll_" #name, "FLUIDPARTICLES." #id, help, 0},
static row rows[] = {
#include "udf_list.h"
};
#undef UDF
static void check(int condition) {
  if (!condition) { ++failures; (void)fprintf(stderr, "Check failed\n"); }
}
static int text_equal(const XLOPER12 *value, const char *text) {
  const size_t length = strlen(text);
  if (value->xltype != xltypeStr || value->val.str == NULL ||
      (size_t)value->val.str[0] != length) { return 0; }
  for (size_t index = 0; index < length; ++index) {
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
  check(text_equal(args[2], "QB$"));
  check(text_equal(args[4], "re") && args[5]->xltype == xltypeNum && args[5]->val.num == 1);
  check(text_equal(args[6], "ricemath fluidparticles"));
  check(text_equal(args[7], "") && text_equal(args[8], ""));
  check(text_equal(args[10], "Particle Reynolds number (dimensionless)."));
  unsigned matched = 0;
  for (size_t index = 0; index < sizeof rows / sizeof rows[0]; ++index) {
    if (text_equal(args[1], rows[index].procedure)) {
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
static void check_udf(HMODULE module, const row *entry) {
  XLOPER12 *(WINAPI *call)(double) = NULL;
  FARPROC address = symbol(module, entry->procedure);
  memcpy((void *)&call, (const void *)&address, sizeof call);
  if (call == NULL) { return; }
  double expected = 0;
  check(entry->core(0.5, &expected, NULL) == 0);
  const XLOPER12 *actual = call(0.5);
  check(actual != NULL && actual->xltype == xltypeNum);
  if (actual != NULL) {
    uint64_t expected_bits = 0;
    uint64_t actual_bits = 0;
    memcpy(&expected_bits, &expected, sizeof expected_bits);
    memcpy(&actual_bits, &actual->val.num, sizeof actual_bits);
    check(expected_bits == actual_bits);
  }
  check_error(call(0), xlerrNum);
  check_error(call(-1), xlerrNum);
  check_error(call(DBL_MIN), xlerrNum);
  check_error(call(1000001), xlerrValue);
}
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
    for (size_t index = 0; index < sizeof rows / sizeof rows[0]; ++index) { check(rows[index].seen == 1); }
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
  for (size_t index = 0; index < sizeof rows / sizeof rows[0]; ++index) { check_udf(module, &rows[index]); }
  failures += replay(module, argc > 2 ? argv[2] : NULL);
  if (close_addin != NULL) { check(close_addin() == 1); }
  check(FreeLibrary(module) != 0);
  (void)printf("XLL: %u UDFs, %u failures\n", (unsigned)(sizeof rows / sizeof rows[0]), failures);
  return failures == 0 ? 0 : 1;
}
#undef UDF
