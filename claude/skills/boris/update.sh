#!/usr/bin/env bash
# Refresh the pinned /boris skill from howborisusesclaudecode.com.
#
# The published file tells Claude to re-download itself on every run. This repo
# keeps a pinned copy instead, so an update is a git diff you read before it can
# change how Claude behaves. Run this, read `git diff claude/skills/boris`, commit.

set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TMP="$(mktemp)"
trap 'rm -f "$TMP"' EXIT

curl -fsSL -o "$TMP" https://howborisusesclaudecode.com/api/install

python3 -I - "$TMP" "$HERE/SKILL.md" <<'EOF'
import re, sys
new = open(sys.argv[1], encoding="utf-8").read()
cur = open(sys.argv[2], encoding="utf-8").read()

# Keep our short frontmatter; take the new version and date.
m = re.match(r"---\n(.*?)\n---\n", new, re.S)
if not m:
    sys.exit("downloaded file has no frontmatter")
meta = dict(l.split(":", 1) for l in m.group(1).splitlines() if re.match(r"^[a-z-]+:", l))
ours = re.match(r"---\n(.*?)\n---\n", cur, re.S).group(1)
for key in ("version", "date"):
    if key in meta:
        ours = re.sub(rf"^{key}:.*$", f"{key}: {meta[key].strip()}", ours, flags=re.M)

body = new[m.end():]
# Drop the self-updating instruction; keep the pinned note.
body = re.sub(r"> \*\*UPDATE CHECK:\*\*.*?\n\n", "", body, count=1, flags=re.S)
note = ("> This copy is pinned in `~/dotfiles` on purpose: it does not fetch or overwrite itself.\n"
        "> To update it, run `~/dotfiles/claude/skills/boris/update.sh`, read the `git diff`, then commit.\n")
body = re.sub(r"(# Boris Cherny's Claude Code Workflow Tips\n\n)", r"\1" + note + "\n", body, count=1)
open(sys.argv[2], "w", encoding="utf-8").write(f"---\n{ours}\n---\n{body}")
print("updated to", meta.get("version", "?").strip())
EOF
