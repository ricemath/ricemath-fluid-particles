# Given the rows of tests/data/x34.tsv, when the two particle motion functions are replayed, then
# the results agree with the oracle, and bad vectors raise errors.

x34_rows <- function() {
  folder <- Sys.getenv("RICEMATH_FLUIDPARTICLES_DATA")
  expect_true(nzchar(folder))
  lines <- readLines(file.path(folder, "x34.tsv"))
  strsplit(lines[nzchar(lines) & !startsWith(lines, "#")], "\t", fixed = TRUE)
}

near <- function(got, want, tol) {
  expect_lte(abs(got - want), tol * max(abs(want), 1e-12))
}

replay_motion <- function(suffix, tol, path_tol) {
  basset <- get(paste0("basset_history_force", suffix))
  step <- get(paste0("particle_trajectory_step", suffix))
  drag <- get(paste0("schiller_naumann_drag_coefficient", suffix))
  seen <- c(basset = 0L, path = 0L)
  for (row in x34_rows()) {
    v <- as.numeric(strsplit(row[2], ",", fixed = TRUE)[[1]])
    want <- as.numeric(row[-(1:2)])
    if (row[1] == "basset") {
      near(basset(v[-(1:4)], v[1], v[2], v[3], v[4]), want[1], tol)
      seen[["basset"]] <- seen[["basset"]] + 1L
    } else if (row[1] == "path") {
      state <- c(0, 0, 0, 0)
      for (i in seq_len(2000L)) {
        state <- step(drag, state, v[1], v[2], v[3], v[4], v[5], v[6:7], v[8] / 2000)
      }
      for (i in 1:4) near(state[i], want[i], path_tol)
      seen[["path"]] <- seen[["path"]] + 1L
    }
  }
  expect_gt(seen[["basset"]], 0L)
  expect_gt(seen[["path"]], 0L)
}

test_that("double precision motion agrees with x34.tsv", {
  replay_motion("", 1e-13, 1e-8)
})

test_that("single precision motion agrees with x34.tsv", {
  replay_motion("_f32", 3e-5, 2e-3)
})

test_that("bad arguments raise errors", {
  expect_error(basset_history_force("a", 0.1, 1e-4, 1000, 1e-3), "numeric vector")
  expect_error(particle_trajectory_step(function(re) 24 / re, c(0, 0), 1e-4, 2650, 1000, 1e-3,
    9.8, c(0, 0), 0.1), "length 4")
  expect_error(particle_trajectory_step(1, c(0, 0, 0, 0), 1e-4, 2650, 1000, 1e-3, 9.8,
    c(0, 0), 0.1), "drag")
  expect_error(basset_history_force(c(0, 1), 0.1, -1, 1000, 1e-3), class = "ricemath_error")
})
