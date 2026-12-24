program measured
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_fluidparticles
  implicit none
  type(rm_result) :: plain
  type(rm_measured_result) :: r
  plain = stokes_drag_coefficient(0.5_c_double)
  write(*, "(a, f0.1)") "plain Stokes Cd: ", plain%value
  r = stokes_drag_coefficient(rm_measured(0.5_c_double, 0.005_c_double))
  write(*, "(a, f0.1, a, f0.2)") "measured Stokes Cd: ", r%value, " +/- ", r%std_dev
  write(*, "(a, i0)") "note: ", r%note
  r = stokes_drag_coefficient(rm_measured(0.99_c_double, 0.01_c_double))
  write(*, "(a, f0.2, a, f0.2)") "near the limit: ", r%value, " +/- ", r%std_dev
  write(*, "(a)") trim(note_text(r%note))//": "//trim(r%note_input)
end program measured
