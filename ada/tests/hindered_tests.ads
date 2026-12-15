with AUnit.Test_Fixtures;

package Hindered_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Replay_And_Properties (T : in out Test);
end Hindered_Tests;
