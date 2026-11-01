#!/usr/bin/env bash

# Get the directory where this script is located
DOTFILES_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "Setting up Claude Code configuration..."

# Global instructions, loaded in every project
mkdir -p "${HOME}/.claude"
ln -sf "${DOTFILES_DIR}/claude/CLAUDE.md" "${HOME}/.claude/CLAUDE.md"

# Symlink skills — each skill is a directory containing SKILL.md (plus any
# scripts beside it, which the SKILL.md reaches by its ~/dotfiles path)
for skill_dir in "${DOTFILES_DIR}"/claude/skills/*/; do
    [ -d "$skill_dir" ] || continue
    skill_name="$(basename "$skill_dir")"
    mkdir -p "${HOME}/.claude/skills/${skill_name}"
    ln -sf "${DOTFILES_DIR}/claude/skills/${skill_name}/SKILL.md" "${HOME}/.claude/skills/${skill_name}/SKILL.md"
done

# Symlink hooks — one script per file under claude/hooks
mkdir -p "${HOME}/.claude/hooks"
for hook in "${DOTFILES_DIR}"/claude/hooks/*.sh; do
    [ -f "$hook" ] || continue
    chmod +x "$hook"
    ln -sf "$hook" "${HOME}/.claude/hooks/$(basename "$hook")"
done

# Register the hooks from claude/hooks.json in ~/.claude/settings.json.
# settings.json itself stays out of this repo (it holds machine and project
# specifics), so only the hook entries are merged in, and only once each.
python3 -I - "${DOTFILES_DIR}/claude/hooks.json" "${HOME}/.claude/settings.json" <<'EOF'
import json, sys, os
wanted = json.load(open(sys.argv[1]))
path = sys.argv[2]
settings = json.load(open(path)) if os.path.exists(path) else {}
hooks = settings.setdefault("hooks", {})
added = 0
for event, groups in wanted.items():
    have = hooks.setdefault(event, [])
    present = {h.get("command") for g in have for h in g.get("hooks", [])}
    for g in groups:
        if any(h.get("command") in present for h in g.get("hooks", [])):
            continue
        have.append(g)
        added += 1
if added:
    tmp = path + ".tmp"
    with open(tmp, "w") as f:
        json.dump(settings, f, indent=2)
        f.write("\n")
    os.replace(tmp, path)
print(f"✓ hooks registered in settings.json ({added} added)")
EOF

echo "✓ Claude Code setup complete!"
