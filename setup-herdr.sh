#!/usr/bin/env bash
set -euo pipefail

# Get the directory where this script is located
DOTFILES_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "Setting up Herdr configuration..."

# fzf and jq are what herdr-sessionizer picks and reads with.
for tool in herdr fzf jq; do
    if ! command -v "$tool" &> /dev/null; then
        echo "  Installing $tool..."
        brew install "$tool"
    fi
done

# Ctrl+h/j/k/l across Herdr panes and Neovim splits. Pinned to the commit that was read;
# nvim/lua/plugins/herdr-nvim-nav.lua pins the Neovim half to the same one. The config
# check below fails without it, because config.toml binds its actions.
NAV_PLUGIN="aimdevlee/herdr-nvim-nav"
NAV_COMMIT="ec047fd6d8d0269d54a34e9405af28d8aad4c8f0"
if ! herdr plugin list --json | grep -q "\"resolved_commit\":\"${NAV_COMMIT}\""; then
    echo "  Installing the ${NAV_PLUGIN} plugin..."
    herdr plugin install "$NAV_PLUGIN" --ref "$NAV_COMMIT"
fi

mkdir -p "${HOME}/.config/herdr"
ln -sf "${DOTFILES_DIR}/herdr/config.toml" "${HOME}/.config/herdr/config.toml"
chmod +x "${DOTFILES_DIR}/herdr-sessionizer"
herdr config check
echo "  ✓ Linked herdr/config.toml"

# Lets Herdr resume a Claude Code session after its server restarts.
herdr integration install claude > /dev/null && echo "  ✓ Claude Code integration"

echo "✓ Herdr setup complete!"
