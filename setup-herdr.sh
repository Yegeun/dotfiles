#!/usr/bin/env bash

# Get the directory where this script is located
DOTFILES_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "Setting up Herdr configuration..."

for tool in herdr fzf; do
    if ! command -v $tool &> /dev/null; then
        echo "  Installing $tool..."
        brew install $tool
    fi
done

mkdir -p "${HOME}/.config/herdr"
ln -sf "${DOTFILES_DIR}/herdr/config.toml" "${HOME}/.config/herdr/config.toml"
chmod +x "${DOTFILES_DIR}/herdr-sessionizer"
herdr config check
echo "  ✓ Linked herdr/config.toml"

# Lets Herdr resume a Claude Code session after its server restarts.
herdr integration install claude > /dev/null && echo "  ✓ Claude Code integration"

echo "✓ Herdr setup complete!"
