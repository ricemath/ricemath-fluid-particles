with Drag_Basic;
with Drag_Curve;
with Drag_Simple;
with Terminal;

package body Law is
   use Ricemath_Fluid_Particles;
   package Basic is new Drag_Basic (Real, N);
   package Curve is new Drag_Curve (Real, N);
   package Simple is new Drag_Simple (Real, N);
   package Term is new Terminal (Real, N);
   function Re_Max (Item : Drag_Law) return Real
   is (case Item.Kind is
         when Stokes                  => Stokes_Re_Max,
         when Oseen                   => Oseen_Re_Max,
         when Schiller_Naumann        => Schiller_Naumann_Re_Max,
         when Clift_Gauvin            => Clift_Gauvin_Re_Max,
         when Haider_Levenspiel       => Haider_Levenspiel_Re_Max,
         when Morrison                => Morrison_Re_Max,
         when Cheng                   => Cheng_Re_Max,
         when Khan_Richardson         => Khan_Richardson_Re_Max,
         when Swamee_Ojha             => Swamee_Ojha_Re_Max,
         when Rouse                   => Rouse_Re_Max,
         when Engelund_Hansen         => Engelund_Hansen_Re_Max,
         when Graf                    => Graf_Re_Max,
         when Mikhailov_Freire        => Mikhailov_Freire_Re_Max,
         when Almedeij                => Almedeij_Re_Max,
         when Holzer_Sommerfeld       => Holzer_Sommerfeld_Re_Max,
         when Tran_Cong               => Tran_Cong_Re_Max,
         when Haider_Levenspiel_Shape => Haider_Levenspiel_Shape_Re_Max,
         when Ganser                  => Ganser_Re_Max);
   function Drag_Coefficient (Item : Drag_Law; Re : Real) return Result is
   begin
      case Item.Kind is
         when Stokes                  =>
            return Basic.Stokes_Drag_Coefficient (Re);

         when Oseen                   =>
            return Basic.Oseen_Drag_Coefficient (Re);

         when Schiller_Naumann        =>
            return Basic.Schiller_Naumann_Drag_Coefficient (Re);

         when Clift_Gauvin            =>
            return Curve.Clift_Gauvin_Drag_Coefficient (Re);

         when Haider_Levenspiel       =>
            return Curve.Haider_Levenspiel_Drag_Coefficient (Re);

         when Morrison                =>
            return Curve.Morrison_Drag_Coefficient (Re);

         when Cheng                   =>
            return Simple.Cheng_Drag_Coefficient (Re);

         when Khan_Richardson         =>
            return Simple.Khan_Richardson_Drag_Coefficient (Re);

         when Swamee_Ojha             =>
            return Simple.Swamee_Ojha_Drag_Coefficient (Re);

         when Rouse                   =>
            return Simple.Rouse_Drag_Coefficient (Re);

         when Engelund_Hansen         =>
            return Simple.Engelund_Hansen_Drag_Coefficient (Re);

         when Graf                    =>
            return Simple.Graf_Drag_Coefficient (Re);

         when Mikhailov_Freire        =>
            return Simple.Mikhailov_Freire_Drag_Coefficient (Re);

         when Almedeij                =>
            return Curve.Almedeij_Drag_Coefficient (Re);

         when Holzer_Sommerfeld
            | Tran_Cong
            | Haider_Levenspiel_Shape
            | Ganser                  =>
            --  Drag_Shape has no Ada port yet; report it as a value.
            return
              Failure
                (No_Value, "", "shape drag laws are not yet ported to Ada");
      end case;
   end Drag_Coefficient;
   function Settling_Velocity
     (Item                                     : Drag_Law;
      Diameter, Rho_Particle, Rho_Fluid, Mu, G : Real) return Result
   is
      function Cd (Re : Real) return Result;
      function Cd (Re : Real) return Result
      is (Drag_Coefficient (Item, Re));
   begin
      return
        Term.Terminal_Velocity
          (Diameter, Rho_Particle, Rho_Fluid, Mu, G, Re_Max (Item),
           Cd'Access);
   end Settling_Velocity;
end Law;
