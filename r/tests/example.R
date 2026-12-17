library(ricemathfluidparticles)

# diameter (m), particle and water density (kg/m^3), viscosity (Pa s), gravity (m/s^2)
speed <- settling_velocity("schiller_naumann", 1, 0.0001, 2650, 1000, 0.001, 9.80665)
cat(sprintf("settling speed: %.6f m/s\n", speed))
cat(sprintf("Reynolds number: %.4f\n", particle_reynolds_number(speed, 0.0001, 1000, 0.001)))
