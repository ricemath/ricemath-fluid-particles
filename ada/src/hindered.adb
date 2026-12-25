with Ricemath_Fluid_Particles; use Ricemath_Fluid_Particles;

package body Hindered is
   function Check_Finite (Name : String; V : Real) return Result
   is (if Is_Finite (V)
       then (True, 0, 0, Invalid_Input, Zero)
       else Failure (Invalid_Input, Name, "must be finite"));
   function Check_Non_Negative (Name : String; V : Real) return Result
   is (if Is_Finite (V) and then V < Zero
       then Failure (Invalid_Input, Name, "must be at least 0")
       else Check_Finite (Name, V));
   function Check_Positive (Name : String; V : Real) return Result
   is (if V = Zero
       then Failure (Invalid_Input, Name, "must be greater than 0")
       else Check_Non_Negative (Name, V));
   function Both (A, B : Result) return Result
   is (if A.Success then B else A);
   function Check_Wall_Ratio (L : Real) return Result
   is (if Is_Finite (L) and then L >= One
       then Failure (Invalid_Input, "wall_ratio", "must be less than 1")
       else Check_Non_Negative ("wall_ratio", L));
   function Richardson_Zaki_Exponent (Re, Wall_Ratio : Real) return Result is
      Done : constant Result :=
        Both (Check_Non_Negative ("re", Re), Check_Wall_Ratio (Wall_Ratio));
   begin
      if not Done.Success then
         return Done;
      end if;
      if Re < F64 (0.2) then
         return Value (F64 (4.65) + F64 (19.5) * Wall_Ratio);
      elsif Re < F64 (1.0) then
         return
           Value
             ((F64 (4.35) + F64 (17.5) * Wall_Ratio) * Powf (Re, F64 (-0.03)));
      elsif Re < F64 (200.0) then
         return
           Value
             ((F64 (4.45) + F64 (18.0) * Wall_Ratio) * Powf (Re, F64 (-0.1)));
      elsif Re < F64 (500.0) then
         return Value (F64 (4.45) * Powf (Re, F64 (-0.1)));
      end if;
      return Value (F64 (2.39));
   end Richardson_Zaki_Exponent;
   function Garside_Al_Dibouni_Exponent (Re : Real) return Result is
      Done : constant Result := Check_Non_Negative ("re", Re);
   begin
      if not Done.Success then
         return Done;
      end if;
      declare
         A : constant Real := F64 (0.1) * Powf (Re, F64 (0.9));
      begin
         return Value ((F64 (5.1) + F64 (2.7) * A) / (One + A));
      end;
   end Garside_Al_Dibouni_Exponent;
   function Rowe_Exponent (Re : Real) return Result is
      Done : constant Result := Check_Non_Negative ("re", Re);
   begin
      if not Done.Success then
         return Done;
      end if;
      declare
         B : constant Real := Powf (Re, F64 (0.75));
      begin
         return Value ((F64 (4.7) + F64 (0.41) * B) / (One + F64 (0.175) * B));
      end;
   end Rowe_Exponent;
   function Hindered_Settling_Velocity
     (V_Terminal, Voidage, Exponent : Real) return Result
   is
      Done : constant Result :=
        Both
          (Check_Finite ("v_terminal", V_Terminal),
           Both
             (Both
                (Check_Positive ("voidage", Voidage),
                 (if Voidage > One
                  then Failure (Invalid_Input, "voidage", "must be at most 1")
                  else (True, 0, 0, Invalid_Input, Zero))),
              Check_Non_Negative ("n", Exponent)));
   begin
      if not Done.Success then
         return Done;
      end if;
      return Value (V_Terminal * Powf (Voidage, Exponent));
   end Hindered_Settling_Velocity;
   function Expanded_Bed_Voidage
     (Velocity, V_Terminal, Exponent : Real) return Result
   is
      Done : constant Result :=
        Both
          (Check_Non_Negative ("velocity", Velocity),
           Both
             (Check_Positive ("v_terminal", V_Terminal),
              Check_Positive ("n", Exponent)));
   begin
      if not Done.Success then
         return Done;
      elsif Velocity > V_Terminal then
         return
           Failure
             (No_Value,
              "",
              "the velocity exceeds the terminal velocity; "
              & "particles are carried out");
      end if;
      return Value (Powf (Velocity / V_Terminal, One / Exponent));
   end Expanded_Bed_Voidage;
   function Francis_Wall_Factor (Wall_Ratio : Real) return Result is
      Done : constant Result := Check_Wall_Ratio (Wall_Ratio);
   begin
      if not Done.Success then
         return Done;
      end if;
      declare
         Base   : constant Real :=
           (One - Wall_Ratio) / (One - F64 (0.475) * Wall_Ratio);
         Square : constant Real := Base * Base;
      begin
         return Value (Square * Square);
      end;
   end Francis_Wall_Factor;
   function Haberman_Sayre_Wall_Factor (Wall_Ratio : Real) return Result is
      Done : constant Result := Check_Wall_Ratio (Wall_Ratio);
      W    : constant Real := Wall_Ratio;
   begin
      if not Done.Success then
         return Done;
      end if;
      declare
         High      : constant Real :=
           (F64 (0.72603) * W - F64 (1.7068)) * W * W;
         Middle    : constant Real := (High + F64 (2.0865)) * W * W;
         Numerator : constant Real := (Middle - F64 (2.105)) * W + One;
      begin
         return Value (Numerator / (One - F64 (0.75857) * W * W * W * W * W));
      end;
   end Haberman_Sayre_Wall_Factor;
   function Munroe_Wall_Factor (Wall_Ratio : Real) return Result is
      Done : constant Result := Check_Wall_Ratio (Wall_Ratio);
   begin
      if not Done.Success then
         return Done;
      end if;
      return Value (One - Powf (Wall_Ratio, F64 (1.5)));
   end Munroe_Wall_Factor;
   function Di_Felice_Wall_Factor (Re, Wall_Ratio : Real) return Result is
      Done : constant Result :=
        Both (Check_Non_Negative ("re", Re), Check_Wall_Ratio (Wall_Ratio));
   begin
      if not Done.Success then
         return Done;
      end if;
      declare
         Exponent : constant Real :=
           (F64 (3.3) + F64 (0.085) * Re) / (One + F64 (0.1) * Re);
         Base     : constant Real :=
           (One - Wall_Ratio) / (One - F64 (0.33) * Wall_Ratio);
      begin
         return Value (Powf (Base, Exponent));
      end;
   end Di_Felice_Wall_Factor;

   function Richardson_Zaki_Exponent
     (Re, Wall_Ratio : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Richardson_Zaki_Exponent (X (1), X (2)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Re.Value, Wall_Ratio.Value],
           [Re.Std_Dev, Wall_Ratio.Std_Dev],
           "re,wall_ratio");
   end Richardson_Zaki_Exponent;

   function Garside_Al_Dibouni_Exponent
     (Re : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Garside_Al_Dibouni_Exponent (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Re.Value], [Re.Std_Dev], "re");
   end Garside_Al_Dibouni_Exponent;

   function Rowe_Exponent (Re : U.Measured) return U.Measured_Result is
      function Plain (X : U.Real_Array) return Result
      is (Rowe_Exponent (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Re.Value], [Re.Std_Dev], "re");
   end Rowe_Exponent;

   function Hindered_Settling_Velocity
     (V_Terminal, Voidage, Exponent : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Hindered_Settling_Velocity (X (1), X (2), X (3)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([V_Terminal.Value, Voidage.Value, Exponent.Value],
           [V_Terminal.Std_Dev, Voidage.Std_Dev, Exponent.Std_Dev],
           "v_terminal,voidage,exponent");
   end Hindered_Settling_Velocity;

   function Expanded_Bed_Voidage
     (Velocity, V_Terminal, Exponent : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Expanded_Bed_Voidage (X (1), X (2), X (3)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Velocity.Value, V_Terminal.Value, Exponent.Value],
           [Velocity.Std_Dev, V_Terminal.Std_Dev, Exponent.Std_Dev],
           "velocity,v_terminal,exponent");
   end Expanded_Bed_Voidage;

   function Francis_Wall_Factor
     (Wall_Ratio : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Francis_Wall_Factor (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Wall_Ratio.Value], [Wall_Ratio.Std_Dev], "wall_ratio");
   end Francis_Wall_Factor;

   function Haberman_Sayre_Wall_Factor
     (Wall_Ratio : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Haberman_Sayre_Wall_Factor (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Wall_Ratio.Value], [Wall_Ratio.Std_Dev], "wall_ratio");
   end Haberman_Sayre_Wall_Factor;

   function Munroe_Wall_Factor
     (Wall_Ratio : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Munroe_Wall_Factor (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Wall_Ratio.Value], [Wall_Ratio.Std_Dev], "wall_ratio");
   end Munroe_Wall_Factor;

   function Di_Felice_Wall_Factor
     (Re, Wall_Ratio : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Di_Felice_Wall_Factor (X (1), X (2)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Re.Value, Wall_Ratio.Value],
           [Re.Std_Dev, Wall_Ratio.Std_Dev],
           "re,wall_ratio");
   end Di_Felice_Wall_Factor;

end Hindered;
