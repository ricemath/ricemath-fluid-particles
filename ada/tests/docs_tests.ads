with AUnit.Test_Fixtures;

package Docs_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Page_And_Index (T : in out Test);
end Docs_Tests;
