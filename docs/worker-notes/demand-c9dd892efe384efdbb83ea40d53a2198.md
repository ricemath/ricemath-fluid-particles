I will add a harness check before writing the XLL document, so missing documentation fails observably.
I will document registered functions, installation and unblock steps, build, lint and a checked example.
I will edit the named files, run focused checks and tools/gate.sh; the launcher handles git writes.
Added docs.c first and linked it through the fixed harness translation unit; next build and demonstrate failure with the document absent.
