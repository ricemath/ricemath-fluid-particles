/* Array-valued motion calls; each buffer belongs to this one MEX invocation. */
static int32_t motion_call(const char *name, const mxArray **a, int single,
                           rm_callback *cb, double *out, rm_fluidparticles_error_detail *d)
{
  const int history = strcmp(name, "basset_history_force") == 0;
  const size_t n = (size_t)mxGetNumberOfElements(a[0]);
  const double *v = mxGetPr(a[0]);
  if (single != 0) {
    float *input = mxCalloc(n == 0U ? 1U : n, sizeof(float));
    float result[4] = {0.0F};
    int32_t status;
    for (size_t i = 0U; i < n; i++) { input[i] = (float)v[i]; }
    if (history != 0) {
      status = rm_fluidparticles_basset_history_force_f32(input, n, (float)mxGetScalar(a[1]),
          (float)mxGetScalar(a[2]), (float)mxGetScalar(a[3]), (float)mxGetScalar(a[4]), result, d);
    } else {
      const double *fluid = mxGetPr(a[6]);
      const float flow[2] = {(float)fluid[0], (float)fluid[1]};
      status = rm_fluidparticles_particle_trajectory_step_f32(rm_drag_f32, cb, input,
          (float)mxGetScalar(a[1]), (float)mxGetScalar(a[2]), (float)mxGetScalar(a[3]),
          (float)mxGetScalar(a[4]), (float)mxGetScalar(a[5]), flow,
          (float)mxGetScalar(a[7]), result, d);
    }
    mxFree(input);
    for (size_t i = 0U; i < (history != 0 ? 1U : 4U); i++) { out[i] = (double)result[i]; }
    return status;
  }
  if (history != 0) {
    return rm_fluidparticles_basset_history_force(v, n, mxGetScalar(a[1]), mxGetScalar(a[2]),
        mxGetScalar(a[3]), mxGetScalar(a[4]), out, d);
  }
  return rm_fluidparticles_particle_trajectory_step(rm_drag_f64, cb, v, mxGetScalar(a[1]),
      mxGetScalar(a[2]), mxGetScalar(a[3]), mxGetScalar(a[4]), mxGetScalar(a[5]),
      mxGetPr(a[6]), mxGetScalar(a[7]), out, d);
}

static void run_motion(const char *name, int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
  const int history = strcmp(name, "basset_history_force") == 0;
  const size_t offset = history != 0 ? 2U : 3U;
  const size_t count = history != 0 ? 5U : 8U;
  if (nrhs < 2 || (size_t)nrhs != offset + count) {
    mexErrMsgIdAndTxt("ricemath:fluidparticles:invalid_argument", "wrong motion argument count");
  }
  const mxArray **args = prhs + offset;
  for (size_t i = 0U; i < count; i++) {
    const size_t length = (size_t)mxGetNumberOfElements(args[i]);
    if (!mxIsDouble(args[i]) || mxIsComplex(args[i]) || mxIsSparse(args[i])
        || (i != 0U && !(history == 0 && i == 6U) && length != 1U)
        || (history == 0 && i == 0U && length != 4U)
        || (history == 0 && i == 6U && length != 2U)) {
      mexErrMsgIdAndTxt("ricemath:fluidparticles:invalid_argument", "invalid motion input shape");
    }
  }
  rm_callback cb = {NULL, mxGetScalar(prhs[1]) != 0.0 ? 1 : 0, 0};
  if (history == 0) {
    if (!mxIsClass(prhs[2], "function_handle")) {
      mexErrMsgIdAndTxt("ricemath:fluidparticles:invalid_argument", "drag must be a handle");
    }
    cb.handle = mxDuplicateArray(prhs[2]);
  }
  rm_fluidparticles_error_detail detail;
  double out[4] = {0.0};
  (void)memset(&detail, 0, sizeof detail);
  const int32_t status = motion_call(name, args, cb.single, &cb, out, &detail);
  if (cb.handle != NULL) { mxDestroyArray(cb.handle); }
  if (status == 0) {
    plhs[0] = mxCreateDoubleMatrix(1, history != 0 ? 1 : 4, mxREAL);
    (void)memcpy(mxGetPr(plhs[0]), out, (history != 0 ? 1U : 4U) * sizeof(double));
  } else {
    plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
  }
  if (nlhs > 1) {
    plhs[1] = status == 0 ? mxCreateDoubleMatrix(0, 0, mxREAL) : error_detail(status, &detail);
  }
}
