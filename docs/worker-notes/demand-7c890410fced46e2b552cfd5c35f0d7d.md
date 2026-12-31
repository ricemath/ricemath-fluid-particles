I will inspect the page checker and all user install text for registry absence claims.
I will revise install sections to lead with package commands and conditional source build steps.
I will update focused checks, then run those checks and related page tests.
I will leave tools/gate.sh for the factory because the task forbids a full gate run.
The active changes already covered C# and Java install order and added registry checks.
I removed two stale absence statements from Perl and VB user pages, and made the self-test verify the page name.
Next I will run the page checker, checker self-test, focused Rust test, and lint on the changed Python file.
Page checker, full page scan, install-text Rust test, lint table check, Ruff, and whitespace check all pass.
The user pages now avoid current registry absence claims, with the Python platform table retained as allowed.
