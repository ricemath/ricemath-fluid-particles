program page
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use, intrinsic :: iso_fortran_env, only: error_unit
  use ricemath_fluidparticles
  implicit none
  type(rm_result) :: speed, re, bad, good
  character(len=512) :: root, path
  character(len=8192) :: text
  character(len=160) :: line1, line2, line3, line4
  integer :: unit, ios, n
  character(len=512) :: env
  call get_environment_variable("RICEMATH_FLUIDPARTICLES_ROOT", env, length=n)
  if (n > 0) then
    root = env(1:n)
  else
    root = ".."
  end if
  path = trim(root)//"/fortran/README.md"
  open(newunit=unit, file=trim(path), status="old", action="read", iostat=ios)
  if (ios /= 0) then
    write(error_unit, "(a)") "cannot open "//trim(path)
    error stop 1
  end if
  text = ""
  do
    read(unit, "(A)", iostat=ios) line1
    if (ios /= 0) exit
    if (len_trim(text) + len_trim(line1) + 1 < len(text)) then
      text = trim(text)//new_line("a")//trim(line1)
    end if
  end do
  close(unit)
  speed = settling_velocity(RM_FLUIDPARTICLES_LAW_SCHILLER_NAUMANN, 1.0_c_double, &
    0.0001_c_double, 2650.0_c_double, 1000.0_c_double, 0.001_c_double, 9.80665_c_double)
  re = particle_reynolds_number(speed%value, 0.0001_c_double, 1000.0_c_double, 0.001_c_double)
  write(line1, "(a, f8.6, a)") "settling speed: ", speed%value, " m/s"
  write(line2, "(a, f6.4)") "Reynolds number: ", re%value
  bad = stokes_drag_coefficient(10.0_c_double)
  write(line3, "(a, a, a, a)") trim(error_kind_name(bad%status)), " ", trim(bad%field), &
    " "//trim(bad%reason)
  good = stokes_drag_coefficient(0.5_c_double)
  write(line4, "(a, f0.1)") "Stokes Cd: ", good%value
  write(error_unit, "(a)") "DBG1 "//trim(line1)
  write(error_unit, "(a)") "DBG2 "//trim(line2)
  write(error_unit, "(a)") "DBG3 "//trim(line3)
  write(error_unit, "(a)") "DBG4 "//trim(line4)
  if (index(text, trim(line1)) == 0) call missing(line1)
  if (index(text, trim(line2)) == 0) call missing(line2)
  if (index(text, trim(line3)) == 0) call missing(line3)
  if (index(text, trim(line4)) == 0) call missing(line4)
  if (speed%status /= 0_c_int32_t .or. good%status /= 0_c_int32_t) error stop 1
  if (bad%status == 0_c_int32_t) error stop 1
  write(*, "(a)") "page ok"
contains
  subroutine missing(line)
    character(len=*), intent(in) :: line
    write(error_unit, "(a)") "README is missing: "//trim(line)
    error stop 1
  end subroutine missing
end program page
