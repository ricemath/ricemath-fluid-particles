# Given each function of the header, when called from R, then it agrees with the C result.

test_that("every function of the header agrees with the C library", {
  path <- Sys.getenv("RICEMATH_FLUIDPARTICLES_C_RESULTS")
  expect_true(nzchar(path))
  rows <- read.delim(path, header = FALSE, colClasses = "character")
  names(rows) <- c("name", "inputs", "status", "value")
  exported <- setdiff(getNamespaceExports("ricemathfluidparticles"), c("version", "drag_law",
    # These take vectors; test-motion.R replays them from tests/data/x34.tsv.
    "basset_history_force", "basset_history_force_f32", "particle_trajectory_step",
    "particle_trajectory_step_f32"))
  expect_setequal(rows$name, exported)
  for (i in seq_len(nrow(rows))) {
    name <- rows$name[i]
    f <- get(name)
    args <- as.list(as.numeric(strsplit(rows$inputs[i], ",", fixed = TRUE)[[1]]))
    if (names(formals(f))[1] == "drag") args <- c(list(function(re) 24 / re), args)
    expect_identical(rows$status[i], "0", info = name)
    got <- tryCatch(do.call(f, args), error = function(e) conditionMessage(e))
    expect_equal(got, as.numeric(rows$value[i]), tolerance = 1e-15, info = name)
  }
})
