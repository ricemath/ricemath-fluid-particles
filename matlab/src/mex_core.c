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
#include "ricemath_fluid_particles_uncertain.h"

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

/* A measured call: values and std_devs in, one row res = [value, std_dev, note, gradient...]. */
typedef int32_t (*rm_pcall_fn)(const double *v, const double *s, int single, double *res,
                               rm_fluidparticles_error_detail *d);
typedef struct {
  const char *name;
  size_t nargs;
  const char *inputs;
  rm_pcall_fn call;
} rm_pentry;

#include "ricemath_fluidparticles_mex_table.h"

static const rm_pentry *find_pentry(const char *name)
{
  for (size_t i = 0U; i < sizeof rm_ptable / sizeof rm_ptable[0]; i++) {
    if (strcmp(rm_ptable[i].name, name) == 0) {
      return &rm_ptable[i];
    }
  }
  return NULL;
}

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

/* Measured call: 2n real double scalars (values, then standard deviations). */
static void run_propagate(const rm_pentry *e, int nlhs, mxArray *plhs[], const mxArray **args,
                          int single)
{
  double v[RM_MAX_ARGS];
  double s[RM_MAX_ARGS];
  double res[RM_MAX_ARGS + 3U] = {0.0};
  rm_fluidparticles_error_detail d;
  for (size_t k = 0U; k < e->nargs; k++) {
    const mxArray *x = args[k];
    const mxArray *y = args[e->nargs + k];
    if (!mxIsDouble(x) || mxIsComplex(x) || mxIsSparse(x) || mxGetNumberOfElements(x) != 1U
        || !mxIsDouble(y) || mxIsComplex(y) || mxIsSparse(y) || mxGetNumberOfElements(y) != 1U) {
      mexErrMsgIdAndTxt("ricemath:fluidparticles:invalid_argument",
                        "a measured input must be a real scalar");
    }
    v[k] = mxGetScalar(x);
    s[k] = mxGetScalar(y);
  }
  (void)memset(&d, 0, sizeof d);
  const int32_t status = e->call(v, s, single, res, &d);
  mxArray *err = mxCreateDoubleMatrix(0, 0, mxREAL);
  mxArray *row;
  if (status != 0) {
    mxDestroyArray(err);
    err = error_detail(status, &d);
    row = mxCreateDoubleMatrix(0, 0, mxREAL);
  } else {
    row = mxCreateDoubleMatrix(1, (mwSize)(e->nargs + 3U), mxREAL);
    (void)memcpy(mxGetPr(row), res, (e->nargs + 3U) * sizeof(double));
  }
  plhs[0] = row;
  if (nlhs > 1) {
    plhs[1] = err;
  } else {
    mxDestroyArray(err);
  }
}

/* The input names of a measured function, in argument order, as a cell row. */
static mxArray *input_names(const rm_pentry *e)
{
  mxArray *cells = mxCreateCellMatrix((mwSize)1, (mwSize)e->nargs);
  const char *p = e->inputs;
  for (size_t i = 0U; i < e->nargs; i++) {
    char buf[64];
    size_t n = 0U;
    while (*p != '\0' && *p != ',' && n + 1U < sizeof buf) {
      buf[n++] = *p++;
    }
    buf[n] = '\0';
    if (*p == ',') {
      p++;
    }
    mxSetCell(cells, (mwIndex)i, mxCreateString(buf));
  }
  return cells;
}

static mxArray *function_names(void)
{
  const size_t count = sizeof rm_table / sizeof rm_table[0];
  mxArray *cells = mxCreateCellMatrix((mwSize)1, (mwSize)(count + 2U));
  for (size_t i = 0U; i < count; i++) {
    mxSetCell(cells, (mwIndex)i, mxCreateString(rm_table[i].name));
  }
  mxSetCell(cells, (mwIndex)count, mxCreateString("basset_history_force"));
  mxSetCell(cells, (mwIndex)(count + 1U), mxCreateString("particle_trajectory_step"));
  return cells;
}

/* The measured commands: a '<name>_propagate' call, or ('inputs', '<name>_propagate'). */
static int measured_dispatch(const char *name, int nlhs, mxArray *plhs[], int nrhs,
                             const mxArray *prhs[])
{
  const rm_pentry *pe = find_pentry(name);
  if (pe != NULL) {
    if (nrhs < 2 || (size_t)nrhs != (2U * pe->nargs) + 2U) {
      mexErrMsgIdAndTxt("ricemath:fluidparticles:invalid_argument", "%s takes %u arguments",
                        name, (unsigned)(2U * pe->nargs));
    }
    run_propagate(pe, nlhs, plhs, prhs + 2, (mxGetScalar(prhs[1]) != 0.0) ? 1 : 0);
    return 1;
  }
  if (nrhs == 2 && mxIsChar(prhs[1]) && strcmp(name, "inputs") == 0) {
    char target[96];
    const rm_pentry *named = NULL;
    if (mxGetString(prhs[1], target, (mwSize)sizeof target) == 0) {
      named = find_pentry(target);
    }
    if (named == NULL) {
      mexErrMsgIdAndTxt("ricemath:fluidparticles:unknown_function", "no measured call: %s", name);
      return 1;
    }
    plhs[0] = input_names(named);
    return 1;
  }
  return 0;
}

#include "motion.h"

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
  if (strcmp(name, "basset_history_force") == 0 || strcmp(name, "particle_trajectory_step") == 0) {
    run_motion(name, nlhs, plhs, nrhs, prhs);
    return;
  }
  const rm_entry *e = find_entry(name);
  if (e == NULL) {
    if (measured_dispatch(name, nlhs, plhs, nrhs, prhs) != 0) {
      return;
    }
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
