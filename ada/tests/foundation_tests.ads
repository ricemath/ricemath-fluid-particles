with AUnit.Test_Fixtures;

--  Tests compare floating point values outside the SPARK proof subset.

package Foundation_Tests
  with SPARK_Mode => Off
is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Errors (T : in out Test);
   procedure Fixtures (T : in out Test);
   procedure Replay (T : in out Test);
   procedure Constants (T : in out Test);
end Foundation_Tests;
