#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"

/* Keep standalone compilation and the included harness on the same implementation. */
#ifdef XLL_TEST_IMPLEMENTATION
#define DOCS_ENTRY static
#else
#define DOCS_ENTRY
unsigned docs(HMODULE module);
#endif

/* Given the document, the registered names and exported example must agree. */
static const char docs_marker[] = "<!-- expected output of the XLL harness example -->";

typedef struct {
  const char *name;
  const char *formula;
  double arguments[4];
  unsigned type;
  unsigned count;
} docs_example;

static unsigned docs_examples(HMODULE module, char output[4][256]) {
  static const docs_example examples[] = {
    {"stokes_drag_coefficient", "FLUIDPARTICLES.STOKES_DRAG_COEFFICIENT(0.5)", {0.5}, xltypeNum, 1},
    {"particle_reynolds_number", "FLUIDPARTICLES.PARTICLE_REYNOLDS_NUMBER(0.1,0.001,1000,0.001)", {0.1, 0.001, 1000, 0.001}, xltypeNum, 4},
    {"stokes_transient_velocity", "FLUIDPARTICLES.STOKES_TRANSIENT_VELOCITY(1,1,0,1)", {1, 1, 0, 1}, xltypeNum, 4},
    {"stokes_drag_coefficient", "FLUIDPARTICLES.STOKES_DRAG_COEFFICIENT(0)", {0}, xltypeErr, 1},
  };
  for (uint64_t i = 0; i < sizeof examples / sizeof examples[0]; ++i) {
    const docs_example *example = &examples[i];
    char procedure[128] = {0};
    (void)snprintf(procedure, sizeof procedure, "xll_%s", example->name);
    FARPROC address = GetProcAddress(module, procedure);
    if (address == NULL) { return 1; }
    const double *a = example->arguments;
    const XLOPER12 *value = NULL;
    if (example->count == 1) {
      XLOPER12 *(WINAPI *call)(double) = NULL;
      memcpy((void *)&call, (const void *)&address, sizeof call);
      value = call(a[0]);
    } else {
      XLOPER12 *(WINAPI *call)(double, double, double, double) = NULL;
      memcpy((void *)&call, (const void *)&address, sizeof call);
      value = call(a[0], a[1], a[2], a[3]);
    }
    if (value == NULL || value->xltype != example->type) { return 1; }
    if (example->type == xltypeNum) {
      (void)snprintf(output[i], 256, "%s = %.12g", example->formula, value->val.num);
    } else {
      if (value->val.err != xlerrNum) { return 1; }
      (void)snprintf(output[i], 256, "%s = #NUM!", example->formula);
    }
    (void)puts(output[i]);
  }
  return 0;
}

static int docs_line(FILE *file, char *line, int capacity, unsigned *number) {
  if (fgets(line, capacity, file) == NULL) { return 0; }
  ++*number;
  const size_t length = strcspn(line, "\r\n");
  if (length >= (size_t)capacity) { return 0; }
  line[length] = '\0';
  return 1;
}

static unsigned docs_compare(FILE *file, char output[4][256], unsigned *number) {
  char line[2048] = {0};
  for (unsigned i = 0; i < 5; ++i) {
    const char *expected = i < 4 ? output[i] : "```";
    const int present = docs_line(file, line, (int)sizeof line, number);
    if (!present || strcmp(line, expected) != 0) {
      (void)fprintf(stderr, "docs/excel-xll.md:%u: first differing line\n  document: %s\n  XLL: %s\n",
                    *number, present ? line : "<end of file>", expected);
      return 1;
    }
  }
  return 0;
}

/* Given a missing document or a changed example line, this check fails by line. */
#define UDF(name, id, shape, help) "FLUIDPARTICLES." #id,
static const char *const docs_names[] = {
#include "udf_list.h"
};
#undef UDF

DOCS_ENTRY unsigned docs(HMODULE module) {
  char output[4][256] = {{0}};
  if (docs_examples(module, output) != 0) {
    (void)fprintf(stderr, "XLL documentation example returned an unexpected type\n");
    return 1;
  }
  FILE *file = fopen("docs/excel-xll.md", "r");
  if (file == NULL) { (void)fprintf(stderr, "Missing docs/excel-xll.md\n"); return 1; }
  unsigned seen[sizeof docs_names / sizeof docs_names[0]] = {0};
  char line[2048] = {0};
  unsigned number = 0;
  unsigned markers = 0;
  unsigned differences = 0;
  while (docs_line(file, line, (int)sizeof line, &number)) {
    for (uint64_t i = 0; i < sizeof docs_names / sizeof docs_names[0]; ++i) {
      char cell[128] = {0};
      (void)snprintf(cell, sizeof cell, "| `%s` |", docs_names[i]);
      if (strncmp(line, cell, strlen(cell)) == 0) { ++seen[i]; }
    }
    if (strcmp(line, docs_marker) == 0) {
      ++markers;
      if (!docs_line(file, line, (int)sizeof line, &number) || strcmp(line, "```text") != 0) {
        (void)fprintf(stderr, "docs/excel-xll.md:%u: expected text block after example marker\n", number);
        ++differences;
        break;
      }
      differences += docs_compare(file, output, &number);
    }
  }
  if (ferror(file) != 0 || markers != 1) {
    (void)fprintf(stderr, "docs/excel-xll.md: expected one complete example block\n");
    ++differences;
  }
  (void)fclose(file);
  for (uint64_t i = 0; i < sizeof docs_names / sizeof docs_names[0]; ++i) {
    if (seen[i] != 1) {
      (void)fprintf(stderr, "docs/excel-xll.md: expected one function table row for %s, found %u\n", docs_names[i], seen[i]);
      ++differences;
    }
  }
  return differences;
}

#undef DOCS_ENTRY
