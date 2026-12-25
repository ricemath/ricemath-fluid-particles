with Uncertain;
with Ricemath_Fluid_Particles;

--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  Floating point arithmetic uses IEEE semantics outside SPARK.

generic
   type Real is digits <>;
   with package N is new Ricemath_Fluid_Particles.Numerics (Real);
package Transient with SPARK_Mode => Off is
   use N;
   package U is new Uncertain (Real, N);
   --  Model dv/dt = (v_terminal - v)/tau, v(0) = v0. No added mass and
   --  no history force. Velocities and distances are signed.
   --  tau = rho_particle d**2 / (18 mu), in s. Inputs: m, kg/m3, Pa s.
   --  Errors: Invalid_Input(diameter, rho_particle, mu), No_Value.
   function Stokes_Relaxation_Time
     (Diameter, Rho_Particle, Mu : Real) return Result;
   --  v(t) = v0 exp(-t/tau) + v_terminal (1 - exp(-t/tau)), in m/s.
   --  Inputs: s, s, m/s, m/s. Time >= 0; tau > 0; v0, v_terminal finite.
   --  Errors: Invalid_Input(time, tau, v0, v_terminal), No_Value.
   function Stokes_Transient_Velocity
     (Time, Tau, V0, V_Terminal : Real) return Result;
   --  x(t) = tau v0 (1 - exp(-t/tau))
   --         + v_terminal (t - tau (1 - exp(-t/tau))), in m.
   --  A series replaces the difference for t/tau < 1/2.
   --  Inputs and errors as for Stokes_Transient_Velocity.
   function Stokes_Transient_Distance
     (Time, Tau, V0, V_Terminal : Real) return Result;
   --  Measured overloads: each input carries a standard deviation. The
   --  gradient is numeric. The plain functions do not change.
   function Stokes_Relaxation_Time
     (Diameter, Rho_Particle, Mu : U.Measured) return U.Measured_Result;
   function Stokes_Transient_Velocity
     (Time, Tau, V0, V_Terminal : U.Measured) return U.Measured_Result;
   function Stokes_Transient_Distance
     (Time, Tau, V0, V_Terminal : U.Measured) return U.Measured_Result;
end Transient;
