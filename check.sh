#!/usr/bin/env bash
# Checks everything in this repo that a tool can check. Runs before every commit
# (.githooks/pre-commit) and by hand: ./check.sh
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"

if ! command -v shellcheck &> /dev/null; then
    echo "shellcheck is missing: brew install shellcheck"
    exit 1
fi

# Every tracked file that starts with a bash or sh shebang, whatever it is called.
scripts=(routines/lib.sh)
while IFS= read -r file; do
    if [ -f "$file" ] && head -n 1 "$file" | grep -Eq '^#!.*(ba)?sh( |$)'; then
        scripts+=("$file")
    fi
done < <(git ls-files)

echo "shellcheck: ${#scripts[@]} scripts"
shellcheck -x "${scripts[@]}"

echo "cargo: fmt, clippy, test (claude/tools)"
(
    cd claude/tools
    cargo fmt --check
    cargo clippy --quiet --all-targets -- -D warnings
    cargo test --quiet > /dev/null
)

echo "✓ all checks pass"
