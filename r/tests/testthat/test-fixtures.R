# Given the fixtures of the repository, when each row is replayed, then the result agrees.

seed_re_max <- c(stokes = 1, oseen = 5, schiller_naumann = 1000)

call_row <- function(row, suffix) {
  name <- row[["function"]]
  f <- get(paste0(name, suffix))
  args <- unlist(row[paste0("a", 1:5)], use.names = FALSE)
  args <- as.list(suppressWarnings(as.numeric(args[args != "-"])))
  variant <- row[["variant"]]
  if (startsWith(name, "terminal_")) {
    law <- get(paste0(variant, "_drag_coefficient", suffix))
    drag <- function(re) tryCatch(law(re), ricemath_error = function(e) NaN)
    if (length(args) == length(formals(f)) - 2L) args <- c(args, seed_re_max[[variant]])
    args <- c(list(drag), args)
  } else if (variant != "-") {
    parts <- strsplit(variant, "/", fixed = TRUE)[[1]]
    shape <- if (length(parts) > 1L) as.numeric(parts[2]) else NaN
    args <- c(list(parts[1], shape), args)
  }
  do.call(f, args)
}

replay <- function(file, suffix, eps) {
  folder <- Sys.getenv("RICEMATH_FLUIDPARTICLES_FIXTURES")
  expect_true(nzchar(folder))
  rows <- read.delim(file.path(folder, file), comment.char = "#", colClasses = "character",
                     check.names = FALSE, quote = "")
  expect_gt(nrow(rows), 2000L)
  faults <- character()
  for (i in seq_len(nrow(rows))) {
    row <- as.list(rows[i, ])
    got <- tryCatch(call_row(row, suffix), error = function(e) e)
    ok <- if (row$error != "-") {
      want <- strsplit(row$error, ":", fixed = TRUE)[[1]]
      kind <- tolower(gsub("([a-z])([A-Z])", "\\1_\\2", want[1]))
      inherits(got, paste0("ricemath_", kind)) && (length(want) < 2L || got$name == want[2])
    } else {
      o <- as.numeric(row$o)
      is.numeric(got) && (identical(got, o) ||
        isTRUE(abs(got - o) <= as.numeric(row$k) * eps * as.numeric(row$scale)))
    }
    if (!ok) {
      shown <- if (is.numeric(got)) format(got, digits = 17) else conditionMessage(got)
      faults <- c(faults, paste(row[["function"]], row$variant, row$a1, row$a2, "got", shown))
    }
  }
  expect_identical(utils::head(faults, 10L), character())
}

test_that("double precision agrees with the fixtures", {
  replay("values.tsv", "", 2^-52)
})

test_that("single precision agrees with the fixtures", {
  replay("values_f32.tsv", "_f32", 2^-23)
})
