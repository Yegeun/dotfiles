#!/usr/bin/env bash
# Prompt coach: a UserPromptSubmit hook.
#
# Counts the real prompts in a session (slash commands and one-word nudges like
# "continue" do not count) and, every Nth one, hands Claude the last N prompts
# with a short rubric, asking it to end that reply with a "Prompt coaching"
# section: the one habit that would have improved those prompts most, and one
# of them rewritten. It calls no model itself, so it costs nothing per prompt.
#
# State:   ~/.claude/prompt-coach/<session_id>.jsonl   the session's prompts
# Config:  ~/.claude/prompt-coach/every   number of prompts between coachings (default 4)
#          ~/.claude/prompt-coach/off     exists = coaching paused (touch / rm it)
#          PROMPT_COACH=0                 same, for one shell
#
# Wired from ~/.claude/settings.json by ~/dotfiles/setup-claude.sh.

set -uo pipefail

DIR="$HOME/.claude/prompt-coach"
mkdir -p "$DIR"
[ "${PROMPT_COACH:-1}" = "0" ] && exit 0
[ -f "$DIR/off" ] && exit 0

EVERY=4
[ -f "$DIR/every" ] && EVERY="$(tr -dc '0-9' <"$DIR/every")"
[ -z "$EVERY" ] || [ "$EVERY" -lt 2 ] && EVERY=4

PY=$(cat <<'EOF'
import json, sys, os, re

state_dir, every = sys.argv[1], int(sys.argv[2])
try:
    data = json.load(sys.stdin)
except Exception:
    sys.exit(0)

prompt = (data.get("prompt") or "").strip()
session = re.sub(r"[^A-Za-z0-9_-]", "", data.get("session_id") or "")
if not prompt or not session:
    sys.exit(0)

# Not a prompt worth coaching: a slash command, or a one-line nudge.
words = prompt.split()
if prompt.startswith("/") or len(words) < 4:
    sys.exit(0)

path = os.path.join(state_dir, session + ".jsonl")
with open(path, "a", encoding="utf-8") as f:
    f.write(json.dumps({"p": prompt[:1500]}) + "\n")

with open(path, encoding="utf-8") as f:
    prompts = [json.loads(l)["p"] for l in f if l.strip()]

n = len(prompts)
if n % every:
    sys.exit(0)

recent = prompts[-every:]
listing = "\n".join(f"{i + 1}. {p}" for i, p in enumerate(recent))

context = f"""PROMPT COACH (fires every {every} prompts; the user asked for this).
Do the task in this prompt as normal. Then END your reply with a section headed "Prompt coaching" of at most 120 words. Rate the last {every} prompts below against the rubric, name the ONE habit that would have most improved the results, and show ONE of the prompts rewritten with that habit (keep the user's own words where you can). No praise padding, no more than one tip.

Rubric (from the Claude Code docs, Boris Cherny and Cat Wu):
- Outcome, not steps: say what done looks like; let Claude find the files.
- Full context in the first turn: goal, constraints (what not to touch), acceptance criteria.
- A way to verify: name the test, page, command or screenshot that proves it works.
- Point at a reference: a URL, file, or "like the X page" to match.
- Give the artifact: paste the error, log or screenshot rather than describing it.
- One ask per prompt; several asks become a numbered list or separate sessions/worktrees.
- Concrete over vague: "44px" not "a bit bigger"; "this" and "it" name the thing.
- Big or fuzzy feature: ask Claude to interview you first, or use plan mode.
- Say the answer shape you want: HTML report, list, one line, a diff.
- A repeated correction belongs in CLAUDE.md or a skill, not in the next prompt.

The last {every} prompts:
{listing}"""

print(json.dumps({"hookSpecificOutput": {"hookEventName": "UserPromptSubmit", "additionalContext": context}}))
EOF
)

exec python3 -I -c "$PY" "$DIR" "$EVERY"
