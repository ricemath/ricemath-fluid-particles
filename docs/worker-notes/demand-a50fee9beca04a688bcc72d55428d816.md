Plan: compare _propagate/_u names of the C header with excel-xll/src/udf_list.h.
Finding: all 74 header functions are already in udf_list.h, and xll.c/harness.c expand it into _U forms generically. Only 3 law-code functions are left out (no header form).
Action: add tests/xll_uncertain_coverage.rs (Rust; the project has no pytest) to prove the coverage and the exclusion reasons.
