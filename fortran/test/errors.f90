! Given input the C library rejects, when a function is called, then the
! caller gets a status and the process does not stop.
program errors
  use, intrinsic :: iso_c_binding, only: c_double, c_float, c_int32_t
  use, intrinsic :: iso_fortran_env, only: error_unit
  use ricemath_fluidparticles
  implicit none
  type(rm_result) :: bad, good, later
  type(rm_result32) :: bad32, good32
  character(len=32) :: text

  bad = stokes_drag_coefficient(10.0_c_double)
  if (bad%status == 0_c_int32_t) call die("stokes 10 returned a value")
  if (bad%kind /= RM_FLUIDPARTICLES_OUT_OF_RANGE) call die("stokes 10 kind")
  if (trim(bad%field) /= "re") call die("stokes 10 field")
  if (trim(error_kind_name(bad%status)) /= "out_of_range") call die("kind name")
  if (error_kind(bad%status) /= RM_FLUIDPARTICLES_OUT_OF_RANGE) call die("error_kind")
  good = stokes_drag_coefficient(0.5_c_double)
  if (good%status /= 0_c_int32_t) call die("call after out_of_range failed")

  bad32 = stokes_drag_coefficient_f32(10.0_c_float)
  if (bad32%status == 0_c_int32_t) call die("f32 stokes 10 returned a value")
  if (bad32%kind /= RM_FLUIDPARTICLES_OUT_OF_RANGE) call die("f32 kind")
  good32 = stokes_drag_coefficient_f32(0.5_c_float)
  if (good32%status /= 0_c_int32_t) call die("f32 call after error failed")

  later = particle_reynolds_number(1.0_c_double, -1.0_c_double, 1000.0_c_double, 0.001_c_double)
  if (later%kind /= RM_FLUIDPARTICLES_INVALID_INPUT) call die("invalid kind")
  if (trim(later%field) /= "diameter") call die("invalid field")
  good = particle_reynolds_number(0.0_c_double, 1.0e-4_c_double, 1000.0_c_double, 0.001_c_double)
  if (good%status /= 0_c_int32_t) call die("call after invalid input failed")

  text = version()
  if (index(text, ".") == 0) call die("version")
  write(*, "(a)") "errors ok"
contains
  subroutine die(msg)
    character(len=*), intent(in) :: msg
    write(error_unit, "(a)") msg
    error stop 1
  end subroutine die
end program errors
