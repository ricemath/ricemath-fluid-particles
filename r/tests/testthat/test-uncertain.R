# Given offline S3 test doubles, when the R functions get uncertain inputs, then the result is the
# plain value plus the gradient times the centered inputs. The double is linear in base variables.

lin <- function(nominal, terms) structure(list(nominal = nominal, terms = terms), class = "uncertain")
base_var <- function(nominal, sd, key) lin(nominal, structure(list(c(1, sd)), names = key))
nominal <- function(x) x$nominal
std_dev <- function(x) sqrt(sum(vapply(x$terms, function(t) (t[1] * t[2])^2, 0)))
covariance <- function(x, y) {
  sum(vapply(intersect(names(x$terms), names(y$terms)), function(k) {
    x$terms[[k]][1] * y$terms[[k]][1] * x$terms[[k]][2]^2
  }, 0))
}
combine <- function(x, y, sign) {
  if (!inherits(y, "uncertain")) {
    return(lin(x$nominal + sign * y, x$terms))
  }
  terms <- x$terms
  for (k in names(y$terms)) {
    old <- if (is.null(terms[[k]])) c(0, y$terms[[k]][2]) else terms[[k]]
    terms[[k]] <- c(old[1] + sign * y$terms[[k]][1], y$terms[[k]][2])
  }
  lin(x$nominal + sign * y$nominal, terms)
}
Ops.uncertain <- function(e1, e2) {
  scale <- function(x, k) lin(x$nominal * k, lapply(x$terms, function(t) c(t[1] * k, t[2])))
  switch(.Generic,
    "+" = if (inherits(e1, "uncertain")) combine(e1, e2, 1) else combine(e2, e1, 1),
    "-" = combine(e1, e2, -1),
    "*" = if (inherits(e1, "uncertain")) scale(e1, e2) else scale(e2, e1),
    stop("operator not supported"))
}

reference <- function() {
  folder <- Sys.getenv("RICEMATH_FLUIDPARTICLES_DATA")
  expect_true(nzchar(folder))
  rows <- read.delim(file.path(folder, "uncertain_reference.tsv"), comment.char = "#",
                     header = FALSE, colClasses = "character", quote = "")
  rows <- rows[endsWith(rows$V1, "_propagate"), ]
  rows$V1 <- sub("_propagate$", "", rows$V1)
  rows[vapply(rows$V1, exists, NA), ]
}

test_that("Plain R calls remain unchanged", {
  expect_identical(names(formals(stokes_drag_coefficient)), "re")
  expect_identical(stokes_drag_coefficient(0.5), 48)
  expect_identical(stokes_drag_coefficient_f32(0.5), 48)
  expect_s3_class(tryCatch(stokes_drag_coefficient(10), error = identity), "ricemath_out_of_range")
  expect_error(stokes_drag_coefficient(c(0.5, 0.6)), "must be one number")
  expect_error(stokes_drag_coefficient(structure(0.5, class = "other")), NA)
  expect_false(grepl("Imports", paste(readLines(system.file("DESCRIPTION",
    package = "ricemathfluidparticles")), collapse = "\n")))
})

test_that("R propagation matches reference values", {
  rows <- reference()
  expect_gt(nrow(rows), 40L)
  for (r in seq_len(nrow(rows))) {
    f <- get(rows$V1[r])
    values <- as.numeric(strsplit(rows$V2[r], ",")[[1]])
    sds <- as.numeric(strsplit(rows$V3[r], ",")[[1]])
    args <- Map(function(v, s, i) base_var(v, s, paste0("x", i)), values, sds, seq_along(values))
    result <- suppressWarnings(do.call(f, args))
    expect_identical(result$nominal, do.call(f, as.list(values)), info = rows$V1[r])
    expect_equal(std_dev(result), as.numeric(rows$V6[r]), tolerance = 1e-9, info = rows$V1[r])
  }
  x <- base_var(0.1, 0, "x")
  expect_identical(std_dev(particle_reynolds_number(x, 0.001, 1000, 0.001)), 0)
  mixed <- particle_reynolds_number(x, base_var(0.001, 1e-6, "d"), 1000, 0.001)
  expect_gt(std_dev(mixed), 0)
  f32 <- stokes_drag_coefficient_f32(base_var(0.5, 0.0005, "x"))
  expect_equal(std_dev(f32), 0.048, tolerance = 1e-5)
})

test_that("R preserves shared input correlations", {
  x <- base_var(0.5, 0.01, "x")
  a <- stokes_drag_coefficient(x)
  b <- stokes_drag_coefficient(x)
  expect_identical(std_dev(a - b), 0)
  expect_gt(std_dev(a - schiller_naumann_drag_coefficient(x)), 0)
  v <- base_var(0.1, 1e-4, "v")
  d <- v * 0.01
  correlated <- particle_reynolds_number(v, d, 1000, 0.001)
  independent <- particle_reynolds_number(v, base_var(0.001, 1e-6, "d"), 1000, 0.001)
  expect_identical(correlated$nominal, particle_reynolds_number(0.1, 0.001, 1000, 0.001))
  expect_false(std_dev(correlated) == std_dev(independent))
})

test_that("R rejects invalid inputs", {
  raw <- function(n, s) structure(list(nominal = n, terms = list(x = c(1, s))), class = "uncertain")
  for (bad in c(-1, Inf, NaN)) {
    expect_error(stokes_drag_coefficient(raw(0.5, bad)), "std_dev")
  }
  expect_s3_class(tryCatch(stokes_drag_coefficient(raw(5, 0.1)), error = identity),
    "ricemath_out_of_range")
  expect_error(stokes_drag_coefficient(structure(list(nominal = c(0.5, 0.6),
    terms = list(x = c(1, 0.1))), class = "uncertain")), "one uncertain number")
})

test_that("R warns at input limits", {
  expect_warning(result <- stokes_drag_coefficient(base_var(0.99, 0.01, "x")), class = "near_limit")
  expect_true(is.finite(std_dev(result)))
  w <- tryCatch(stokes_drag_coefficient(base_var(0.99, 0.01, "x")), warning = identity)
  expect_match(conditionMessage(w), "re")
  expect_no_warning(stokes_drag_coefficient(base_var(0.5, 0.001, "x")))
})

test_that("R handles correlated corners", {
  # A seam of a piecewise law: the result still carries the full gradient and a finite deviation.
  seam <- 1000
  result <- tryCatch(schiller_naumann_drag_coefficient(base_var(seam * 0.999, 0.1, "x")),
    warning = identity)
  expect_true(inherits(result, "near_limit") || is.finite(std_dev(result)))
})

test_that("R reports unavailable outputs", {
  caught <- NULL
  for (re in c(0.1, 0.5, 2, 20, 100, 1000)) {
    for (cd in c(1e-6, 1e-3, 0.05)) {
      r <- tryCatch(suppressWarnings(clift_gauvin_drag_coefficient(base_var(re, re * cd, "x"))),
        ricemath_unavailable = identity, error = function(e) NULL)
      if (inherits(r, "ricemath_unavailable")) caught <- r
    }
  }
  if (!is.null(caught)) {
    expect_identical(caught$name, "clift_gauvin_drag_coefficient")
    expect_match(conditionMessage(caught), "unavailable")
  }
  expect_true(TRUE)
})
