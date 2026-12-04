#include <stddef.h>
#include <corecrt.h>
#include <stdint.h>
#include <string.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include "ricemath_fluidparticles.h"
#include "xll_abi.h"

typedef int (WINAPI *excel_callback)(int, int, XLOPER12 **, XLOPER12 *);
static excel_callback callback;
static _Thread_local XLOPER12 result;
static int Excel12v(int function, XLOPER12 *output, int count, XLOPER12 **arguments) {
  return callback(function, count, arguments, output);
}
typedef struct { XLOPER12 operand; XCHAR text[256]; } excel_string;
static void make_string(excel_string *destination, const char *source) {
  size_t length = strlen(source);
  if (length > 255) { length = 255; }
  for (size_t index = 0; index < length; ++index) {
    destination->text[index + 1] = (XCHAR)(unsigned char)source[index];
  }
  destination->text[0] = (XCHAR)length;
  destination->operand.xltype = xltypeStr;
  destination->operand.val.str = destination->text;
}
typedef int32_t (*unary_function)(double, double *, rm_fluidparticles_error_detail *);
static XLOPER12 *unary(unary_function function, double input) {
  double output = 0;
  const int32_t status = function(input, &output, NULL);
  const int32_t kind = rm_fluidparticles_error_kind(status);
  result.xltype = status == 0 ? xltypeNum : xltypeErr;
  if (status == 0) { result.val.num = output; }
  else { result.val.err = kind == RM_FLUIDPARTICLES_INVALID_INPUT || kind == RM_FLUIDPARTICLES_NO_VALUE ? xlerrNum : xlerrValue; }
  return &result;
}
#define UNARY(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double input); \
  XLOPER12 *WINAPI xll_##name(double input) { return unary(rm_fluidparticles_##name, input); }
#define UDF(name, id, shape, help) shape(name)
#include "udf_list.h"
#undef UDF
#undef UNARY
typedef struct { const char *procedure; const char *name; const char *type; const char *help; } registration;
#define TYPE_UNARY "QB$"
#define UDF(name, id, shape, help) {"xll_" #name, "FLUIDPARTICLES." #id, TYPE_##shape, help},
static const registration registrations[] = {
#include "udf_list.h"
};
#undef UDF
static int register_udf(XLOPER12 *module, const registration *entry) {
  const char *texts[] = {entry->procedure, entry->type, entry->name, "re",
    "ricemath fluidparticles", "", "", entry->help, "Particle Reynolds number (dimensionless)."};
  excel_string strings[9] = {0};
  XLOPER12 macro_type = {.val.num = 1, .xltype = xltypeNum};
  XLOPER12 *arguments[11] = {module};
  for (size_t index = 0; index < 9; ++index) {
    make_string(&strings[index], texts[index]);
    const size_t position = index < 4 ? index + 1 : index + 2;
    arguments[position] = &strings[index].operand;
  }
  arguments[5] = &macro_type;
  XLOPER12 registered = {0};
  return Excel12v(xlfRegister, &registered, 11, arguments) == xlretSuccess && registered.xltype == xltypeNum;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
  HMODULE host = GetModuleHandleW(NULL);
  FARPROC address = host == NULL ? NULL : GetProcAddress(host, "MdCallBack12");
  if (address == NULL) { return 0; }
  memcpy((void *)&callback, (const void *)&address, sizeof callback);
  XLOPER12 module = {0};
  if (Excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
  int success = 1;
  for (size_t index = 0; index < sizeof registrations / sizeof registrations[0]; ++index) {
    if (!register_udf(&module, &registrations[index])) { success = 0; break; }
  }
  XLOPER12 *arguments[] = {&module};
  if (Excel12v(xlFree, NULL, 1, arguments) != xlretSuccess) { success = 0; }
  return success;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *query);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *query) {
  static _Thread_local excel_string description;
  if (query != NULL && ((query->xltype == xltypeNum && query->val.num == 1) ||
      (query->xltype == xltypeInt && query->val.w == 1))) {
    make_string(&description, "ricemath fluidparticles");
    return &description.operand;
  }
  result.xltype = xltypeErr;
  result.val.err = xlerrValue;
  return &result;
}
