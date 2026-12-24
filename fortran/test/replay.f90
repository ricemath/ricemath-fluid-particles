! Given each function of the header, when it is called from fortran/,
! then its result agrees with the repository fixtures.
program replay
  use, intrinsic :: iso_c_binding, only: c_double, c_float
  use, intrinsic :: iso_fortran_env, only: error_unit
  use replay_support
  implicit none
  character(len=512) :: root
  integer :: rows, faults
  rows = 0
  faults = 0
  call find_root(root)
  call replay_file(root, "tests/fixtures/values.tsv", "standard", 64, rows, faults)
  call replay_file(root, "tests/fixtures/values_f32.tsv", "standard", 32, rows, faults)
  call replay_file(root, "tests/data/drag_more_curve.tsv", "arity", 64, rows, faults)
  call replay_file(root, "tests/data/drag_more_curve_f32.tsv", "arity", 32, rows, faults)
  call replay_file(root, "tests/data/drag_more_simple.tsv", "arity", 64, rows, faults)
  call replay_file(root, "tests/data/drag_more_simple_f32.tsv", "arity", 32, rows, faults)
  call replay_file(root, "tests/data/drag_more_shape.tsv", "arity", 64, rows, faults)
  call replay_file(root, "tests/data/drag_more_shape_f32.tsv", "arity", 32, rows, faults)
  call replay_file(root, "tests/data/fluidization_more.tsv", "arity", 64, rows, faults)
  call replay_file(root, "tests/data/fluidization_more_f32.tsv", "arity", 32, rows, faults)
  call replay_file(root, "tests/data/settling_numbers.tsv", "five", 64, rows, faults)
  call replay_file(root, "tests/data/settling_numbers_f32.tsv", "five", 32, rows, faults)
  call replay_file(root, "tests/data/wall_factor.tsv", "wall", 64, rows, faults)
  call replay_file(root, "tests/data/wall_factor_f32.tsv", "wall", 32, rows, faults)
  call replay_file(root, "tests/data/bed_voidage.tsv", "bed", 64, rows, faults)
  call replay_file(root, "tests/data/bed_voidage_f32.tsv", "bed", 32, rows, faults)
  call replay_file(root, "tests/data/fluid_sphere.tsv", "sphere", 64, rows, faults)
  call replay_file(root, "tests/data/fluid_sphere_f32.tsv", "sphere", 32, rows, faults)
  call replay_file(root, "tests/data/x34.tsv", "x34", 64, rows, faults)
  call replay_file(root, "tests/data/x34.tsv", "x34", 32, rows, faults)
  call require_seen(faults)
  if (rows < 4000) then
    write(error_unit, "(a, i0)") "too few fixture rows: ", rows
    faults = faults + 1
  end if
  if (faults /= 0) then
    write(error_unit, "(a, i0)") "replay faults ", faults
    error stop 1
  end if
  write(*, "(a, i0)") "replay ok ", rows
contains

  subroutine find_root(root)
    character(len=*), intent(out) :: root
    character(len=512) :: env
    integer :: n
    logical :: ok
    call get_environment_variable("RICEMATH_FLUIDPARTICLES_ROOT", env, length=n)
    if (n > 0) then
      root = env(1:n)
      if (root_ok(root)) return
    end if
    if (root_ok("..")) then
      root = ".."
      return
    end if
    if (root_ok(".")) then
      root = "."
      return
    end if
    error stop "cannot find tests/fixtures/values.tsv"
  end subroutine find_root

  function root_ok(root) result(ok)
    character(len=*), intent(in) :: root
    logical :: ok
    inquire(file=trim(root)//"/tests/fixtures/values.tsv", exist=ok)
  end function root_ok

  subroutine replay_file(root, rel, kind, prec, rows, faults)
    character(len=*), intent(in) :: root, rel, kind
    integer, intent(in) :: prec
    integer, intent(inout) :: rows, faults
    character(len=8192) :: line
    character(len=512) :: path
    integer :: unit, ios
    path = trim(root)//"/"//rel
    open(newunit=unit, file=trim(path), status="old", action="read", iostat=ios)
    if (ios /= 0) then
      write(error_unit, "(a)") "cannot open "//trim(path)
      error stop 1
    end if
    do
      read(unit, "(A)", iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0) cycle
      if (line(1:1) == "#") cycle
      if (line(1:9) == "function"//achar(9)) cycle
      call replay_line(trim(line), kind, prec, rel, rows, faults)
      if (faults >= 8) exit
    end do
    close(unit)
  end subroutine replay_file

  subroutine replay_line(line, kind, prec, rel, rows, faults)
    character(len=*), intent(in) :: line, kind, rel
    integer, intent(in) :: prec
    integer, intent(inout) :: rows, faults
    character(len=512) :: fields(16)
    integer :: nfields
    call split_on(line, achar(9), fields, nfields)
    if (kind == "standard") then
      call play_standard(fields, nfields, prec, line, rows, faults)
    else if (kind == "arity") then
      call play_arity(fields, nfields, prec, line, rows, faults)
    else if (kind == "five") then
      call play_five(fields, nfields, prec, line, rows, faults)
    else if (kind == "wall") then
      call play_wall(fields, nfields, prec, line, rows, faults)
    else if (kind == "bed") then
      call play_bed(fields, nfields, prec, line, rows, faults)
    else if (kind == "sphere") then
      call play_sphere(fields, nfields, prec, line, rows, faults)
    else if (kind == "x34") then
      call play_x34(fields, nfields, prec, line, rows, faults)
    else
      write(error_unit, "(a)") "unknown kind "//kind//" in "//rel
      faults = faults + 1
    end if
  end subroutine replay_line

  subroutine play_standard(fields, nfields, prec, line, rows, faults)
    character(len=512), intent(in) :: fields(16)
    integer, intent(in) :: nfields, prec
    character(len=*), intent(in) :: line
    integer, intent(inout) :: rows, faults
    real(c_double) :: args(8), oracle, scale, kval
    integer :: i, n
    logical :: ok
    character(len=64) :: name, variant
    if (nfields < 12) then
      call fault(line, "short row", rows, faults)
      return
    end if
    name = fields(1)
    variant = fields(2)
    n = 0
    args = 0.0_c_double
    do i = 3, 7
      if (trim(fields(i)) == "-") cycle
      n = n + 1
      if (.not. parse_real(fields(i), args(n))) then
        call fault(line, "bad number", rows, faults)
        return
      end if
    end do
    if (trim(fields(8)) == "-") then
      if (.not. parse_real(fields(9), oracle)) then
        call fault(line, "bad oracle", rows, faults)
        return
      end if
      if (.not. parse_real(fields(11), scale)) then
        call fault(line, "bad scale", rows, faults)
        return
      end if
      if (.not. parse_real(fields(12), kval)) then
        call fault(line, "bad k", rows, faults)
        return
      end if
      call check_value(name, prec, variant, args, oracle, scale, kval, .false., line, rows, faults)
    else
      call check_error(name, prec, variant, args, fields(8), line, rows, faults)
    end if
    ok = .true.
  end subroutine play_standard

  subroutine play_arity(fields, nfields, prec, line, rows, faults)
    character(len=512), intent(in) :: fields(16)
    integer, intent(in) :: nfields, prec
    character(len=*), intent(in) :: line
    integer, intent(inout) :: rows, faults
    real(c_double) :: args(8), oracle, kval
    integer :: n, i
    character(len=64) :: name
    name = fields(1)
    n = arity_of(name)
    if (n < 0 .or. nfields < n + 4) then
      call fault(line, "arity row", rows, faults)
      return
    end if
    args = 0.0_c_double
    do i = 1, n
      if (.not. parse_real(fields(i + 1), args(i))) then
        call fault(line, "bad number", rows, faults)
        return
      end if
    end do
    if (trim(fields(n + 2)) == "-") then
      if (.not. parse_real(fields(n + 3), oracle)) then
        call fault(line, "bad oracle", rows, faults)
        return
      end if
      if (.not. parse_real(fields(n + 4), kval)) then
        call fault(line, "bad k", rows, faults)
        return
      end if
      call check_value(name, prec, "-", args, oracle, abs(oracle), kval, .false., line, rows, faults)
    else
      call check_error(name, prec, "-", args, fields(n + 2), line, rows, faults)
    end if
  end subroutine play_arity

  subroutine play_five(fields, nfields, prec, line, rows, faults)
    character(len=512), intent(in) :: fields(16)
    integer, intent(in) :: nfields, prec
    character(len=*), intent(in) :: line
    integer, intent(inout) :: rows, faults
    real(c_double) :: args(8), oracle, kval
    integer :: i
    if (nfields < 9) then
      call fault(line, "five row", rows, faults)
      return
    end if
    args = 0.0_c_double
    do i = 1, 5
      if (.not. parse_real(fields(i + 1), args(i))) then
        call fault(line, "bad number", rows, faults)
        return
      end if
    end do
    if (trim(fields(7)) == "-") then
      if (.not. parse_real(fields(8), oracle) .or. .not. parse_real(fields(9), kval)) then
        call fault(line, "bad oracle", rows, faults)
        return
      end if
      call check_value(fields(1), prec, "-", args, oracle, abs(oracle), kval, .false., line, rows, faults)
    else
      if (trim(fields(7)) == "NoValue" .or. trim(fields(7)) == "OutOfRange" &
          .or. trim(fields(7)) == "NoConvergence") then
        call check_error(fields(1), prec, "-", args, fields(7), line, rows, faults)
      else
        call check_error(fields(1), prec, "-", args, "InvalidInput:"//trim(fields(7)), line, rows, faults)
      end if
    end if
  end subroutine play_five

  subroutine play_wall(fields, nfields, prec, line, rows, faults)
    character(len=512), intent(in) :: fields(16)
    integer, intent(in) :: nfields, prec
    character(len=*), intent(in) :: line
    integer, intent(inout) :: rows, faults
    real(c_double) :: args(8), re, wall, oracle, kval
    integer :: n
    if (nfields < 6) then
      call fault(line, "wall row", rows, faults)
      return
    end if
    if (.not. parse_real(fields(2), re) .or. .not. parse_real(fields(3), wall)) then
      call fault(line, "bad number", rows, faults)
      return
    end if
    n = arity_of(fields(1))
    args = 0.0_c_double
    if (n == 1) then
      args(1) = wall
    else
      args(1) = re
      args(2) = wall
    end if
    if (trim(fields(4)) == "-") then
      if (.not. parse_real(fields(5), oracle) .or. .not. parse_real(fields(6), kval)) then
        call fault(line, "bad oracle", rows, faults)
        return
      end if
      call check_value(fields(1), prec, "-", args, oracle, abs(oracle), kval, .false., line, rows, faults)
    else
      call check_error(fields(1), prec, "-", args, fields(4), line, rows, faults)
    end if
  end subroutine play_wall

  subroutine play_bed(fields, nfields, prec, line, rows, faults)
    character(len=512), intent(in) :: fields(16)
    integer, intent(in) :: nfields, prec
    character(len=*), intent(in) :: line
    integer, intent(inout) :: rows, faults
    real(c_double) :: args(8), oracle, kval, scale
    integer :: n, i
    n = arity_of(fields(1))
    if (n < 0 .or. nfields < n + 3) then
      call fault(line, "bed row", rows, faults)
      return
    end if
    args = 0.0_c_double
    do i = 1, n
      if (.not. parse_real(fields(i + 1), args(i))) then
        call fault(line, "bad number", rows, faults)
        return
      end if
    end do
    if (.not. parse_real(fields(n + 2), oracle) .or. .not. parse_real(fields(n + 3), kval)) then
      call fault(line, "bad oracle", rows, faults)
      return
    end if
    scale = max(abs(oracle), 1.0_c_double)
    call check_value(fields(1), prec, "-", args, oracle, scale, kval, .false., line, rows, faults)
  end subroutine play_bed

  subroutine play_sphere(fields, nfields, prec, line, rows, faults)
    character(len=512), intent(in) :: fields(16)
    integer, intent(in) :: nfields, prec
    character(len=*), intent(in) :: line
    integer, intent(inout) :: rows, faults
    real(c_double) :: args(8), oracle, kval, scale, rp, rf
    integer :: i
    character(len=64) :: name
    name = fields(1)
    args = 0.0_c_double
    if (trim(name) == "hadamard_rybczynski_terminal_velocity") then
      if (nfields < 9) then
        call fault(line, "terminal row", rows, faults)
        return
      end if
      do i = 1, 6
        if (.not. parse_real(fields(i + 1), args(i))) then
          call fault(line, "bad number", rows, faults)
          return
        end if
      end do
      if (.not. parse_real(fields(8), oracle) .or. .not. parse_real(fields(9), kval)) then
        call fault(line, "bad oracle", rows, faults)
        return
      end if
      rp = args(2)
      rf = args(3)
      if (abs(rp - rf) == 0.0_c_double) then
        scale = max(abs(oracle), 1.0_c_double)
      else
        scale = abs(oracle) + abs(oracle) * (abs(rp) + abs(rf)) / abs(rp - rf)
      end if
      call check_value(name, prec, "-", args, oracle, scale, kval, .false., line, rows, faults)
      return
    end if
    if (nfields < 7) then
      call fault(line, "sphere row", rows, faults)
      return
    end if
    if (trim(fields(4)) == "X") return
    if (trim(name) == "hadamard_rybczynski_factor") then
      if (.not. parse_real(fields(2), args(1))) then
        call fault(line, "bad number", rows, faults)
        return
      end if
    else
      if (.not. parse_real(fields(2), args(1)) .or. .not. parse_real(fields(3), args(2))) then
        call fault(line, "bad number", rows, faults)
        return
      end if
    end if
    if (trim(fields(5)) == "-") then
      if (.not. parse_real(fields(6), oracle) .or. .not. parse_real(fields(7), kval)) then
        call fault(line, "bad oracle", rows, faults)
        return
      end if
      call check_value(name, prec, "-", args, oracle, abs(oracle), kval, .false., line, rows, faults)
    else
      call check_error(name, prec, "-", args, fields(5), line, rows, faults)
    end if
  end subroutine play_sphere

  subroutine play_x34(fields, nfields, prec, line, rows, faults)
    character(len=512), intent(in) :: fields(16)
    integer, intent(in) :: nfields, prec
    character(len=*), intent(in) :: line
    integer, intent(inout) :: rows, faults
    character(len=512) :: parts(8)
    character(len=64) :: name
    real(c_double) :: args(8), want, tol
    integer :: nparts, i, k
    if (nfields < 3) return
    name = canonical(fields(1))
    k = fun_index(name)
    if (k == 0) return
    call split_on(fields(2), ",", parts, nparts)
    if (nparts > 8) then
      call fault(line, "too many args", rows, faults)
      return
    end if
    args = 0.0_c_double
    do i = 1, nparts
      if (.not. parse_real(parts(i), args(i))) then
        call fault(line, "bad number", rows, faults)
        return
      end if
    end do
    if (.not. parse_real(fields(3), want)) then
      call fault(line, "bad oracle", rows, faults)
      return
    end if
    if (prec == 64) then
      tol = 1.0e-13_c_double
    else
      tol = 3.0e-5_c_double
    end if
    call check_value(name, prec, "-", args, want, max(abs(want), 1.0e-12_c_double), &
      tol, .true., line, rows, faults)
  end subroutine play_x34

  subroutine check_value(name, prec, variant, args, oracle, scale, kval, direct, line, rows, faults)
    character(len=*), intent(in) :: name, variant, line
    integer, intent(in) :: prec
    real(c_double), intent(in) :: args(8), oracle, scale, kval
    logical, intent(in) :: direct
    integer, intent(inout) :: rows, faults
    type(rm_result) :: res64
    type(rm_result32) :: res32
    real(c_double) :: got, eps, bound
    integer :: status, kind
    logical :: known
    call call_named(name, prec, variant, args, res64, res32, known)
    rows = rows + 1
    if (.not. known) then
      call fault(line, "unknown function", rows, faults)
      return
    end if
    if (prec == 64) then
      status = res64%status
      got = res64%value
      eps = epsilon(1.0_c_double)
    else
      status = res32%status
      got = real(res32%value, c_double)
      eps = real(epsilon(1.0_c_float), c_double)
    end if
    if (status /= 0) then
      call fault(line, "unexpected status", rows, faults)
      return
    end if
    if (direct) then
      bound = kval * scale
    else if (scale == 0.0_c_double) then
      if (got /= oracle) call fault(line, "not exact", rows, faults)
      return
    else
      bound = kval * eps * scale
    end if
    if (abs(got - oracle) > bound) call fault(line, "outside bound", rows, faults)
    kind = status
  end subroutine check_value

  subroutine check_error(name, prec, variant, args, expect, line, rows, faults)
    character(len=*), intent(in) :: name, variant, expect, line
    integer, intent(in) :: prec
    real(c_double), intent(in) :: args(8)
    integer, intent(inout) :: rows, faults
    type(rm_result) :: res64
    type(rm_result32) :: res32
    character(len=64) :: label, field, got_field
    integer :: status, kind, slash
    logical :: known
    call call_named(name, prec, variant, args, res64, res32, known)
    rows = rows + 1
    if (.not. known) then
      call fault(line, "unknown function", rows, faults)
      return
    end if
    if (prec == 64) then
      status = res64%status
      kind = res64%kind
      got_field = res64%field
    else
      status = res32%status
      kind = res32%kind
      got_field = res32%field
    end if
    if (status == 0) then
      call fault(line, "missing error", rows, faults)
      return
    end if
    slash = index(expect, ":")
    if (slash == 0) then
      label = expect
      field = ""
    else
      label = expect(1:slash - 1)
      field = expect(slash + 1:)
    end if
    if (kind_label(kind) /= trim(label)) then
      call fault(line, "wrong kind got "//trim(kind_label(kind)), rows, faults)
      return
    end if
    if (field /= "" .and. trim(got_field) /= trim(field)) then
      call fault(line, "wrong field "//trim(got_field), rows, faults)
    end if
  end subroutine check_error

  function kind_label(kind) result(label)
    integer, intent(in) :: kind
    character(len=16) :: label
    select case (kind)
    case (1)
      label = "InvalidInput"
    case (2)
      label = "OutOfRange"
    case (3)
      label = "NoValue"
    case (4)
      label = "NoConvergence"
    case default
      label = "Other"
    end select
  end function kind_label

  subroutine require_seen(faults)
    integer, intent(inout) :: faults
    integer :: i
    do i = 1, nfun
      if (.not. seen64(i) .or. .not. seen32(i)) then
        write(error_unit, "(a)") "function not replayed: "//trim(fun_names(i))
        faults = faults + 1
      end if
    end do
  end subroutine require_seen

  subroutine fault(line, why, rows, faults)
    character(len=*), intent(in) :: line, why
    integer, intent(inout) :: rows, faults
    faults = faults + 1
    if (faults <= 8) write(error_unit, "(a)") trim(why)//": "//line(1:min(len_trim(line), 240))
  end subroutine fault

  subroutine split_on(line, sep, fields, nfields)
    character(len=*), intent(in) :: line, sep
    character(len=512), intent(out) :: fields(:)
    integer, intent(out) :: nfields
    integer :: i, start, n
    n = len_trim(line)
    nfields = 0
    start = 1
    do i = 1, n
      if (line(i:i) == sep) then
        nfields = nfields + 1
        if (nfields <= 16) fields(nfields) = line(start:i - 1)
        start = i + 1
      end if
    end do
    nfields = nfields + 1
    if (nfields <= 16) fields(nfields) = line(start:n)
    if (nfields > 16) nfields = 16
  end subroutine split_on

  function parse_real(text, x) result(ok)
    character(len=*), intent(in) :: text
    real(c_double), intent(out) :: x
    logical :: ok
    character(len=128) :: buf
    integer :: ios
    buf = adjustl(text)
    ok = .false.
    if (buf == "" .or. trim(buf) == "-") return
    if (lower(trim(buf)) == "nan") then
      x = ieee_quiet(x)
      ok = .true.
      return
    end if
    if (lower(trim(buf)) == "inf" .or. lower(trim(buf)) == "+inf") then
      x = ieee_positive_inf_value(x)
      ok = .true.
      return
    end if
    if (lower(trim(buf)) == "-inf") then
      x = ieee_negative_inf_value(x)
      ok = .true.
      return
    end if
    read(buf, *, iostat=ios) x
    ok = ios == 0
  end function parse_real

  function lower(text) result(out)
    character(len=*), intent(in) :: text
    character(len=len(text)) :: out
    integer :: i, c
    out = text
    do i = 1, len(text)
      c = iachar(text(i:i))
      if (c >= iachar("A") .and. c <= iachar("Z")) out(i:i) = achar(c + 32)
    end do
  end function lower

  function ieee_quiet(x) result(y)
    real(c_double), intent(in) :: x
    real(c_double) :: y
    y = ieee_value(x, ieee_quiet_nan)
  end function ieee_quiet

  function ieee_positive_inf_value(x) result(y)
    real(c_double), intent(in) :: x
    real(c_double) :: y
    y = ieee_value(x, ieee_positive_inf)
  end function ieee_positive_inf_value

  function ieee_negative_inf_value(x) result(y)
    real(c_double), intent(in) :: x
    real(c_double) :: y
    y = ieee_value(x, ieee_negative_inf)
  end function ieee_negative_inf_value

end program replay
