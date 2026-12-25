with AUnit.Test_Fixtures;

package Uncertain_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Measured_Drag (T : in out Test);
   procedure Numeric_Gradient (T : in out Test);
end Uncertain_Tests;
