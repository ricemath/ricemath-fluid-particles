program example
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_fluidparticles
  implicit none
  type(rm_result) :: speed, re, bad, good
  speed = settling_velocity(RM_FLUIDPARTICLES_LAW_SCHILLER_NAUMANN, 1.0_c_double, &
    0.0001_c_double, 2650.0_c_double, 1000.0_c_double, 0.001_c_double, 9.80665_c_double)
  re = particle_reynolds_number(speed%value, 0.0001_c_double, 1000.0_c_double, 0.001_c_double)
  if (speed%status == 0_c_int32_t .and. re%status == 0_c_int32_t) then
    write(*, "(a, f8.6, a)") "settling speed: ", speed%value, " m/s"
    write(*, "(a, f6.4)") "Reynolds number: ", re%value
  else
    write(*, "(a)") "error"
  end if
  bad = stokes_drag_coefficient(10.0_c_double)
  write(*, "(a, a, a, a)") trim(error_kind_name(bad%status)), " ", trim(bad%field), &
    " "//trim(bad%reason)
  good = stokes_drag_coefficient(0.5_c_double)
  write(*, "(a, f0.1)") "Stokes Cd: ", good%value
end program example
