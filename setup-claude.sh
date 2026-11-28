#!/usr/bin/env bash
set -euo pipefail

# Get the directory where this script is located
DOTFILES_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "Setting up Claude Code configuration..."

# Global instructions, loaded in every project
mkdir -p "${HOME}/.claude"
ln -sf "${DOTFILES_DIR}/claude/CLAUDE.md" "${HOME}/.claude/CLAUDE.md"

# Symlink skills — each skill is a directory containing SKILL.md
for skill_dir in "${DOTFILES_DIR}"/claude/skills/*/; do
    [ -d "$skill_dir" ] || continue
    skill_name="$(basename "$skill_dir")"
    mkdir -p "${HOME}/.claude/skills/${skill_name}"
    ln -sf "${DOTFILES_DIR}/claude/skills/${skill_name}/SKILL.md" "${HOME}/.claude/skills/${skill_name}/SKILL.md"
done

# The Rust tools in claude/tools: chrome-tabs (the hook), prompt-review (the /prompt-review
# skill's numbers) and claude-hooks (the settings.json merge below), installed to ~/.cargo/bin.
if ! command -v cargo &> /dev/null; then
    echo "  Installing Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    # shellcheck disable=SC1091
    source "${HOME}/.cargo/env"
fi
echo "  Building the tools (the first build takes about a minute)..."
cargo install --quiet --locked --path "${DOTFILES_DIR}/claude/tools"
echo "  ✓ chrome-tabs, prompt-review and claude-hooks are in ~/.cargo/bin"

# Hooks used to be scripts linked into ~/.claude/hooks. Remove links left pointing at
# files this repo no longer has.
for link in "${HOME}"/.claude/hooks/*; do
    if [ -L "$link" ] && [ ! -e "$link" ] && [[ "$(readlink "$link")" == "${DOTFILES_DIR}/"* ]]; then
        rm "$link"
    fi
done

# Register the hooks from claude/hooks.json in ~/.claude/settings.json, and remove the ones
# in claude/hooks-retired. settings.json itself stays out of this repo (it holds machine and
# project specifics), so only the hook entries are merged in, and only once each.
"${HOME}/.cargo/bin/claude-hooks" "${DOTFILES_DIR}/claude/hooks.json" "${HOME}/.claude/settings.json" \
    --retired "${DOTFILES_DIR}/claude/hooks-retired"

echo "✓ Claude Code setup complete!"
