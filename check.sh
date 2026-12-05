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

# A skill is instructions: what to do and what to watch for, never the story of how it was learned.
# boris is pinned from upstream and keeps its own text.
echo "skills: instructions only"
story='20[0-9]{2}-[0-9]{2}-[0-9]{2}|What happened|[Ll]earned (on|in|from) |as done on|(first|second|third) rejection|when this was written|that time|\((added|updated) |are §[0-9]+ and §[0-9]+'
stories=0
while IFS= read -r skill; do
    case "$skill" in claude/skills/boris/*) continue ;; esac
    # "(owner, 2026-12-05)" beside a rule says who decided it; any other date is history.
    if hits=$(sed -E 's/\(owner, [0-9]{4}-[0-9]{2}-[0-9]{2}[^)]*\)//g' "$skill" | grep -nE "$story"); then
        echo "$skill carries a date or tells a story. Write the step or the \"watch for\" line it led to:"
        echo "$hits" | cut -c1-160 | sed 's/^/  /'
        stories=1
    fi
done < <(git ls-files '*/skills/*/SKILL.md')
if [ "$stories" -ne 0 ]; then
    exit 1
fi

echo "✓ all checks pass"
