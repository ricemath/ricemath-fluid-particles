with AUnit.Test_Fixtures;

package Curve_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Measured_Curves (T : in out Test);
end Curve_Tests;
