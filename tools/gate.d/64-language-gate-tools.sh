# Step: each language gate stops with "MISSING TOOL: NAME" when its tool is absent,
# and no gate script prints a skipped check. Run with PATH holding only bash, dirname, readlink.
echo "== Language gates: a missing tool stops the gate"
lang_root=$PWD
lang_bin="$lang_root/target/language-gate-tools/bin"
mkdir -p "$lang_bin"
for lang_prog in bash dirname readlink; do
  ln -sf "$(command -v "$lang_prog")" "$lang_bin/$lang_prog"
done
lang_red=0
lang_check() {
  local script=$1 tool=$2 out status
  out="$lang_root/target/language-gate-tools/$tool.out"
  status=0
  PATH="$lang_bin" "$lang_bin/bash" "$lang_root/$script" >"$out" 2>&1 || status=$?
  if [ "$status" -ne 1 ]; then
    echo "language gate: $script ends with status $status, expected 1" >&2
    lang_red=1
  fi
  if ! grep -qxF "MISSING TOOL: $tool" "$out"; then
    echo "language gate: $script does not print MISSING TOOL: $tool" >&2
    lang_red=1
  fi
}
lang_check kotlin/gate.sh kotlinc
lang_check php/gate.sh php
lang_check swift/gate.sh swift
lang_check vb/gate.sh dotnet
for lang_script in kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; do
  if grep -n 'S[K]IPPED' "$lang_root/$lang_script" >&2; then
    echo "language gate: $lang_script still has a skipped check" >&2
    lang_red=1
  fi
done
if [ "$lang_red" -ne 0 ]; then
  echo "Language gates: a missing tool does not stop a gate" >&2
  exit 1
fi
echo "Language gates: all four stop on a missing tool"
