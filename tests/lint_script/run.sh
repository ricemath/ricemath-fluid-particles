#!/bin/sh
# Test of tools/lint.sh in a temporary git repository with two language folders and false linters.
# It needs no real linter: the false ones are the only tools on its PATH that the script uses.
set -eu
here=$(cd "$(dirname "$0")/../.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/bin" "$tmp/home" "$tmp/origin"
# A false linter fails when the language folder holds a file named bad.
for tool in perlcritic mh_lint; do
    folder=perl; [ "$tool" = mh_lint ] && folder=matlab
    printf '#!/bin/sh\ntest ! -e %s/bad\n' "$folder" >"$tmp/bin/$tool"
done
for tool in podchecker mh_style; do printf '#!/bin/sh\nexit 0\n' >"$tmp/bin/$tool"; done
chmod +x "$tmp/bin"/*
git init -q --bare "$tmp/origin"
git init -q "$tmp/work"
cd "$tmp/work"
git config user.email t@example.invalid
git config user.name t
mkdir -p tools perl/lib matlab
cp "$here/tools/lint.sh" tools/lint.sh
echo a >perl/lib/a.pm
echo a >matlab/a.m
git add -A
git commit -qm start
git remote add origin "$tmp/origin"
git push -q origin HEAD:refs/heads/base
git fetch -q origin
run() { HOME="$tmp/home" PATH="$tmp/bin:/usr/bin:/bin" sh tools/lint.sh "$@" 2>&1; }
fail() { echo "lint script test: $*" >&2; exit 1; }

out=$(run) || fail "a clean branch must pass"
case $out in *"lint: "*) fail "a clean branch must name no language: $out" ;; esac

echo b >perl/new.pm
out=$(run) || fail "a new file with no finding must pass"
case $out in *"lint: perl is done"*) ;; *) fail "the new perl file is not linted: $out" ;; esac
case $out in *matlab*) fail "an unchanged language is linted: $out" ;; esac

touch perl/bad
if out=$(run); then fail "a finding must exit 1"; fi
case $out in *"lint: perl has findings"*) ;; *) fail "the finding must name the language: $out" ;; esac

rm perl/bad perl/new.pm
rm "$tmp/bin/mh_lint"
if out=$(run matlab); then fail "a missing tool must fail"; fi
case $out in *"lint: matlab has findings"*) ;; *) fail "the missing tool must name the language: $out" ;; esac
echo "lint script test: ok"
