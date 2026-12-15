package body Drag_Curve is
   --  Ada raises on power overflow; Rust keeps IEEE infinity in the formula.
   --  All bases here are nonnegative and all exponents are finite.
   function Power (X, Exponent : Real) return Real;
   function Power (X, Exponent : Real) return Real is
   begin
      return Powf (X, Exponent);
   exception
      when Constraint_Error =>
         return Infinity;
   end Power;
   function Clift_Gauvin_Drag_Coefficient (Re : Real) return Result is
      Check            : constant Result :=
        Check_Reynolds (Re, Clift_Gauvin_Re_Max);
      S, Viscous, Wake : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      S := F64 (24.0) / Re;
      Viscous := One + F64 (0.152) * Power (Re, F64 (0.677));
      Wake := F64 (0.417) / (One + F64 (5070.0) * Power (Re, F64 (-0.94)));
      return Checked_Value (S * Viscous + Wake);
   end Clift_Gauvin_Drag_Coefficient;
   function Haider_Levenspiel_Drag_Coefficient (Re : Real) return Result is
      Check            : constant Result :=
        Check_Reynolds (Re, Haider_Levenspiel_Re_Max);
      S, Viscous, Wake : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      S := F64 (24.0) / Re;
      Viscous := One + F64 (0.1806) * Power (Re, F64 (0.6459));
      Wake := F64 (0.4251) * Re / (Re + F64 (6880.95));
      return Checked_Value (S * Viscous + Wake);
   end Haider_Levenspiel_Drag_Coefficient;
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
      Second := F64 (2.6) * A / (One + Power (A, F64 (1.52)));
      Third :=
        F64 (0.411) * Power (X, F64 (0.06)) / (One + Power (X, F64 (8.0)));
      Fourth := Power (Re, F64 (0.8)) / F64 (461_000.0);
      return Checked_Value (((S + Second) + Third) + Fourth);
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
      B := F64 (21.0) * Power (Re, F64 (-0.67));
      C := F64 (4.0) * Power (Re, F64 (-0.33));
      D := F64 (0.4);
      M := Maximum (Maximum (Maximum (A, B), C), D);
      P1 :=
        Power (A / M, Ten)
        + Power (B / M, Ten)
        + Power (C / M, Ten)
        + Power (D / M, Ten);
      Scale := Power (M, Ten);
      P2 :=
        One
        / (Power (F64 (0.148) * Power (Re, F64 (0.11)), -Ten)
           + Power (F64 (0.5), -Ten));
      S1 := P1 + P2 / Scale;
      S3 := Power (F64 (1.57e8) * Power (Re, F64 (-1.625)) / M, Ten);
      P4 :=
        One
        / (Power (F64 (6.0e-17) * Power (Re, F64 (2.63)), -Ten)
           + Power (F64 (0.2), -Ten));
      Sum := One / (One / S1 + One / S3) + P4 / Scale;
      return Checked_Value (M * Power (Sum, F64 (0.1)));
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
        * Power (Re, F64 (-2.0 / 3.0))
        * Exp (F64 (0.952) * Power (Re, F64 (-0.25)));
      Third :=
        F64 (0.03859)
        * Power (Re, F64 (-4.0 / 3.0))
        * Exp (F64 (1.30) * Power (Re, F64 (-0.5)));
      Fourth := F64 (0.037e-4) * Re * Exp (F64 (-0.125e-4) * Re);
      Fifth := F64 (0.116e-10) * Re * Re * Exp (F64 (-0.444e-5) * Re);
      return Checked_Value ((((First + Second) - Third) + Fourth) - Fifth);
   end Ceylan_Drag_Coefficient;
end Drag_Curve;
