#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <math.h>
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
static XLOPER12 *finish(int32_t status, double output) {
  const int32_t kind = rm_fluidparticles_error_kind(status);
  result.xltype = status == 0 ? xltypeNum : xltypeErr;
  if (status == 0) { result.val.num = output; }
  else { result.val.err = kind == RM_FLUIDPARTICLES_INVALID_INPUT || kind == RM_FLUIDPARTICLES_NO_VALUE ? xlerrNum : xlerrValue; }
  return &result;
}
static int valid_law(double law) { return isfinite(law) && law >= 0 && law <= 11 && law == (double)(int32_t)law; }
typedef int32_t (*function_UNARY)(double, double *, rm_fluidparticles_error_detail *);
static XLOPER12 *apply_UNARY(function_UNARY function, double a0) {
  double output = 0;
  const int32_t status = function(a0, &output, NULL);
  return finish(status, output);
}
#define UNARY(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0); \
  XLOPER12 *WINAPI xll_##name(double a0) { return apply_UNARY(rm_fluidparticles_##name, a0); }
typedef int32_t (*function_BINARY)(double, double, double *, rm_fluidparticles_error_detail *);
static XLOPER12 *apply_BINARY(function_BINARY function, double a0, double a1) {
  double output = 0;
  const int32_t status = function(a0, a1, &output, NULL);
  return finish(status, output);
}
#define BINARY(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1); \
  XLOPER12 *WINAPI xll_##name(double a0, double a1) { return apply_BINARY(rm_fluidparticles_##name, a0, a1); }
typedef int32_t (*function_TERNARY)(double, double, double, double *, rm_fluidparticles_error_detail *);
static XLOPER12 *apply_TERNARY(function_TERNARY function, double a0, double a1, double a2) {
  double output = 0;
  const int32_t status = function(a0, a1, a2, &output, NULL);
  return finish(status, output);
}
#define TERNARY(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2); \
  XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2) { return apply_TERNARY(rm_fluidparticles_##name, a0, a1, a2); }
typedef int32_t (*function_QUATERNARY)(double, double, double, double, double *, rm_fluidparticles_error_detail *);
static XLOPER12 *apply_QUATERNARY(function_QUATERNARY function, double a0, double a1, double a2, double a3) {
  double output = 0;
  const int32_t status = function(a0, a1, a2, a3, &output, NULL);
  return finish(status, output);
}
#define QUATERNARY(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3); \
  XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3) { return apply_QUATERNARY(rm_fluidparticles_##name, a0, a1, a2, a3); }
typedef int32_t (*function_QUINARY)(double, double, double, double, double, double *, rm_fluidparticles_error_detail *);
static XLOPER12 *apply_QUINARY(function_QUINARY function, double a0, double a1, double a2, double a3, double a4) {
  double output = 0;
  const int32_t status = function(a0, a1, a2, a3, a4, &output, NULL);
  return finish(status, output);
}
#define QUINARY(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3, double a4); \
  XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3, double a4) { return apply_QUINARY(rm_fluidparticles_##name, a0, a1, a2, a3, a4); }
typedef int32_t (*function_SENARY)(double, double, double, double, double, double, double *, rm_fluidparticles_error_detail *);
static XLOPER12 *apply_SENARY(function_SENARY function, double a0, double a1, double a2, double a3, double a4, double a5) {
  double output = 0;
  const int32_t status = function(a0, a1, a2, a3, a4, a5, &output, NULL);
  return finish(status, output);
}
#define SENARY(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3, double a4, double a5); \
  XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3, double a4, double a5) { return apply_SENARY(rm_fluidparticles_##name, a0, a1, a2, a3, a4, a5); }
typedef int32_t (*function_LAW3)(int32_t, double, double, double *, rm_fluidparticles_error_detail *);
static XLOPER12 *apply_LAW3(function_LAW3 function, double a0, double a1, double a2) {
  if (!valid_law(a0)) { return finish(RM_FLUIDPARTICLES_INVALID_INPUT, 0); }
  double output = 0;
  const int32_t status = function((int32_t)a0, a1, a2, &output, NULL);
  return finish(status, output);
}
#define LAW3(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2); \
  XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2) { return apply_LAW3(rm_fluidparticles_##name, a0, a1, a2); }
typedef int32_t (*function_LAW7)(int32_t, double, double, double, double, double, double, double *, rm_fluidparticles_error_detail *);
static XLOPER12 *apply_LAW7(function_LAW7 function, double a0, double a1, double a2, double a3, double a4, double a5, double a6) {
  if (!valid_law(a0)) { return finish(RM_FLUIDPARTICLES_INVALID_INPUT, 0); }
  double output = 0;
  const int32_t status = function((int32_t)a0, a1, a2, a3, a4, a5, a6, &output, NULL);
  return finish(status, output);
}
#define LAW7(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3, double a4, double a5, double a6); \
  XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3, double a4, double a5, double a6) { return apply_LAW7(rm_fluidparticles_##name, a0, a1, a2, a3, a4, a5, a6); }
#define UDF(name, id, shape, help) shape(name)
#include "udf_list.h"
#undef UDF
#undef UNARY
#undef BINARY
#undef TERNARY
#undef QUATERNARY
#undef QUINARY
#undef SENARY
#undef LAW3
#undef LAW7
typedef struct { const char *procedure; const char *name; const char *type; const char *arguments; const char *help; } registration;
#define TYPE_UNARY "QB$"
#define NAMES_UNARY "re"
#define TYPE_BINARY "QBB$"
#define NAMES_BINARY "a,b"
#define TYPE_TERNARY "QBBB$"
#define NAMES_TERNARY "a,b,c"
#define TYPE_QUATERNARY "QBBBB$"
#define NAMES_QUATERNARY "a,b,c,d"
#define TYPE_QUINARY "QBBBBB$"
#define NAMES_QUINARY "a,b,c,d,e"
#define TYPE_SENARY "QBBBBBB$"
#define NAMES_SENARY "a,b,c,d,e,f"
#define TYPE_LAW3 "QBBB$"
#define NAMES_LAW3 "a,b,c"
#define TYPE_LAW7 "QBBBBBBB$"
#define NAMES_LAW7 "a,b,c,d,e,f,g"
#define UDF(name, id, shape, help) {"xll_" #name, "FLUIDPARTICLES." #id, TYPE_##shape, NAMES_##shape, help},
static const registration registrations[] = {
#include "udf_list.h"
};
#undef UDF
static int register_udf(XLOPER12 *module, const registration *entry) {
  const char *texts[] = {entry->procedure, entry->type, entry->name, entry->arguments,
    "ricemath fluidparticles", "", "", entry->help, "Inputs follow the C API order; units are given in function help."};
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
