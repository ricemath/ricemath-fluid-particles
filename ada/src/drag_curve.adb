package body Drag_Curve is
   --  Ada raises on power overflow; Rust keeps IEEE infinity in the formula.
   --  All bases here are nonnegative and all exponents are finite.
   function Pow (X, Exponent : Real) return Real;
   function Pow (X, Exponent : Real) return Real is
   begin
      return Powf (X, Exponent);
   exception
      when Constraint_Error =>
         return Infinity;
   end Pow;
   function Clift_Gauvin_Drag_Coefficient (Re : Real) return Result
   is (declare
         Check : constant Result := Check_Reynolds (Re, Clift_Gauvin_Re_Max);
       begin
         (if Check.Success
          then
            Value
              ((F64 (24.0) / Re)
               * (One + F64 (0.152) * Pow (Re, F64 (0.677)))
               + F64 (0.417) / (One + F64 (5070.0) * Pow (Re, F64 (-0.94))))
          else Check));
   function Haider_Levenspiel_Drag_Coefficient (Re : Real) return Result
   is (declare
         Check : constant Result :=
           Check_Reynolds (Re, Haider_Levenspiel_Re_Max);
       begin
         (if Check.Success
          then
            Value
              ((F64 (24.0) / Re)
               * (One + F64 (0.1806) * Pow (Re, F64 (0.6459)))
               + F64 (0.4251) * Re / (Re + F64 (6880.95)))
          else Check));
   function Morrison_Drag_Coefficient (Re : Real) return Result is
      Check                          : constant Result :=
        Check_Reynolds (Re, Morrison_Re_Max);
      S, A, X, Second, Third, Fourth : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      S := F64 (24.0) / Re;
      A := Re / F64 (5.0);
      X := Re / F64 (263_000.0);
      Second := F64 (2.6) * A / (One + Pow (A, F64 (1.52)));
      Third := F64 (0.411) * Pow (X, F64 (0.06)) / (One + Pow (X, F64 (8.0)));
      Fourth := Pow (Re, F64 (0.8)) / F64 (461_000.0);
      return Value (((S + Second) + Third) + Fourth);
   end Morrison_Drag_Coefficient;
   function Almedeij_Drag_Coefficient (Re : Real) return Result is
      Check                                         : constant Result :=
        Check_Reynolds (Re, Almedeij_Re_Max);
      A, B, C, D, M, P1, Scale, P2, S1, S3, P4, Sum : Real;
      Ten                                           : constant Real :=
        F64 (10.0);
   begin
      if not Check.Success then
         return Check;
      end if;
      A := F64 (24.0) / Re;
      B := F64 (21.0) * Pow (Re, F64 (-0.67));
      C := F64 (4.0) * Pow (Re, F64 (-0.33));
      D := F64 (0.4);
      M := Maximum (Maximum (Maximum (A, B), C), D);
      P1 :=
        Pow (A / M, Ten)
        + Pow (B / M, Ten)
        + Pow (C / M, Ten)
        + Pow (D / M, Ten);
      Scale := Pow (M, Ten);
      P2 :=
        One
        / (Pow (F64 (0.148) * Pow (Re, F64 (0.11)), -Ten)
           + Pow (F64 (0.5), -Ten));
      S1 := P1 + P2 / Scale;
      S3 := Pow (F64 (1.57e8) * Pow (Re, F64 (-1.625)) / M, Ten);
      P4 :=
        One
        / (Pow (F64 (6.0e-17) * Pow (Re, F64 (2.63)), -Ten)
           + Pow (F64 (0.2), -Ten));
      Sum := One / (One / S1 + One / S3) + P4 / Scale;
      return Value (M * Pow (Sum, F64 (0.1)));
   end Almedeij_Drag_Coefficient;
   function Ceylan_Drag_Coefficient (Re : Real) return Result is
      Check                               : constant Result :=
        Check_Reynolds (Re, Ceylan_Re_Max);
      First, Second, Third, Fourth, Fifth : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      if Re < Ceylan_Re_Min then
         return
           Failure
             (Ricemath_Fluid_Particles.Out_Of_Range,
              "re",
              "below the lower end of the stated range of the correlation");
      end if;
      First := One - F64 (0.5) * Exp (F64 (0.182));
      Second :=
        F64 (10.11)
        * Pow (Re, F64 (-2.0 / 3.0))
        * Exp (F64 (0.952) * Pow (Re, F64 (-0.25)));
      Third :=
        F64 (0.03859)
        * Pow (Re, F64 (-4.0 / 3.0))
        * Exp (F64 (1.30) * Pow (Re, F64 (-0.5)));
      Fourth := F64 (0.037e-4) * Re * Exp (F64 (-0.125e-4) * Re);
      Fifth := F64 (0.116e-10) * Re * Re * Exp (F64 (-0.444e-5) * Re);
      return Value ((((First + Second) - Third) + Fourth) - Fifth);
   end Ceylan_Drag_Coefficient;

   --  A positive term as its logarithm and d ln(term) / d ln(Re).
   type Log_Pair is record
      L : Real;
      D : Real;
   end record;

   function Stokes_Slope (R : Real) return Real;
   function Clift_Gauvin_Slope (R : Real) return Real;
   function Haider_Levenspiel_Slope (R : Real) return Real;
   function Morrison_Slope (R : Real) return Real;
   function Ceylan_Slope (R : Real) return Real;
   function Log_Add (A, B : Log_Pair) return Log_Pair;
   function Log_Harmonic (A, B : Log_Pair) return Log_Pair;
   function Almedeij_Slope (R : Real) return Real;
   function Single
     (Plain : Result;
      Re    : U.Measured;
      Slope : Real;
      Lower : Real;
      Upper : Real) return U.Measured_Result;

   --  Exact derivatives of the formulas, d Cd / d Re, in the type Real.
   function Stokes_Slope (R : Real) return Real
   is (-F64 (24.0) / (R * R));

   function Clift_Gauvin_Slope (R : Real) return Real is
      Q : constant Real := F64 (5070.0) * Pow (R, F64 (-0.94));
   begin
      return
        Stokes_Slope (R)
        + F64 (24.0) * F64 (0.152) * F64 (-0.323) * Pow (R, F64 (-1.323))
        + F64 (0.417) * F64 (0.94) / R * (Q / (One + Q)) / (One + Q);
   end Clift_Gauvin_Slope;

   function Haider_Levenspiel_Slope (R : Real) return Real
   is (Stokes_Slope (R)
       + F64 (24.0) * F64 (0.1806) * F64 (-0.3541) * Pow (R, F64 (-1.3541))
       + F64 (0.4251)
         * F64 (6880.95)
         / (R + F64 (6880.95))
         / (R + F64 (6880.95)));

   function Morrison_Slope (R : Real) return Real is
      P : constant Real := Pow (R / F64 (5.0), F64 (1.52));
      X : constant Real := R / F64 (263_000.0);
      Q : constant Real := Pow (X, F64 (8.0));
   begin
      return
        Stokes_Slope (R)
        + F64 (2.6)
          / F64 (5.0)
          / (One + P)
          * (One - F64 (1.52) * P / (One + P))
        + F64 (0.411)
          * Pow (X, F64 (0.06))
          / (One + Q)
          / R
          * (F64 (0.06) - F64 (8.0) * Q / (One + Q))
        + F64 (0.8) * Pow (R, F64 (-0.2)) / F64 (461_000.0);
   end Morrison_Slope;

   function Ceylan_Slope (R : Real) return Real is
      A : constant Real := F64 (0.952) * Pow (R, F64 (-0.25));
      B : constant Real := F64 (1.30) * Pow (R, F64 (-0.5));
   begin
      return
        F64 (10.11)
        * Pow (R, F64 (-2.0 / 3.0))
        * Exp (A)
        / R
        * (F64 (-2.0 / 3.0) - F64 (0.25) * A)
        - F64 (0.03859)
          * Pow (R, F64 (-4.0 / 3.0))
          * Exp (B)
          / R
          * (F64 (-4.0 / 3.0) - F64 (0.5) * B)
        + F64 (0.037e-4)
          * Exp (F64 (-0.125e-4) * R)
          * (One - F64 (0.125e-4) * R)
        - F64 (0.116e-10)
          * R
          * Exp (F64 (-0.444e-5) * R)
          * (F64 (2.0) - F64 (0.444e-5) * R);
   end Ceylan_Slope;

   function Log_Add (A, B : Log_Pair) return Log_Pair is
      M : constant Real := Maximum (A.L, B.L);
      X : constant Real := Exp (A.L - M);
      Y : constant Real := Exp (B.L - M);
   begin
      return (M + Ln (X + Y), (X * A.D + Y * B.D) / (X + Y));
   end Log_Add;

   function Log_Harmonic (A, B : Log_Pair) return Log_Pair is
      Inv : constant Log_Pair := Log_Add ((-A.L, -A.D), (-B.L, -B.D));
   begin
      return (-Inv.L, -Inv.D);
   end Log_Harmonic;

   function Almedeij_Slope (R : Real) return Real is
      Lr    : constant Real := Ln (R);
      Ten   : constant Real := F64 (10.0);
      A     : constant Log_Pair := (Ten * (Ln (F64 (24.0)) - Lr), -Ten);
      B     : constant Log_Pair :=
        (Ten * (Ln (F64 (21.0)) - F64 (0.67) * Lr), F64 (-6.7));
      C     : constant Log_Pair :=
        (Ten * (Ln (F64 (4.0)) - F64 (0.33) * Lr), F64 (-3.3));
      D     : constant Log_Pair := (Ten * Ln (F64 (0.4)), 0.0);
      P1    : constant Log_Pair := Log_Add (Log_Add (A, B), Log_Add (C, D));
      P2    : constant Log_Pair :=
        Log_Harmonic
          ((Ten * (Ln (F64 (0.148)) + F64 (0.11) * Lr), F64 (1.1)),
           (Ten * Ln (F64 (0.5)), 0.0));
      P3    : constant Log_Pair :=
        (Ten * (Ln (F64 (1.57e8)) - F64 (1.625) * Lr), F64 (-16.25));
      P4    : constant Log_Pair :=
        Log_Harmonic
          ((Ten * (Ln (F64 (6.0e-17)) + F64 (2.63) * Lr), F64 (26.3)),
           (Ten * Ln (F64 (0.2)), 0.0));
      Total : constant Log_Pair :=
        Log_Add (Log_Harmonic (Log_Add (P1, P2), P3), P4);
   begin
      return Exp (Total.L / Ten) / R * (Total.D / Ten);
   end Almedeij_Slope;

   function Single
     (Plain : Result;
      Re    : U.Measured;
      Slope : Real;
      Lower : Real;
      Upper : Real) return U.Measured_Result
   is (U.Propagate
         (Plain,
          [Re.Value],
          [Re.Std_Dev],
          [Slope],
          [(Low => Lower, High => Upper)],
          "re"));

   function Clift_Gauvin_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result
   is (Single
         (Clift_Gauvin_Drag_Coefficient (Re.Value),
          Re,
          (if Re.Value > 0.0 then Clift_Gauvin_Slope (Re.Value) else 0.0),
          0.0,
          Clift_Gauvin_Re_Max));

   function Haider_Levenspiel_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result
   is (Single
         (Haider_Levenspiel_Drag_Coefficient (Re.Value),
          Re,
          (if Re.Value > 0.0 then Haider_Levenspiel_Slope (Re.Value) else 0.0),
          0.0,
          Haider_Levenspiel_Re_Max));

   function Morrison_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result
   is (Single
         (Morrison_Drag_Coefficient (Re.Value),
          Re,
          (if Re.Value > 0.0 then Morrison_Slope (Re.Value) else 0.0),
          0.0,
          Morrison_Re_Max));

   function Almedeij_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result
   is (Single
         (Almedeij_Drag_Coefficient (Re.Value),
          Re,
          (if Re.Value > 0.0 then Almedeij_Slope (Re.Value) else 0.0),
          0.0,
          Almedeij_Re_Max));

   function Ceylan_Drag_Coefficient (Re : U.Measured) return U.Measured_Result
   is (Single
         (Ceylan_Drag_Coefficient (Re.Value),
          Re,
          (if Re.Value > 0.0 then Ceylan_Slope (Re.Value) else 0.0),
          Ceylan_Re_Min,
          Ceylan_Re_Max));
end Drag_Curve;
