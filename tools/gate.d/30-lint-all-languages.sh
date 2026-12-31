step "lint of the languages other than Rust and Python (tools/lint.sh)"
sh tools/lint.sh --all
step "lint script test: temporary repository, false linters"
sh tests/lint_script/run.sh
