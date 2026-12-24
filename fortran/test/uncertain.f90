! Given the reference file of the C layer, when each measured generic runs with the correlation
! omitted and supplied, then value, deviation and gradient agree and the nominal value is the plain
! result bit for bit. Exact inputs give zero deviation; a bad deviation names std_dev.
program uncertain
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t, c_int64_t
  use, intrinsic :: iso_fortran_env, only: error_unit
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_positive_inf, ieee_quiet_nan
  use ricemath_fluidparticles
  implicit none
  type(rm_result) :: p
  type(rm_measured_result) :: r
  p = particle_reynolds_number(0.1_c_double, 0.001_c_double, 1000.0_c_double, 0.001_c_double)
  r = particle_reynolds_number(rm_measured(0.1_c_double, 0.0001_c_double), &
    rm_measured(0.001_c_double, 1e-06_c_double), rm_measured(1000.0_c_double, 1.0_c_double), &
    rm_measured(0.001_c_double, 1e-06_c_double))
  call expect(r, p, "particle_reynolds_number", 100.0_c_double, [1000.0_c_double, &
    100000.0_c_double, 0.1_c_double, -100000.0_c_double], 0.2_c_double)
  r = particle_reynolds_number(rm_measured(0.1_c_double, 0.0001_c_double), &
    rm_measured(0.001_c_double, 1e-06_c_double), rm_measured(1000.0_c_double, 1.0_c_double), &
    rm_measured(0.001_c_double, 1e-06_c_double), correlation=eye(4))
  call expect(r, p, "particle_reynolds_number", 100.0_c_double, [1000.0_c_double, &
    100000.0_c_double, 0.1_c_double, -100000.0_c_double], 0.2_c_double)
  r = particle_reynolds_number(rm_measured(0.1_c_double, 0.0_c_double), &
    rm_measured(0.001_c_double, 0.0_c_double), rm_measured(1000.0_c_double, 0.0_c_double), &
    rm_measured(0.001_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("particle_reynolds_number exact")
  p = packed_bed_reynolds_number(0.01_c_double, 0.002_c_double, 1000.0_c_double, &
    0.001_c_double, 0.5_c_double)
  r = packed_bed_reynolds_number(rm_measured(0.01_c_double, 1e-05_c_double), &
    rm_measured(0.002_c_double, 2e-06_c_double), rm_measured(1000.0_c_double, 1.0_c_double), &
    rm_measured(0.001_c_double, 1e-06_c_double), rm_measured(0.5_c_double, 0.0005_c_double))
  call expect(r, p, "packed_bed_reynolds_number", 40.0_c_double, [4000.0_c_double, &
    20000.0_c_double, 0.04_c_double, -40000.0_c_double, 80.0_c_double], 0.08944271909999159_c_double)
  r = packed_bed_reynolds_number(rm_measured(0.01_c_double, 1e-05_c_double), &
    rm_measured(0.002_c_double, 2e-06_c_double), rm_measured(1000.0_c_double, 1.0_c_double), &
    rm_measured(0.001_c_double, 1e-06_c_double), rm_measured(0.5_c_double, 0.0005_c_double), &
    correlation=eye(5))
  call expect(r, p, "packed_bed_reynolds_number", 40.0_c_double, [4000.0_c_double, &
    20000.0_c_double, 0.04_c_double, -40000.0_c_double, 80.0_c_double], 0.08944271909999159_c_double)
  r = packed_bed_reynolds_number(rm_measured(0.01_c_double, 0.0_c_double), &
    rm_measured(0.002_c_double, 0.0_c_double), rm_measured(1000.0_c_double, 0.0_c_double), &
    rm_measured(0.001_c_double, 0.0_c_double), rm_measured(0.5_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("packed_bed_reynolds_number exact")
  p = archimedes_number(0.0001_c_double, 2650.0_c_double, 1000.0_c_double, 0.001_c_double, &
    9.80665_c_double)
  r = archimedes_number(rm_measured(0.0001_c_double, 1e-07_c_double), &
    rm_measured(2650.0_c_double, 2.65_c_double), rm_measured(1000.0_c_double, 1.0_c_double), &
    rm_measured(0.001_c_double, 1e-06_c_double), &
    rm_measured(9.80665_c_double, 0.00980665_c_double))
  call expect(r, p, "archimedes_number", 16.1809725_c_double, [485429.175_c_double, &
    0.00980665_c_double, 0.0063743225_c_double, -32361.945_c_double, 1.65_c_double], 0.06619307142879155_c_double)
  r = archimedes_number(rm_measured(0.0001_c_double, 1e-07_c_double), &
    rm_measured(2650.0_c_double, 2.65_c_double), rm_measured(1000.0_c_double, 1.0_c_double), &
    rm_measured(0.001_c_double, 1e-06_c_double), &
    rm_measured(9.80665_c_double, 0.00980665_c_double), correlation=eye(5))
  call expect(r, p, "archimedes_number", 16.1809725_c_double, [485429.175_c_double, &
    0.00980665_c_double, 0.0063743225_c_double, -32361.945_c_double, 1.65_c_double], 0.06619307142879155_c_double)
  r = archimedes_number(rm_measured(0.0001_c_double, 0.0_c_double), &
    rm_measured(2650.0_c_double, 0.0_c_double), rm_measured(1000.0_c_double, 0.0_c_double), &
    rm_measured(0.001_c_double, 0.0_c_double), rm_measured(9.80665_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("archimedes_number exact")
  p = stokes_drag_coefficient(0.25_c_double)
  r = stokes_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double))
  call expect(r, p, "stokes_drag_coefficient", 96.0_c_double, [-384.0_c_double], 0.096_c_double)
  r = stokes_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double), correlation=eye(1))
  call expect(r, p, "stokes_drag_coefficient", 96.0_c_double, [-384.0_c_double], 0.096_c_double)
  r = stokes_drag_coefficient(rm_measured(0.25_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("stokes_drag_coefficient exact")
  p = oseen_drag_coefficient(0.25_c_double)
  r = oseen_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double))
  call expect(r, p, "oseen_drag_coefficient", 100.5_c_double, [-384.0_c_double], 0.096_c_double)
  r = oseen_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double), correlation=eye(1))
  call expect(r, p, "oseen_drag_coefficient", 100.5_c_double, [-384.0_c_double], 0.096_c_double)
  r = oseen_drag_coefficient(rm_measured(0.25_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("oseen_drag_coefficient exact")
  p = schiller_naumann_drag_coefficient(0.25_c_double)
  r = schiller_naumann_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double))
  call expect(r, p, "schiller_naumann_drag_coefficient", 101.55580863021217_c_double, [ &
    -390.9558724050256_c_double], 0.0977389681012564_c_double)
  r = schiller_naumann_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double), &
    correlation=eye(1))
  call expect(r, p, "schiller_naumann_drag_coefficient", 101.55580863021217_c_double, [ &
    -390.9558724050256_c_double], 0.0977389681012564_c_double)
  r = schiller_naumann_drag_coefficient(rm_measured(0.25_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("schiller_naumann_drag_coefficient exact")
  p = clift_gauvin_drag_coefficient(0.25_c_double)
  r = clift_gauvin_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double))
  call expect(r, p, "clift_gauvin_drag_coefficient", 101.70849870393594_c_double, [ &
    -391.3752674461472_c_double], 0.0978438168615368_c_double)
  r = clift_gauvin_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double), &
    correlation=eye(1))
  call expect(r, p, "clift_gauvin_drag_coefficient", 101.70849870393594_c_double, [ &
    -391.3752674461472_c_double], 0.0978438168615368_c_double)
  r = clift_gauvin_drag_coefficient(rm_measured(0.25_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("clift_gauvin_drag_coefficient exact")
  p = haider_levenspiel_drag_coefficient(0.25_c_double)
  r = haider_levenspiel_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double))
  call expect(r, p, "haider_levenspiel_drag_coefficient", 103.0814040952617_c_double, [ &
    -394.0300171105162_c_double], 0.09850750427762905_c_double)
  r = haider_levenspiel_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double), &
    correlation=eye(1))
  call expect(r, p, "haider_levenspiel_drag_coefficient", 103.0814040952617_c_double, [ &
    -394.0300171105162_c_double], 0.09850750427762905_c_double)
  r = haider_levenspiel_drag_coefficient(rm_measured(0.25_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("haider_levenspiel_drag_coefficient exact")
  p = morrison_drag_coefficient(0.25_c_double)
  r = morrison_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double))
  call expect(r, p, "morrison_drag_coefficient", 96.30750921230023_c_double, [ &
    -383.4506396437625_c_double], 0.09586265991094062_c_double)
  r = morrison_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double), correlation=eye(1))
  call expect(r, p, "morrison_drag_coefficient", 96.30750921230023_c_double, [ &
    -383.4506396437625_c_double], 0.09586265991094062_c_double)
  r = morrison_drag_coefficient(rm_measured(0.25_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("morrison_drag_coefficient exact")
  p = almedeij_drag_coefficient(0.25_c_double)
  r = almedeij_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double))
  call expect(r, p, "almedeij_drag_coefficient", 96.0260030549544_c_double, [ &
    -383.7611898523398_c_double], 0.09594029746308494_c_double)
  r = almedeij_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double), correlation=eye(1))
  call expect(r, p, "almedeij_drag_coefficient", 96.0260030549544_c_double, [ &
    -383.7611898523398_c_double], 0.09594029746308494_c_double)
  r = almedeij_drag_coefficient(rm_measured(0.25_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("almedeij_drag_coefficient exact")
  p = ceylan_drag_coefficient(0.25_c_double)
  r = ceylan_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double))
  call expect(r, p, "ceylan_drag_coefficient", 95.01153902341193_c_double, [ &
    -358.16431061949385_c_double], 0.08954107765487346_c_double)
  r = ceylan_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double), correlation=eye(1))
  call expect(r, p, "ceylan_drag_coefficient", 95.01153902341193_c_double, [ &
    -358.16431061949385_c_double], 0.08954107765487346_c_double)
  r = ceylan_drag_coefficient(rm_measured(0.25_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("ceylan_drag_coefficient exact")
  p = cheng_drag_coefficient(0.25_c_double)
  r = cheng_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double))
  call expect(r, p, "cheng_drag_coefficient", 98.74558306457341_c_double, [ &
    -384.18371097988825_c_double], 0.09604592774497206_c_double)
  r = cheng_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double), correlation=eye(1))
  call expect(r, p, "cheng_drag_coefficient", 98.74558306457341_c_double, [ &
    -384.18371097988825_c_double], 0.09604592774497206_c_double)
  r = cheng_drag_coefficient(rm_measured(0.25_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("cheng_drag_coefficient exact")
  p = khan_richardson_drag_coefficient(0.25_c_double)
  r = khan_richardson_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double))
  call expect(r, p, "khan_richardson_drag_coefficient", 98.36877018437657_c_double, [ &
    -374.23615284912563_c_double], 0.09355903821228141_c_double)
  r = khan_richardson_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double), &
    correlation=eye(1))
  call expect(r, p, "khan_richardson_drag_coefficient", 98.36877018437657_c_double, [ &
    -374.23615284912563_c_double], 0.09355903821228141_c_double)
  r = khan_richardson_drag_coefficient(rm_measured(0.25_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("khan_richardson_drag_coefficient exact")
  p = swamee_ojha_drag_coefficient(0.25_c_double)
  r = swamee_ojha_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double))
  call expect(r, p, "swamee_ojha_drag_coefficient", 99.6074070785603_c_double, [ &
    -385.87019317920095_c_double], 0.09646754829480024_c_double)
  r = swamee_ojha_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double), correlation=eye(1))
  call expect(r, p, "swamee_ojha_drag_coefficient", 99.6074070785603_c_double, [ &
    -385.87019317920095_c_double], 0.09646754829480024_c_double)
  r = swamee_ojha_drag_coefficient(rm_measured(0.25_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("swamee_ojha_drag_coefficient exact")
  p = rouse_drag_coefficient(0.25_c_double)
  r = rouse_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double))
  call expect(r, p, "rouse_drag_coefficient", 102.34_c_double, [-396.0_c_double], 0.099_c_double)
  r = rouse_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double), correlation=eye(1))
  call expect(r, p, "rouse_drag_coefficient", 102.34_c_double, [-396.0_c_double], 0.099_c_double)
  r = rouse_drag_coefficient(rm_measured(0.25_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("rouse_drag_coefficient exact")
  p = engelund_hansen_drag_coefficient(0.25_c_double)
  r = engelund_hansen_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double))
  call expect(r, p, "engelund_hansen_drag_coefficient", 97.5_c_double, [-384.0_c_double], 0.096_c_double)
  r = engelund_hansen_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double), &
    correlation=eye(1))
  call expect(r, p, "engelund_hansen_drag_coefficient", 97.5_c_double, [-384.0_c_double], 0.096_c_double)
  r = engelund_hansen_drag_coefficient(rm_measured(0.25_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("engelund_hansen_drag_coefficient exact")
  p = graf_drag_coefficient(0.25_c_double)
  r = graf_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double))
  call expect(r, p, "graf_drag_coefficient", 101.11666666666666_c_double, [ &
    -387.24444444444447_c_double], 0.09681111111111111_c_double)
  r = graf_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double), correlation=eye(1))
  call expect(r, p, "graf_drag_coefficient", 101.11666666666666_c_double, [ &
    -387.24444444444447_c_double], 0.09681111111111111_c_double)
  r = graf_drag_coefficient(rm_measured(0.25_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("graf_drag_coefficient exact")
  p = mikhailov_freire_drag_coefficient(0.25_c_double)
  r = mikhailov_freire_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double))
  call expect(r, p, "mikhailov_freire_drag_coefficient", 100.26961491080347_c_double, [ &
    -388.3309968997173_c_double], 0.09708274922492934_c_double)
  r = mikhailov_freire_drag_coefficient(rm_measured(0.25_c_double, 0.00025_c_double), &
    correlation=eye(1))
  call expect(r, p, "mikhailov_freire_drag_coefficient", 100.26961491080347_c_double, [ &
    -388.3309968997173_c_double], 0.09708274922492934_c_double)
  r = mikhailov_freire_drag_coefficient(rm_measured(0.25_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("mikhailov_freire_drag_coefficient exact")
  p = haider_levenspiel_shape_drag_coefficient(10.0_c_double, 0.8_c_double)
  r = haider_levenspiel_shape_drag_coefficient(rm_measured(10.0_c_double, 0.01_c_double), &
    rm_measured(0.8_c_double, 0.0008_c_double))
  call expect(r, p, "haider_levenspiel_shape_drag_coefficient", 4.773521886024261_c_double, [ &
    -0.3445974648290805_c_double, -3.3463341053848037_c_double], 0.004363648762374706_c_double)
  r = haider_levenspiel_shape_drag_coefficient(rm_measured(10.0_c_double, 0.01_c_double), &
    rm_measured(0.8_c_double, 0.0008_c_double), correlation=eye(2))
  call expect(r, p, "haider_levenspiel_shape_drag_coefficient", 4.773521886024261_c_double, [ &
    -0.3445974648290805_c_double, -3.3463341053848037_c_double], 0.004363648762374706_c_double)
  r = haider_levenspiel_shape_drag_coefficient(rm_measured(10.0_c_double, 0.0_c_double), &
    rm_measured(0.8_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("haider_levenspiel_shape_drag_coefficient exact")
  p = ganser_drag_coefficient(10.0_c_double, 0.8_c_double)
  r = ganser_drag_coefficient(rm_measured(10.0_c_double, 0.01_c_double), &
    rm_measured(0.8_c_double, 0.0008_c_double))
  call expect(r, p, "ganser_drag_coefficient", 5.1615544752116005_c_double, [ &
    -0.34578135335329735_c_double, -7.488235225470523_c_double], 0.006916908354138388_c_double)
  r = ganser_drag_coefficient(rm_measured(10.0_c_double, 0.01_c_double), &
    rm_measured(0.8_c_double, 0.0008_c_double), correlation=eye(2))
  call expect(r, p, "ganser_drag_coefficient", 5.1615544752116005_c_double, [ &
    -0.34578135335329735_c_double, -7.488235225470523_c_double], 0.006916908354138388_c_double)
  r = ganser_drag_coefficient(rm_measured(10.0_c_double, 0.0_c_double), &
    rm_measured(0.8_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("ganser_drag_coefficient exact")
  p = ergun_minimum_fluidization_reynolds(1000.0_c_double, 0.4_c_double, 0.8_c_double)
  r = ergun_minimum_fluidization_reynolds(rm_measured(1000.0_c_double, 1.0_c_double), &
    rm_measured(0.4_c_double, 0.0004_c_double), rm_measured(0.8_c_double, 0.0008_c_double))
  call expect(r, p, "ergun_minimum_fluidization_reynolds", 0.4519339772476968_c_double, [ &
    0.00044880089504695_c_double, 4.10878640092913_c_double, 1.1180858848664414_c_double], 0.0019242236416146161_c_double)
  r = ergun_minimum_fluidization_reynolds(rm_measured(1000.0_c_double, 1.0_c_double), &
    rm_measured(0.4_c_double, 0.0004_c_double), rm_measured(0.8_c_double, 0.0008_c_double), &
    correlation=eye(3))
  call expect(r, p, "ergun_minimum_fluidization_reynolds", 0.4519339772476968_c_double, [ &
    0.00044880089504695_c_double, 4.10878640092913_c_double, 1.1180858848664414_c_double], 0.0019242236416146161_c_double)
  r = ergun_minimum_fluidization_reynolds(rm_measured(1000.0_c_double, 0.0_c_double), &
    rm_measured(0.4_c_double, 0.0_c_double), rm_measured(0.8_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("ergun_minimum_fluidization_reynolds exact")
  p = wen_yu_minimum_fluidization_reynolds(1000.0_c_double)
  r = wen_yu_minimum_fluidization_reynolds(rm_measured(1000.0_c_double, 1.0_c_double))
  call expect(r, p, "wen_yu_minimum_fluidization_reynolds", 0.6_c_double, [ &
    0.0005947521865889213_c_double], 0.0005947521865889213_c_double)
  r = wen_yu_minimum_fluidization_reynolds(rm_measured(1000.0_c_double, 1.0_c_double), &
    correlation=eye(1))
  call expect(r, p, "wen_yu_minimum_fluidization_reynolds", 0.6_c_double, [ &
    0.0005947521865889213_c_double], 0.0005947521865889213_c_double)
  r = wen_yu_minimum_fluidization_reynolds(rm_measured(1000.0_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("wen_yu_minimum_fluidization_reynolds exact")
  p = chitester_minimum_fluidization_reynolds(1000.0_c_double)
  r = chitester_minimum_fluidization_reynolds(rm_measured(1000.0_c_double, 1.0_c_double))
  call expect(r, p, "chitester_minimum_fluidization_reynolds", 0.8480963853849645_c_double, [ &
    0.0008359252548065018_c_double], 0.0008359252548065018_c_double)
  r = chitester_minimum_fluidization_reynolds(rm_measured(1000.0_c_double, 1.0_c_double), &
    correlation=eye(1))
  call expect(r, p, "chitester_minimum_fluidization_reynolds", 0.8480963853849645_c_double, [ &
    0.0008359252548065018_c_double], 0.0008359252548065018_c_double)
  r = chitester_minimum_fluidization_reynolds(rm_measured(1000.0_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("chitester_minimum_fluidization_reynolds exact")
  p = grace_minimum_fluidization_reynolds(1000.0_c_double)
  r = grace_minimum_fluidization_reynolds(rm_measured(1000.0_c_double, 1.0_c_double))
  call expect(r, p, "grace_minimum_fluidization_reynolds", 0.7399355761605149_c_double, [ &
    0.0007301376892724873_c_double], 0.0007301376892724873_c_double)
  r = grace_minimum_fluidization_reynolds(rm_measured(1000.0_c_double, 1.0_c_double), &
    correlation=eye(1))
  call expect(r, p, "grace_minimum_fluidization_reynolds", 0.7399355761605149_c_double, [ &
    0.0007301376892724873_c_double], 0.0007301376892724873_c_double)
  r = grace_minimum_fluidization_reynolds(rm_measured(1000.0_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("grace_minimum_fluidization_reynolds exact")
  p = wen_yu_voidage_inertial(0.5_c_double)
  r = wen_yu_voidage_inertial(rm_measured(0.5_c_double, 0.0005_c_double))
  call expect(r, p, "wen_yu_voidage_inertial", 0.5226882482180263_c_double, [ &
    -0.3484588321453509_c_double], 0.00017422941607267545_c_double)
  r = wen_yu_voidage_inertial(rm_measured(0.5_c_double, 0.0005_c_double), correlation=eye(1))
  call expect(r, p, "wen_yu_voidage_inertial", 0.5226882482180263_c_double, [ &
    -0.3484588321453509_c_double], 0.00017422941607267545_c_double)
  r = wen_yu_voidage_inertial(rm_measured(0.5_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("wen_yu_voidage_inertial exact")
  p = wen_yu_voidage_viscous(0.5_c_double)
  r = wen_yu_voidage_viscous(rm_measured(0.5_c_double, 0.0005_c_double))
  call expect(r, p, "wen_yu_voidage_viscous", 0.547684990242093_c_double, [ &
    -0.5202609203200258_c_double], 0.00026013046016001287_c_double)
  r = wen_yu_voidage_viscous(rm_measured(0.5_c_double, 0.0005_c_double), correlation=eye(1))
  call expect(r, p, "wen_yu_voidage_viscous", 0.547684990242093_c_double, [ &
    -0.5202609203200258_c_double], 0.00026013046016001287_c_double)
  r = wen_yu_voidage_viscous(rm_measured(0.5_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("wen_yu_voidage_viscous exact")
  p = richardson_zaki_exponent(0.05_c_double, 0.1_c_double)
  r = richardson_zaki_exponent(rm_measured(0.05_c_double, 5e-05_c_double), &
    rm_measured(0.1_c_double, 0.0001_c_double))
  call expect(r, p, "richardson_zaki_exponent", 6.6_c_double, [0.0_c_double, 19.5_c_double], 0.00195_c_double)
  r = richardson_zaki_exponent(rm_measured(0.05_c_double, 5e-05_c_double), &
    rm_measured(0.1_c_double, 0.0001_c_double), correlation=eye(2))
  call expect(r, p, "richardson_zaki_exponent", 6.6_c_double, [0.0_c_double, 19.5_c_double], 0.00195_c_double)
  r = richardson_zaki_exponent(rm_measured(0.05_c_double, 0.0_c_double), &
    rm_measured(0.1_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("richardson_zaki_exponent exact")
  p = garside_al_dibouni_exponent(0.5_c_double)
  r = garside_al_dibouni_exponent(rm_measured(0.5_c_double, 0.0005_c_double))
  call expect(r, p, "garside_al_dibouni_exponent", 4.977928817208464_c_double, [ &
    -0.20855209877367123_c_double], 0.0001042760493868356_c_double)
  r = garside_al_dibouni_exponent(rm_measured(0.5_c_double, 0.0005_c_double), correlation=eye(1))
  call expect(r, p, "garside_al_dibouni_exponent", 4.977928817208464_c_double, [ &
    -0.20855209877367123_c_double], 0.0001042760493868356_c_double)
  r = garside_al_dibouni_exponent(rm_measured(0.5_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("garside_al_dibouni_exponent exact")
  p = rowe_exponent(0.5_c_double)
  r = rowe_exponent(rm_measured(0.5_c_double, 0.0005_c_double))
  call expect(r, p, "rowe_exponent", 4.477842744100174_c_double, [-0.3018288907185941_c_double], 0.00015091444535929706_c_double)
  r = rowe_exponent(rm_measured(0.5_c_double, 0.0005_c_double), correlation=eye(1))
  call expect(r, p, "rowe_exponent", 4.477842744100174_c_double, [-0.3018288907185941_c_double], 0.00015091444535929706_c_double)
  r = rowe_exponent(rm_measured(0.5_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("rowe_exponent exact")
  p = hindered_settling_velocity(1.0_c_double, 0.5_c_double, 3.0_c_double)
  r = hindered_settling_velocity(rm_measured(1.0_c_double, 0.001_c_double), &
    rm_measured(0.5_c_double, 0.0005_c_double), rm_measured(3.0_c_double, 0.003_c_double))
  call expect(r, p, "hindered_settling_velocity", 0.125_c_double, [0.125_c_double, &
    0.75_c_double, -0.08664339756999316_c_double], 0.0004730895317825655_c_double)
  r = hindered_settling_velocity(rm_measured(1.0_c_double, 0.001_c_double), &
    rm_measured(0.5_c_double, 0.0005_c_double), rm_measured(3.0_c_double, 0.003_c_double), &
    correlation=eye(3))
  call expect(r, p, "hindered_settling_velocity", 0.125_c_double, [0.125_c_double, &
    0.75_c_double, -0.08664339756999316_c_double], 0.0004730895317825655_c_double)
  r = hindered_settling_velocity(rm_measured(1.0_c_double, 0.0_c_double), &
    rm_measured(0.5_c_double, 0.0_c_double), rm_measured(3.0_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("hindered_settling_velocity exact")
  p = expanded_bed_voidage(0.2_c_double, 1.0_c_double, 3.0_c_double)
  r = expanded_bed_voidage(rm_measured(0.2_c_double, 0.0002_c_double), &
    rm_measured(1.0_c_double, 0.001_c_double), rm_measured(3.0_c_double, 0.003_c_double))
  call expect(r, p, "expanded_bed_voidage", 0.5848035476425733_c_double, [ &
    0.9746725794042886_c_double, -0.19493451588085775_c_double, 0.10457833343354656_c_double], 0.00041764647894726843_c_double)
  r = expanded_bed_voidage(rm_measured(0.2_c_double, 0.0002_c_double), &
    rm_measured(1.0_c_double, 0.001_c_double), rm_measured(3.0_c_double, 0.003_c_double), &
    correlation=eye(3))
  call expect(r, p, "expanded_bed_voidage", 0.5848035476425733_c_double, [ &
    0.9746725794042886_c_double, -0.19493451588085775_c_double, 0.10457833343354656_c_double], 0.00041764647894726843_c_double)
  r = expanded_bed_voidage(rm_measured(0.2_c_double, 0.0_c_double), &
    rm_measured(1.0_c_double, 0.0_c_double), rm_measured(3.0_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("expanded_bed_voidage exact")
  p = ergun_pressure_gradient(0.001953125_c_double, 0.5_c_double, 0.015625_c_double, &
    1024.0_c_double, 0.0009765625_c_double)
  r = ergun_pressure_gradient(rm_measured(0.001953125_c_double, 1.953125e-06_c_double), &
    rm_measured(0.5_c_double, 0.0005_c_double), &
    rm_measured(0.015625_c_double, 1.5625e-05_c_double), &
    rm_measured(1024.0_c_double, 1.024_c_double), &
    rm_measured(0.0009765625_c_double, 9.765625e-07_c_double))
  call expect(r, p, "ergun_pressure_gradient", 2096.0_c_double, [-1687552.0_c_double, &
    -19168.0_c_double, 191488.0_c_double, 0.875_c_double, 1228800.0_c_double], 10.672935491232016_c_double)
  r = ergun_pressure_gradient(rm_measured(0.001953125_c_double, 1.953125e-06_c_double), &
    rm_measured(0.5_c_double, 0.0005_c_double), &
    rm_measured(0.015625_c_double, 1.5625e-05_c_double), &
    rm_measured(1024.0_c_double, 1.024_c_double), &
    rm_measured(0.0009765625_c_double, 9.765625e-07_c_double), correlation=eye(5))
  call expect(r, p, "ergun_pressure_gradient", 2096.0_c_double, [-1687552.0_c_double, &
    -19168.0_c_double, 191488.0_c_double, 0.875_c_double, 1228800.0_c_double], 10.672935491232016_c_double)
  r = ergun_pressure_gradient(rm_measured(0.001953125_c_double, 0.0_c_double), &
    rm_measured(0.5_c_double, 0.0_c_double), rm_measured(0.015625_c_double, 0.0_c_double), &
    rm_measured(1024.0_c_double, 0.0_c_double), rm_measured(0.0009765625_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("ergun_pressure_gradient exact")
  p = kta_pressure_gradient(0.001953125_c_double, 0.375_c_double, 0.00030517578125_c_double, &
    1024.0_c_double, 0.0009765625_c_double)
  r = kta_pressure_gradient(rm_measured(0.001953125_c_double, 1.953125e-06_c_double), &
    rm_measured(0.375_c_double, 0.000375_c_double), &
    rm_measured(0.00030517578125_c_double, 3.0517578125e-07_c_double), &
    rm_measured(1024.0_c_double, 1.024_c_double), &
    rm_measured(0.0009765625_c_double, 9.765625e-07_c_double))
  call expect(r, p, "kta_pressure_gradient", 94.32870370370371_c_double, [ &
    -95792.5925925926_c_double, -1053.9814814814815_c_double, 314216.2962962963_c_double, &
    0.00152587890625_c_double, 94992.5925925926_c_double], 0.4571922027400189_c_double)
  r = kta_pressure_gradient(rm_measured(0.001953125_c_double, 1.953125e-06_c_double), &
    rm_measured(0.375_c_double, 0.000375_c_double), &
    rm_measured(0.00030517578125_c_double, 3.0517578125e-07_c_double), &
    rm_measured(1024.0_c_double, 1.024_c_double), &
    rm_measured(0.0009765625_c_double, 9.765625e-07_c_double), correlation=eye(5))
  call expect(r, p, "kta_pressure_gradient", 94.32870370370371_c_double, [ &
    -95792.5925925926_c_double, -1053.9814814814815_c_double, 314216.2962962963_c_double, &
    0.00152587890625_c_double, 94992.5925925926_c_double], 0.4571922027400189_c_double)
  r = kta_pressure_gradient(rm_measured(0.001953125_c_double, 0.0_c_double), &
    rm_measured(0.375_c_double, 0.0_c_double), &
    rm_measured(0.00030517578125_c_double, 0.0_c_double), &
    rm_measured(1024.0_c_double, 0.0_c_double), rm_measured(0.0009765625_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("kta_pressure_gradient exact")
  p = kozeny_carman_pressure_gradient(0.001953125_c_double, 0.5_c_double, 0.001953125_c_double, &
    1024.0_c_double, 0.0009765625_c_double)
  r = kozeny_carman_pressure_gradient(rm_measured(0.001953125_c_double, 1.953125e-06_c_double), &
    rm_measured(0.5_c_double, 0.0005_c_double), &
    rm_measured(0.001953125_c_double, 1.953125e-06_c_double), &
    rm_measured(1024.0_c_double, 1.024_c_double), &
    rm_measured(0.0009765625_c_double, 9.765625e-07_c_double))
  call expect(r, p, "kozeny_carman_pressure_gradient", 180.0_c_double, [-184320.0_c_double, &
    -1800.0_c_double, 92160.0_c_double, 0.0_c_double, 184320.0_c_double], 1.0021975853094038_c_double)
  r = kozeny_carman_pressure_gradient(rm_measured(0.001953125_c_double, 1.953125e-06_c_double), &
    rm_measured(0.5_c_double, 0.0005_c_double), &
    rm_measured(0.001953125_c_double, 1.953125e-06_c_double), &
    rm_measured(1024.0_c_double, 1.024_c_double), &
    rm_measured(0.0009765625_c_double, 9.765625e-07_c_double), correlation=eye(5))
  call expect(r, p, "kozeny_carman_pressure_gradient", 180.0_c_double, [-184320.0_c_double, &
    -1800.0_c_double, 92160.0_c_double, 0.0_c_double, 184320.0_c_double], 1.0021975853094038_c_double)
  r = kozeny_carman_pressure_gradient(rm_measured(0.001953125_c_double, 0.0_c_double), &
    rm_measured(0.5_c_double, 0.0_c_double), rm_measured(0.001953125_c_double, 0.0_c_double), &
    rm_measured(1024.0_c_double, 0.0_c_double), rm_measured(0.0009765625_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("kozeny_carman_pressure_gradient exact")
  p = ergun_superficial_velocity(0.001953125_c_double, 0.5_c_double, 2096.0_c_double, &
    1024.0_c_double, 0.0009765625_c_double)
  r = ergun_superficial_velocity(rm_measured(0.001953125_c_double, 1.953125e-06_c_double), &
    rm_measured(0.5_c_double, 0.0005_c_double), rm_measured(2096.0_c_double, 2.096_c_double), &
    rm_measured(1024.0_c_double, 1.024_c_double), &
    rm_measured(0.0009765625_c_double, 9.765625e-07_c_double))
  call expect(r, p, "ergun_superficial_velocity", 0.015625_c_double, [ &
    8.81283422459893_c_double, 0.10010026737967914_c_double, 5.22225935828877e-06_c_double, &
    -4.5694769385026734e-06_c_double, -6.4171122994652405_c_double], 5.4610128700827584e-05_c_double)
  r = ergun_superficial_velocity(rm_measured(0.001953125_c_double, 1.953125e-06_c_double), &
    rm_measured(0.5_c_double, 0.0005_c_double), rm_measured(2096.0_c_double, 2.096_c_double), &
    rm_measured(1024.0_c_double, 1.024_c_double), &
    rm_measured(0.0009765625_c_double, 9.765625e-07_c_double), correlation=eye(5))
  call expect(r, p, "ergun_superficial_velocity", 0.015625_c_double, [ &
    8.81283422459893_c_double, 0.10010026737967914_c_double, 5.22225935828877e-06_c_double, &
    -4.5694769385026734e-06_c_double, -6.4171122994652405_c_double], 5.4610128700827584e-05_c_double)
  r = ergun_superficial_velocity(rm_measured(0.001953125_c_double, 0.0_c_double), &
    rm_measured(0.5_c_double, 0.0_c_double), rm_measured(2096.0_c_double, 0.0_c_double), &
    rm_measured(1024.0_c_double, 0.0_c_double), rm_measured(0.0009765625_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("ergun_superficial_velocity exact")
  p = stokes_relaxation_time(0.0001_c_double, 2650.0_c_double, 0.001_c_double)
  r = stokes_relaxation_time(rm_measured(0.0001_c_double, 1e-07_c_double), &
    rm_measured(2650.0_c_double, 2.65_c_double), rm_measured(0.001_c_double, 1e-06_c_double))
  call expect(r, p, "stokes_relaxation_time", 0.0014722222222222222_c_double, [ &
    29.444444444444443_c_double, 5.555555555555555e-07_c_double, -1.4722222222222223_c_double], 3.60619323243079e-06_c_double)
  r = stokes_relaxation_time(rm_measured(0.0001_c_double, 1e-07_c_double), &
    rm_measured(2650.0_c_double, 2.65_c_double), rm_measured(0.001_c_double, 1e-06_c_double), &
    correlation=eye(3))
  call expect(r, p, "stokes_relaxation_time", 0.0014722222222222222_c_double, [ &
    29.444444444444443_c_double, 5.555555555555555e-07_c_double, -1.4722222222222223_c_double], 3.60619323243079e-06_c_double)
  r = stokes_relaxation_time(rm_measured(0.0001_c_double, 0.0_c_double), &
    rm_measured(2650.0_c_double, 0.0_c_double), rm_measured(0.001_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("stokes_relaxation_time exact")
  p = stokes_transient_velocity(0.05_c_double, 0.01_c_double, -0.5_c_double, 0.02_c_double)
  r = stokes_transient_velocity(rm_measured(0.05_c_double, 5e-05_c_double), &
    rm_measured(0.01_c_double, 1e-05_c_double), rm_measured(-0.5_c_double, 0.0005_c_double), &
    rm_measured(0.02_c_double, 2e-05_c_double))
  call expect(r, p, "stokes_transient_velocity", 0.016496267560475557_c_double, [ &
    0.3503732439524443_c_double, -1.7518662197622215_c_double, 0.006737946999085467_c_double, &
    0.9932620530009145_c_double], 3.193407013210269e-05_c_double)
  r = stokes_transient_velocity(rm_measured(0.05_c_double, 5e-05_c_double), &
    rm_measured(0.01_c_double, 1e-05_c_double), rm_measured(-0.5_c_double, 0.0005_c_double), &
    rm_measured(0.02_c_double, 2e-05_c_double), correlation=eye(4))
  call expect(r, p, "stokes_transient_velocity", 0.016496267560475557_c_double, [ &
    0.3503732439524443_c_double, -1.7518662197622215_c_double, 0.006737946999085467_c_double, &
    0.9932620530009145_c_double], 3.193407013210269e-05_c_double)
  r = stokes_transient_velocity(rm_measured(0.05_c_double, 0.0_c_double), &
    rm_measured(0.01_c_double, 0.0_c_double), rm_measured(-0.5_c_double, 0.0_c_double), &
    rm_measured(0.02_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("stokes_transient_velocity exact")
  p = stokes_transient_distance(0.05_c_double, 0.01_c_double, -0.5_c_double, 0.02_c_double)
  r = stokes_transient_distance(rm_measured(0.05_c_double, 5e-05_c_double), &
    rm_measured(0.01_c_double, 1e-05_c_double), rm_measured(-0.5_c_double, 0.0005_c_double), &
    rm_measured(0.02_c_double, 2e-05_c_double))
  call expect(r, p, "stokes_transient_distance", -0.004164962675604756_c_double, [ &
    0.016496267560475557_c_double, -0.49897760536285335_c_double, &
    0.009932620530009146_c_double, 0.04006737946999085_c_double], 7.133342679365574e-06_c_double)
  r = stokes_transient_distance(rm_measured(0.05_c_double, 5e-05_c_double), &
    rm_measured(0.01_c_double, 1e-05_c_double), rm_measured(-0.5_c_double, 0.0005_c_double), &
    rm_measured(0.02_c_double, 2e-05_c_double), correlation=eye(4))
  call expect(r, p, "stokes_transient_distance", -0.004164962675604756_c_double, [ &
    0.016496267560475557_c_double, -0.49897760536285335_c_double, &
    0.009932620530009146_c_double, 0.04006737946999085_c_double], 7.133342679365574e-06_c_double)
  r = stokes_transient_distance(rm_measured(0.05_c_double, 0.0_c_double), &
    rm_measured(0.01_c_double, 0.0_c_double), rm_measured(-0.5_c_double, 0.0_c_double), &
    rm_measured(0.02_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("stokes_transient_distance exact")
  p = stokes_terminal_velocity(0.0001_c_double, 2650.0_c_double, 1000.0_c_double, &
    0.001_c_double, 9.80665_c_double)
  r = stokes_terminal_velocity(rm_measured(0.0001_c_double, 1e-07_c_double), &
    rm_measured(2650.0_c_double, 2.65_c_double), rm_measured(1000.0_c_double, 1.0_c_double), &
    rm_measured(0.001_c_double, 1e-06_c_double), &
    rm_measured(9.80665_c_double, 0.00980665_c_double))
  call expect(r, p, "stokes_terminal_velocity", 0.008989429166666667_c_double, [ &
    179.78858333333332_c_double, 5.448138888888889e-06_c_double, &
    -5.448138888888889e-06_c_double, -8.989429166666667_c_double, 0.0009166666666666666_c_double], 2.6888373122346504e-05_c_double)
  r = stokes_terminal_velocity(rm_measured(0.0001_c_double, 1e-07_c_double), &
    rm_measured(2650.0_c_double, 2.65_c_double), rm_measured(1000.0_c_double, 1.0_c_double), &
    rm_measured(0.001_c_double, 1e-06_c_double), &
    rm_measured(9.80665_c_double, 0.00980665_c_double), correlation=eye(5))
  call expect(r, p, "stokes_terminal_velocity", 0.008989429166666667_c_double, [ &
    179.78858333333332_c_double, 5.448138888888889e-06_c_double, &
    -5.448138888888889e-06_c_double, -8.989429166666667_c_double, 0.0009166666666666666_c_double], 2.6888373122346504e-05_c_double)
  r = stokes_terminal_velocity(rm_measured(0.0001_c_double, 0.0_c_double), &
    rm_measured(2650.0_c_double, 0.0_c_double), rm_measured(1000.0_c_double, 0.0_c_double), &
    rm_measured(0.001_c_double, 0.0_c_double), rm_measured(9.80665_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("stokes_terminal_velocity exact")
  p = fluidized_bed_pressure_drop(1.0_c_double, 0.5_c_double, 2000.0_c_double, 1000.0_c_double, &
    9.81_c_double)
  r = fluidized_bed_pressure_drop(rm_measured(1.0_c_double, 0.001_c_double), &
    rm_measured(0.5_c_double, 0.0005_c_double), rm_measured(2000.0_c_double, 2.0_c_double), &
    rm_measured(1000.0_c_double, 1.0_c_double), rm_measured(9.81_c_double, 0.00981_c_double))
  call expect(r, p, "fluidized_bed_pressure_drop", 4905.0_c_double, [4905.0_c_double, &
    -9810.0_c_double, 4.905_c_double, -4.905_c_double, 500.0_c_double], 13.873435046880063_c_double)
  r = fluidized_bed_pressure_drop(rm_measured(1.0_c_double, 0.001_c_double), &
    rm_measured(0.5_c_double, 0.0005_c_double), rm_measured(2000.0_c_double, 2.0_c_double), &
    rm_measured(1000.0_c_double, 1.0_c_double), rm_measured(9.81_c_double, 0.00981_c_double), &
    correlation=eye(5))
  call expect(r, p, "fluidized_bed_pressure_drop", 4905.0_c_double, [4905.0_c_double, &
    -9810.0_c_double, 4.905_c_double, -4.905_c_double, 500.0_c_double], 13.873435046880063_c_double)
  r = fluidized_bed_pressure_drop(rm_measured(1.0_c_double, 0.0_c_double), &
    rm_measured(0.5_c_double, 0.0_c_double), rm_measured(2000.0_c_double, 0.0_c_double), &
    rm_measured(1000.0_c_double, 0.0_c_double), rm_measured(9.81_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("fluidized_bed_pressure_drop exact")
  p = bed_height_at_voidage(1.0_c_double, 0.4_c_double, 0.5_c_double)
  r = bed_height_at_voidage(rm_measured(1.0_c_double, 0.001_c_double), &
    rm_measured(0.4_c_double, 0.0004_c_double), rm_measured(0.5_c_double, 0.0005_c_double))
  call expect(r, p, "bed_height_at_voidage", 1.2_c_double, [1.2_c_double, -2.0_c_double, &
    2.4_c_double], 0.0018761663039293718_c_double)
  r = bed_height_at_voidage(rm_measured(1.0_c_double, 0.001_c_double), &
    rm_measured(0.4_c_double, 0.0004_c_double), rm_measured(0.5_c_double, 0.0005_c_double), &
    correlation=eye(3))
  call expect(r, p, "bed_height_at_voidage", 1.2_c_double, [1.2_c_double, -2.0_c_double, &
    2.4_c_double], 0.0018761663039293718_c_double)
  r = bed_height_at_voidage(rm_measured(1.0_c_double, 0.0_c_double), &
    rm_measured(0.4_c_double, 0.0_c_double), rm_measured(0.5_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("bed_height_at_voidage exact")
  p = richardson_minimum_fluidization_reynolds(1000.0_c_double)
  r = richardson_minimum_fluidization_reynolds(rm_measured(1000.0_c_double, 1.0_c_double))
  call expect(r, p, "richardson_minimum_fluidization_reynolds", 0.7005681757040979_c_double, [ &
    0.0006912730013437779_c_double], 0.0006912730013437779_c_double)
  r = richardson_minimum_fluidization_reynolds(rm_measured(1000.0_c_double, 1.0_c_double), &
    correlation=eye(1))
  call expect(r, p, "richardson_minimum_fluidization_reynolds", 0.7005681757040979_c_double, [ &
    0.0006912730013437779_c_double], 0.0006912730013437779_c_double)
  r = richardson_minimum_fluidization_reynolds(rm_measured(1000.0_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("richardson_minimum_fluidization_reynolds exact")
  p = saxena_vogel_minimum_fluidization_reynolds(1000.0_c_double)
  r = saxena_vogel_minimum_fluidization_reynolds(rm_measured(1000.0_c_double, 1.0_c_double))
  call expect(r, p, "saxena_vogel_minimum_fluidization_reynolds", 1.105192817184414_c_double, [ &
    0.0010820462900466533_c_double], 0.0010820462900466533_c_double)
  r = saxena_vogel_minimum_fluidization_reynolds(rm_measured(1000.0_c_double, 1.0_c_double), &
    correlation=eye(1))
  call expect(r, p, "saxena_vogel_minimum_fluidization_reynolds", 1.105192817184414_c_double, [ &
    0.0010820462900466533_c_double], 0.0010820462900466533_c_double)
  r = saxena_vogel_minimum_fluidization_reynolds(rm_measured(1000.0_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("saxena_vogel_minimum_fluidization_reynolds exact")
  p = babu_minimum_fluidization_reynolds(1000.0_c_double)
  r = babu_minimum_fluidization_reynolds(rm_measured(1000.0_c_double, 1.0_c_double))
  call expect(r, p, "babu_minimum_fluidization_reynolds", 1.25778187627173_c_double, [ &
    0.0012279412948216887_c_double], 0.0012279412948216887_c_double)
  r = babu_minimum_fluidization_reynolds(rm_measured(1000.0_c_double, 1.0_c_double), &
    correlation=eye(1))
  call expect(r, p, "babu_minimum_fluidization_reynolds", 1.25778187627173_c_double, [ &
    0.0012279412948216887_c_double], 0.0012279412948216887_c_double)
  r = babu_minimum_fluidization_reynolds(rm_measured(1000.0_c_double, 0.0_c_double))
  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) call die("babu_minimum_fluidization_reynolds exact")
  r = stokes_drag_coefficient(rm_measured(0.5_c_double, -1.0_c_double))
  if (r%status == 0_c_int32_t .or. trim(r%field) /= "std_dev") call die("negative std_dev")
  r = stokes_drag_coefficient(rm_measured(0.5_c_double, ieee_value(1.0_c_double, ieee_positive_inf)))
  if (r%status == 0_c_int32_t .or. trim(r%field) /= "std_dev") call die("infinite std_dev")
  r = stokes_drag_coefficient(rm_measured(0.5_c_double, ieee_value(1.0_c_double, ieee_quiet_nan)))
  if (r%status == 0_c_int32_t .or. trim(r%field) /= "std_dev") call die("nan std_dev")
  r = stokes_drag_coefficient(rm_measured(10.0_c_double, 0.0_c_double))
  if (r%status == 0_c_int32_t .or. r%kind /= RM_FLUIDPARTICLES_OUT_OF_RANGE) call die("nominal error")
  r = stokes_drag_coefficient(rm_measured(0.99_c_double, 0.01_c_double))
  if (r%status /= 0_c_int32_t .or. r%note_kind /= RM_FLUIDPARTICLES_NOTE_NEAR_LIMIT) call die("near_limit")
  if (index(note_text(r%note), "near_limit") == 0 .or. trim(r%note_input) /= "re") call die("note text")
  write(*, "(a)") "uncertain ok"
contains
  function eye(n) result(m)
    integer, intent(in) :: n
    real(c_double) :: m(n, n)
    integer :: i
    m = 0.0_c_double
    do i = 1, n
      m(i, i) = 1.0_c_double
    end do
  end function eye

  subroutine expect(r, p, label, value, gradient, sd)
    type(rm_measured_result), intent(in) :: r
    type(rm_result), intent(in) :: p
    character(len=*), intent(in) :: label
    real(c_double), intent(in) :: value, gradient(:), sd
    integer :: i
    if (r%status /= 0_c_int32_t) call die(label // " status")
    if (transfer(r%value, 0_c_int64_t) /= transfer(p%value, 0_c_int64_t)) call die(label // " nominal bits")
    if (.not. close(r%value, value)) call die(label // " value")
    if (.not. close(r%std_dev, sd)) call die(label // " std_dev")
    if (size(r%gradient) /= size(gradient)) call die(label // " gradient size")
    if (any(.not. [(close(r%gradient(i), gradient(i)), i = 1, size(gradient))])) call die(label // " gradient")
  end subroutine expect

  logical function close(a, b)
    real(c_double), intent(in) :: a, b
    close = abs(a - b) <= 1.0e-9_c_double * max(abs(b), 1.0e-300_c_double) + 1.0e-300_c_double
  end function close

  subroutine die(msg)
    character(len=*), intent(in) :: msg
    write(error_unit, "(a)") msg
    error stop 1
  end subroutine die
end program uncertain
