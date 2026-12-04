/* MEX gateway of ricemath.fluidparticles: one translation unit over the C library.
 *
 * Calls: ricemath_fluidparticles_mex('version'), ('functions'), and
 * ricemath_fluidparticles_mex(name, single, a1, ..., an) with real double arrays.
 * A scalar argument is broadcast; the other arguments must share one shape, which the
 * result keeps. The second output carries the C status and caller-owned details. */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_fluidparticles.h"

#define RM_MAX_ARGS 12U

typedef struct {
  mxArray *handle;
  int single;
  int failed;
} rm_callback;

typedef int32_t (*rm_call_fn)(const double *a, int single, double *out,
                              rm_callback *cb, rm_fluidparticles_error_detail *d);
typedef struct {
  const char *name;
  size_t nargs;
  int callback;
  rm_call_fn call;
} rm_entry;

/* A code argument: a double that is no int32_t value becomes -1, which the library rejects. */
static int32_t rm_to_i32(double x)
{
  if (x >= -2147483648.0 && x <= 2147483647.0) {
    const int32_t i = (int32_t)x;
    if ((double)i == x) {
      return i;
    }
  }
  return -1;
}

/* Only a guarded MATLAB handle is called while the library is on the stack. */
static double rm_eval_drag(double re, void *ctx)
{
  rm_callback *cb = ctx;
  if (cb->failed != 0) {
    return mxGetNaN();
  }
  mxArray *args[2] = {cb->handle, NULL};
  mxArray *value = NULL;
  double result = mxGetNaN();
  if (cb->single != 0) {
    const float input = (float)re;
    args[1] = mxCreateNumericMatrix(1, 1, mxSINGLE_CLASS, mxREAL);
    (void)memcpy(mxGetData(args[1]), &input, sizeof input);
  } else {
    args[1] = mxCreateDoubleScalar(re);
  }
  const int status = mexCallMATLAB(1, &value, 2, args, "feval");
  if (status == 0 && value != NULL && mxIsDouble(value) && !mxIsComplex(value)
      && !mxIsSparse(value) && mxGetNumberOfElements(value) == 1U) {
    result = mxGetScalar(value);
  } else {
    cb->failed = 1;
  }
  if (value != NULL) {
    mxDestroyArray(value);
  }
  mxDestroyArray(args[1]);
  return result;
}

static double rm_drag_f64(double re, void *ctx)
{
  return rm_eval_drag(re, ctx);
}

static float rm_drag_f32(float re, void *ctx)
{
  return (float)rm_eval_drag((double)re, ctx);
}

#include "ricemath_fluidparticles_mex_table.h"

static const rm_entry *find_entry(const char *name)
{
  for (size_t i = 0U; i < sizeof rm_table / sizeof rm_table[0]; i++) {
    if (strcmp(rm_table[i].name, name) == 0) {
      return &rm_table[i];
    }
  }
  return NULL;
}

/* Copy only payloads marked present; integer details retain all 64 bits. */
static mxArray *error_detail(int32_t status, const rm_fluidparticles_error_detail *d)
{
  const char *fields[] = {"status", "kind_name", "code", "set", "field", "reason"};
  const char *numbers[] = {"expected", "found", "index", "expected_value", "found_value"};
  const uint64_t integers[] = {d->expected, d->found, d->index};
  const double values[] = {d->expected_value, d->found_value};
  mxArray *err = mxCreateStructMatrix(1, 1, 6, fields);
  mxSetField(err, 0, "status", mxCreateDoubleScalar((double)status));
  mxSetField(err, 0, "kind_name", mxCreateString(rm_fluidparticles_error_kind_name(status)));
  mxSetField(err, 0, "code", mxCreateDoubleScalar((double)d->code));
  mxSetField(err, 0, "set", mxCreateDoubleScalar((double)d->set));
  mxSetField(err, 0, "field", mxCreateString(d->field));
  mxSetField(err, 0, "reason", mxCreateString(d->reason));
  for (size_t i = 0U; i < 5U; i++) {
    if ((d->set & (1U << i)) != 0U) {
      mxArray *value;
      if (i < 3U) {
        value = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
        (void)memcpy(mxGetData(value), &integers[i], sizeof integers[i]);
      } else {
        value = mxCreateDoubleScalar(values[i - 3U]);
      }
      (void)mxAddField(err, numbers[i]);
      mxSetField(err, 0, numbers[i], value);
    }
  }
  return err;
}

static int same_dims(const mxArray *x, const mxArray *y)
{
  const mwSize nd = mxGetNumberOfDimensions(x);
  if (nd != mxGetNumberOfDimensions(y)) {
    return 0;
  }
  return memcmp(mxGetDimensions(x), mxGetDimensions(y), (size_t)nd * sizeof(mwSize)) == 0;
}

/* The argument that gives the result shape: the first array that is not a scalar. */
static const mxArray *shape_of(const mxArray **args, size_t nargs)
{
  const mxArray *shape = NULL;
  for (size_t i = 0U; i < nargs; i++) {
    if (!mxIsDouble(args[i]) || mxIsComplex(args[i]) || mxIsSparse(args[i])) {
      mexErrMsgIdAndTxt("ricemath:fluidparticles:invalid_argument",
                        "argument %u must be a real full double array", (unsigned)(i + 1U));
    }
    if (mxGetNumberOfElements(args[i]) == (mwSize)1) {
      continue;
    }
    if (shape == NULL) {
      shape = args[i];
    } else if (!same_dims(shape, args[i])) {
      mexErrMsgIdAndTxt("ricemath:fluidparticles:size_mismatch",
                        "argument %u has a different size", (unsigned)(i + 1U));
    }
  }
  return (shape == NULL) ? args[0] : shape;
}

static mxArray *run(const rm_entry *e, const mxArray **args, int single, rm_callback *cb, mxArray **err)
{
  const mxArray *shape = shape_of(args, e->nargs);
  mxArray *res = mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                                      mxDOUBLE_CLASS, mxREAL);
  const size_t n = mxGetNumberOfElements(shape);
  double *out = mxGetPr(res);
  const double *in[RM_MAX_ARGS];
  size_t stride[RM_MAX_ARGS];
  for (size_t k = 0U; k < e->nargs; k++) {
    in[k] = mxGetPr(args[k]);
    stride[k] = (mxGetNumberOfElements(args[k]) == (mwSize)1) ? 0U : 1U;
  }
  for (size_t j = 0U; j < n; j++) {
    double a[RM_MAX_ARGS];
    rm_fluidparticles_error_detail d;
    for (size_t k = 0U; k < e->nargs; k++) {
      a[k] = in[k][j * stride[k]];
    }
    (void)memset(&d, 0, sizeof d);
    const int32_t status = e->call(a, single, &out[j], cb, &d);
    if (status != 0) {
      mxDestroyArray(res);
      mxDestroyArray(*err);
      *err = error_detail(status, &d);
      return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
  }
  return res;
}

static mxArray *function_names(void)
{
  const size_t count = sizeof rm_table / sizeof rm_table[0];
  mxArray *cells = mxCreateCellMatrix((mwSize)1, (mwSize)count);
  for (size_t i = 0U; i < count; i++) {
    mxSetCell(cells, (mwIndex)i, mxCreateString(rm_table[i].name));
  }
  return cells;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
  char name[96];
  if (nlhs > 2) {
    mexErrMsgIdAndTxt("ricemath:fluidparticles:invalid_argument", "at most two outputs");
  }
  if (nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, (mwSize)sizeof name) != 0) {
    mexErrMsgIdAndTxt("ricemath:fluidparticles:invalid_argument", "the first argument is a name");
  }
  if (strcmp(name, "version") == 0) {
    plhs[0] = mxCreateString(rm_fluidparticles_version());
    return;
  }
  if (strcmp(name, "functions") == 0) {
    plhs[0] = function_names();
    return;
  }
  const rm_entry *e = find_entry(name);
  if (e == NULL) {
    mexErrMsgIdAndTxt("ricemath:fluidparticles:unknown_function", "unknown function: %s", name);
    return;
  }
  const size_t offset = (e->callback != 0) ? 3U : 2U;
  if (nrhs < 2 || (size_t)nrhs != e->nargs + offset || e->nargs > RM_MAX_ARGS) {
    mexErrMsgIdAndTxt("ricemath:fluidparticles:invalid_argument", "%s takes %u arguments", name,
                      (unsigned)e->nargs);
  }
  rm_callback cb = {NULL, (mxGetScalar(prhs[1]) != 0.0) ? 1 : 0, 0};
  if (e->callback != 0) {
    if (!mxIsClass(prhs[2], "function_handle")) {
      mexErrMsgIdAndTxt("ricemath:fluidparticles:invalid_argument", "drag must be a handle");
    }
    cb.handle = mxDuplicateArray(prhs[2]);
  }
  mxArray *err = mxCreateDoubleMatrix(0, 0, mxREAL);
  plhs[0] = run(e, prhs + offset, cb.single, &cb, &err);
  if (nlhs > 1) {
    plhs[1] = err;
  } else {
    mxDestroyArray(err);
  }
  if (cb.handle != NULL) {
    mxDestroyArray(cb.handle);
  }
}
