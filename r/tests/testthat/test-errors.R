# Given input the library rejects, when a function is called, then R gets an error.

test_that("a rejected input raises a classed error and the session goes on", {
  e <- expect_error(stokes_drag_coefficient(10), class = "ricemath_out_of_range")
  expect_identical(e$name, "re")
  expect_identical(e$kind, "out_of_range")
  expect_error(stokes_drag_coefficient(-1), class = "ricemath_invalid_input")
  expect_error(stokes_drag_coefficient_f32(NaN), class = "ricemath_invalid_input")
  expect_error(stokes_drag_coefficient(NA), class = "ricemath_invalid_input")
  expect_error(drag_coefficient(99, 1, 1), class = "ricemath_error")
  expect_error(drag_coefficient("no such law", 1, 1), class = "ricemath_error")
  expect_identical(stokes_drag_coefficient(1), 24)
})

test_that("a wrong R type raises an error", {
  expect_error(stokes_drag_coefficient("1"), "must be one number")
  expect_error(stokes_drag_coefficient(c(1, 2)), "must be one number")
  expect_error(terminal_reynolds_number(1, 1, 1), "must be a function")
})

test_that("an error of the drag function comes back to the caller", {
  boom <- function(re) stop("drag probe")
  expect_error(terminal_reynolds_number(boom, 1, 1), "drag probe")
  expect_error(terminal_velocity_f32(boom, 0.01, 2, 1, 1, 1, 1), "drag probe")
  expect_error(terminal_reynolds_number(function(re) stop("x"), 1, 1), "x")
  expect_error(terminal_reynolds_number(function(re) NaN, 1, 1), class = "ricemath_error")
})

test_that("the version and the law codes are given", {
  expect_match(version(), "^[0-9]+\\.[0-9]+\\.[0-9]+")
  expect_identical(drag_coefficient("stokes", 1, 1), drag_coefficient(drag_law[["STOKES"]], 1, 1))
})
