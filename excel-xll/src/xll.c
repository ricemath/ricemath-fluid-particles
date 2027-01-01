#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include "ricemath_fluidparticles.h"
#include "ricemath_fluid_particles_uncertain.h"
#include "udf_u.h"
#include "xll_law.h"
#include "xll_abi.h"

typedef int (WINAPI *excel_callback)(int, int, XLOPER12 **, XLOPER12 *);
static excel_callback callback;
static _Thread_local XLOPER12 result;
static int Excel12v(int function, XLOPER12 *output, int count, XLOPER12 **arguments) {
  return callback(function, count, arguments, output);
}
typedef struct { XLOPER12 operand; XCHAR text[256]; } excel_string;
static void make_string(excel_string *destination, const char *source) {
  uint64_t length = strlen(source);
  if (length > 255) { length = 255; }
  for (uint64_t index = 0; index < length; ++index) {
    destination->text[index + 1] = (XCHAR)(unsigned char)source[index];
  }
  destination->text[0] = (XCHAR)length;
  destination->operand.xltype = xltypeStr;
  destination->operand.val.str = destination->text;
}
/* The version is a native string with per-thread Excel storage. */
static _Thread_local excel_string version_result;
__declspec(dllexport) XLOPER12 *WINAPI xll_version(void);
XLOPER12 *WINAPI xll_version(void) {
  make_string(&version_result, rm_fluidparticles_version());
  return &version_result.operand;
}
static XLOPER12 *finish(int32_t status, double output) {
  const int32_t kind = rm_fluidparticles_error_kind(status);
  result.xltype = status == 0 ? xltypeNum : xltypeErr;
  if (status == 0) { result.val.num = output; }
  else { result.val.err = kind == RM_FLUIDPARTICLES_INVALID_INPUT || kind == RM_FLUIDPARTICLES_NO_VALUE ? xlerrNum : xlerrValue; }
  return &result;
}
static int valid_law(double law) { return law >= 0 && law <= 11 && law == (double)(int32_t)law; }
typedef int32_t (*function_UNARY)(double, double *, rm_fluidparticles_error_detail *);
static XLOPER12 *apply_UNARY(function_UNARY function, double a0) {
  double output = 0; const int32_t status = function(a0, &output, NULL); return finish(status, output);
}
#define UNARY(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0); \
  XLOPER12 *WINAPI xll_##name(double a0) { return apply_UNARY(rm_fluidparticles_##name, a0); }
typedef int32_t (*function_BINARY)(double, double, double *, rm_fluidparticles_error_detail *);
static XLOPER12 *apply_BINARY(function_BINARY function, double a0, double a1) {
  double output = 0; const int32_t status = function(a0, a1, &output, NULL); return finish(status, output);
}
#define BINARY(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1); \
  XLOPER12 *WINAPI xll_##name(double a0, double a1) { return apply_BINARY(rm_fluidparticles_##name, a0, a1); }
typedef int32_t (*function_TERNARY)(double, double, double, double *, rm_fluidparticles_error_detail *);
static XLOPER12 *apply_TERNARY(function_TERNARY function, double a0, double a1, double a2) {
  double output = 0; const int32_t status = function(a0, a1, a2, &output, NULL); return finish(status, output);
}
#define TERNARY(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2); \
  XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2) { return apply_TERNARY(rm_fluidparticles_##name, a0, a1, a2); }
typedef int32_t (*function_QUATERNARY)(double, double, double, double, double *, rm_fluidparticles_error_detail *);
static XLOPER12 *apply_QUATERNARY(function_QUATERNARY function, double a0, double a1, double a2, double a3) {
  double output = 0; const int32_t status = function(a0, a1, a2, a3, &output, NULL); return finish(status, output);
}
#define QUATERNARY(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3); \
  XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3) { return apply_QUATERNARY(rm_fluidparticles_##name, a0, a1, a2, a3); }
typedef int32_t (*function_QUINARY)(double, double, double, double, double, double *, rm_fluidparticles_error_detail *);
static XLOPER12 *apply_QUINARY(function_QUINARY function, double a0, double a1, double a2, double a3, double a4) {
  double output = 0; const int32_t status = function(a0, a1, a2, a3, a4, &output, NULL); return finish(status, output);
}
#define QUINARY(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3, double a4); \
  XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3, double a4) { return apply_QUINARY(rm_fluidparticles_##name, a0, a1, a2, a3, a4); }
typedef int32_t (*function_SENARY)(double, double, double, double, double, double, double *, rm_fluidparticles_error_detail *);
static XLOPER12 *apply_SENARY(function_SENARY function, double a0, double a1, double a2, double a3, double a4, double a5) {
  double output = 0; const int32_t status = function(a0, a1, a2, a3, a4, a5, &output, NULL); return finish(status, output);
}
#define SENARY(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3, double a4, double a5); \
  XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3, double a4, double a5) { return apply_SENARY(rm_fluidparticles_##name, a0, a1, a2, a3, a4, a5); }
typedef int32_t (*function_LAW3)(int32_t, double, double, double *, rm_fluidparticles_error_detail *);
static XLOPER12 *apply_LAW3(function_LAW3 function, double a0, double a1, double a2) {
  if (!valid_law(a0)) { return finish(RM_FLUIDPARTICLES_INVALID_INPUT, 0); }
  double output = 0; const int32_t status = function((int32_t)a0, a1, a2, &output, NULL); return finish(status, output);
}
#define LAW3(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2); \
  XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2) { return apply_LAW3(rm_fluidparticles_##name, a0, a1, a2); }
typedef int32_t (*function_LAW4)(rm_fluidparticles_drag_fn, void *, double, double, double *, rm_fluidparticles_error_detail *);
static XLOPER12 *apply_LAW4(function_LAW4 function, double a0, double a1, double a2, double a3) {
  if (!valid_law(a0)) { return finish(RM_FLUIDPARTICLES_INVALID_INPUT, 0); }
  law_context context = {(int32_t)a0, a1, 0};
  double output = 0; const int32_t status = function(law_drag, &context, a2, a3, &output, NULL); return finish(status, output);
}
#define LAW4(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3); \
  XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3) { return apply_LAW4(rm_fluidparticles_##name, a0, a1, a2, a3); }
typedef int32_t (*function_LAW7)(int32_t, double, double, double, double, double, double, double *, rm_fluidparticles_error_detail *);
static XLOPER12 *apply_LAW7(function_LAW7 function, double a0, double a1, double a2, double a3, double a4, double a5, double a6) {
  if (!valid_law(a0)) { return finish(RM_FLUIDPARTICLES_INVALID_INPUT, 0); }
  double output = 0; const int32_t status = function((int32_t)a0, a1, a2, a3, a4, a5, a6, &output, NULL); return finish(status, output);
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
#undef LAW4
#undef LAW7
/* Uncertain (_U) functions: inputs, then one std_dev for each input; the result is one row of three cells. */
typedef int32_t (*function_PROPAGATE)(const double *, const double *, const double *, rm_measured_out *, double *, rm_fluidparticles_error_detail *);
static _Thread_local XLOPER12 row_cells[3];
static _Thread_local XCHAR row_note[256];
static XLOPER12 *finish_row(int32_t status, const rm_measured_out *out) {
  if (status != 0) {
    const int32_t kind = rm_fluidparticles_error_kind(status);
    result.xltype = xltypeErr;
    if (kind == RM_FLUIDPARTICLES_INVALID_INPUT || kind == RM_FLUIDPARTICLES_NO_VALUE || kind == RM_FLUIDPARTICLES_BAD_STD_DEV) { result.val.err = xlerrNum; }
    else if (kind == RM_FLUIDPARTICLES_UNAVAILABLE) { result.val.err = xlerrNA; }
    else { result.val.err = xlerrValue; }
    return &result;
  }
  const char *note = out->note == 0 ? "" : rm_fluidparticles_note_text(out->note);
  uint64_t length = strlen(note);
  if (length > 255) { length = 255; }
  for (uint64_t index = 0; index < length; ++index) { row_note[index + 1] = (XCHAR)(unsigned char)note[index]; }
  row_note[0] = (XCHAR)length;
  row_cells[0].xltype = xltypeNum; row_cells[0].val.num = out->value;
  row_cells[1].xltype = xltypeNum; row_cells[1].val.num = out->std_dev;
  row_cells[2].xltype = xltypeStr; row_cells[2].val.str = row_note;
  result.xltype = xltypeMulti;
  result.val.array.lparray = row_cells;
  result.val.array.rows = 1;
  result.val.array.columns = 3;
  return &result;
}
static XLOPER12 *apply_U(function_PROPAGATE function, const double *values, const double *std_devs) {
  rm_measured_out out = {0, 0, 0};
  const int32_t status = function(values, std_devs, NULL, &out, NULL, NULL);
  return finish_row(status, &out);
}
#define UNC_UNARY(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name##_u(double a0, double s0); \
  XLOPER12 *WINAPI xll_##name##_u(double a0, double s0) { const double v[] = {a0}; const double s[] = {s0}; return apply_U(rm_fluidparticles_##name##_propagate, v, s); }
#define UNC_BINARY(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name##_u(double a0, double a1, double s0, double s1); \
  XLOPER12 *WINAPI xll_##name##_u(double a0, double a1, double s0, double s1) { const double v[] = {a0, a1}; const double s[] = {s0, s1}; return apply_U(rm_fluidparticles_##name##_propagate, v, s); }
#define UNC_TERNARY(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name##_u(double a0, double a1, double a2, double s0, double s1, double s2); \
  XLOPER12 *WINAPI xll_##name##_u(double a0, double a1, double a2, double s0, double s1, double s2) { const double v[] = {a0, a1, a2}; const double s[] = {s0, s1, s2}; return apply_U(rm_fluidparticles_##name##_propagate, v, s); }
#define UNC_QUATERNARY(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name##_u(double a0, double a1, double a2, double a3, double s0, double s1, double s2, double s3); \
  XLOPER12 *WINAPI xll_##name##_u(double a0, double a1, double a2, double a3, double s0, double s1, double s2, double s3) { const double v[] = {a0, a1, a2, a3}; const double s[] = {s0, s1, s2, s3}; return apply_U(rm_fluidparticles_##name##_propagate, v, s); }
#define UNC_QUINARY(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name##_u(double a0, double a1, double a2, double a3, double a4, double s0, double s1, double s2, double s3, double s4); \
  XLOPER12 *WINAPI xll_##name##_u(double a0, double a1, double a2, double a3, double a4, double s0, double s1, double s2, double s3, double s4) { const double v[] = {a0, a1, a2, a3, a4}; const double s[] = {s0, s1, s2, s3, s4}; return apply_U(rm_fluidparticles_##name##_propagate, v, s); }
#define UNC_SENARY(name) \
  __declspec(dllexport) XLOPER12 *WINAPI xll_##name##_u(double a0, double a1, double a2, double a3, double a4, double a5, double s0, double s1, double s2, double s3, double s4, double s5); \
  XLOPER12 *WINAPI xll_##name##_u(double a0, double a1, double a2, double a3, double a4, double a5, double s0, double s1, double s2, double s3, double s4, double s5) { const double v[] = {a0, a1, a2, a3, a4, a5}; const double s[] = {s0, s1, s2, s3, s4, s5}; return apply_U(rm_fluidparticles_##name##_propagate, v, s); }
#define UNC_LAW3(name)
#define UNC_LAW4(name)
#define UNC_LAW7(name)
#define UDF(name, id, shape, help) UNC_##shape(name)
#include "udf_list.h"
#undef UDF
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
#define TYPE_LAW4 "QBBBB$"
#define NAMES_LAW3 "a,b,c"
#define NAMES_LAW4 "a,b,c,d"
#define TYPE_LAW7 "QBBBBBBB$"
#define NAMES_LAW7 "a,b,c,d,e,f,g"
#define UDF(name, id, shape, help) {"xll_" #name, "FLUIDPARTICLES." #id, TYPE_##shape, NAMES_##shape, help},
static const registration registrations[] = {
#include "udf_list.h"
};
#undef UDF
#define UREG(name, id, type, names, help) {"xll_" #name "_u", "FLUIDPARTICLES." #id "_U", type, names, help},
#define UDF(name, id, shape, help) UREG_##shape(name, id, help)
static const registration registrations_u[] = {
#include "udf_list.h"
};
#undef UDF
#undef UREG
static int register_udf(XLOPER12 *module, const registration *entry) {
  const char *texts[] = {entry->procedure, entry->type, entry->name, entry->arguments,
    "ricemath fluidparticles", "", "", entry->help, "Inputs follow the C API order; units are given in function help."};
  excel_string strings[9] = {0};
  XLOPER12 macro_type = {.val.num = 1, .xltype = xltypeNum};
  XLOPER12 *arguments[11] = {module};
  for (uint64_t index = 0; index < 9; ++index) {
    make_string(&strings[index], texts[index]);
    const uint64_t position = index < 4 ? index + 1 : index + 2;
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
  const registration version_entry = {"xll_version", "FLUIDPARTICLES.VERSION", "Q$", "", "Version text of the C library."};
  int success = register_udf(&module, &version_entry);
  for (uint64_t index = 0; index < sizeof registrations / sizeof registrations[0]; ++index) {
    if (!register_udf(&module, &registrations[index])) { success = 0; break; }
  }
  for (uint64_t index = 0; success && index < sizeof registrations_u / sizeof registrations_u[0]; ++index) {
    if (!register_udf(&module, &registrations_u[index])) { success = 0; }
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
