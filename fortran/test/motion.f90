module motion_callbacks
  use, intrinsic :: iso_c_binding
  use ricemath_fluidparticles
  implicit none
contains
  function drag(re, ctx) bind(C) result(cd)
    real(c_double), value :: re
    type(c_ptr), value :: ctx
    real(c_double) :: cd
    type(rm_result) :: r
    r = schiller_naumann_drag_coefficient(re)
    cd = r%value
    if (c_associated(ctx)) cd = -1
  end function
  function drag32(re, ctx) bind(C) result(cd)
    real(c_float), value :: re
    type(c_ptr), value :: ctx
    real(c_float) :: cd
    type(rm_result32) :: r
    r = schiller_naumann_drag_coefficient_f32(re)
    cd = r%value
    if (c_associated(ctx)) cd = -1
  end function
end module

! Given generated motion rows, when both precision wrappers run, then forces and paths agree.
program motion
  use motion_callbacks
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  use ricemath_fluidparticles
  implicit none
  character(len=1024) :: root, line, raw
  integer :: unit, ios, tab, second, n, i, j, histories, paths
  real(c_double) :: a(16), want(4), state(4), flow(2)
  real(c_float) :: small(4), f(16)
  type(rm_result) :: force
  type(rm_result32) :: force32
  type(rm_trajectory_result) :: step
  type(rm_trajectory_result_f32) :: step32
  root = '.'
  call get_environment_variable('RICEMATH_FLUIDPARTICLES_ROOT', root, status=ios)
  if (ios /= 0) root = '.'
  open(newunit=unit, file=trim(root)//'/tests/data/x34.tsv', status='old', action='read')
  histories = 0
  paths = 0
  do
    read(unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    tab = index(line, achar(9))
    if (tab == 0) cycle
    if (line(:tab-1) /= 'basset' .and. line(:tab-1) /= 'path') cycle
    second = tab + index(line(tab+1:), achar(9))
    raw = line(tab+1:second-1)
    n = 1
    do i = 1, len_trim(raw)
      if (raw(i:i) == ',') n = n + 1
    end do
    read(raw, *) a(:n)
    f(:n) = real(a(:n), c_float)
    if (line(:tab-1) == 'basset') then
      read(line(second+1:), *) want(1)
      force = basset_history_force(a(5:n), a(1), a(2), a(3), a(4))
      force32 = basset_history_force_f32(f(5:n), f(1), f(2), f(3), f(4))
      if (force%status /= 0 .or. force32%status /= 0) error stop 'history failed'
      call close(force%value, want(1), 1e-13_c_double)
      call close(real(force32%value, c_double), want(1), 3e-5_c_double)
      histories = histories + 1
    else
      read(line(second+1:), *) want
      state = 0
      small = 0
      flow = a(6:7)
      do j = 1, 2000
        step = particle_trajectory_step(c_funloc(drag), state, a(1), a(2), a(3), a(4), &
            a(5), flow, a(8)/2000)
        step32 = particle_trajectory_step_f32(c_funloc(drag32), small, f(1), f(2), f(3), f(4), &
            f(5), f(6:7), f(8)/2000)
        if (step%error%status /= 0 .or. step32%error%status /= 0) error stop 'step failed'
        state = step%state
        small = step32%state
      end do
      do i = 1, 4
        call close(state(i), want(i), 1e-8_c_double)
        call close(real(small(i), c_double), want(i), 2e-3_c_double)
      end do
      paths = paths + 1
    end if
  end do
  close(unit)
  if (histories /= 3 .or. paths /= 2) error stop 'motion rows omitted'
  force = basset_history_force([0.0_c_double], 1.0_c_double, 1.0_c_double, 1.0_c_double, 1.0_c_double)
  if (force%status == 0 .or. force%field /= 'relative_velocity') error stop 'short history'
  force32 = basset_history_force_f32([0.0_c_float, ieee_value(0.0_c_float, ieee_quiet_nan), &
      0.0_c_float], 1.0_c_float, 1.0_c_float, 1.0_c_float, 1.0_c_float)
  if (force32%status == 0 .or. force32%field /= 'relative_velocity') error stop 'nonfinite history'
  step = particle_trajectory_step(c_null_funptr, state, a(1), a(2), a(3), a(4), a(5), flow, a(8))
  if (step%error%status == 0 .or. any(abs(step%state) > 0.0_c_double)) error stop 'null callback'
  print '(a)', 'motion: 3 histories, 2 trajectories, both precisions and errors'
contains
  subroutine close(got, expected, tolerance)
    real(c_double), intent(in) :: got, expected, tolerance
    if (.not. (abs(got-expected) <= tolerance*max(abs(expected), 1e-12_c_double))) error stop 'motion value'
  end subroutine

end program
