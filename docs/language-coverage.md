# Language coverage

Each language folder of this library should have each function of the C header. A function that
a language does not have yet is in `tools/language_gaps/LANGUAGE.txt`; other tasks write these functions.
Names with the same first word (before the first `_`) share a line, sorted with one space
between names; lines are sorted too. Single-name lines are also accepted.
A function that a language cannot have, or has with another name, is in the table below with the
reason. The gate runs `tools/check_language_functions.py` to keep this page and the list true.

| language | function | reason |
| --- | --- | --- |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
