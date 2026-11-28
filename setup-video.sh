#!/usr/bin/env bash
# The video editing workspace: the programs it drives, my two Rust tools, and the dictation app.
set -euo pipefail

DEV="${HOME}/Developer"
echo "Setting up video editing..."

for tool in ffmpeg yt-dlp cmake gh; do
    if ! command -v "$tool" &> /dev/null; then
        echo "  Installing $tool..."
        brew install "$tool"
    fi
done

if ! command -v cargo &> /dev/null; then
    echo "  Installing Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    # shellcheck disable=SC1091
    source "${HOME}/.cargo/env"
fi

# Free local dictation (the Wispr Flow replacement). macOS only.
if [[ "$(uname)" == "Darwin" && ! -d /Applications/Handy.app ]]; then
    echo "  Installing Handy..."
    brew install --cask handy
fi

mkdir -p "$DEV"
if [[ ! -d "${DEV}/audio-offset" ]]; then
    echo "  Cloning audio-offset..."
    git clone "https://github.com/Yegeun/audio-offset.git" "${DEV}/audio-offset"
fi

# The editing workspace is a private repo, so it is found, never named or cloned here:
# the folder under ~/Developer whose Cargo.toml builds yve.
workspace=""
for dir in "${DEV}"/*/; do
    if grep -qs '^name = "yve"$' "${dir}Cargo.toml"; then
        workspace="${dir%/}"
        break
    fi
done
if [[ -z $workspace ]]; then
    echo "  ✗ No yve workspace in ${DEV}. Clone it there by hand, then re-run."
    exit 1
fi

echo "  Building yve (the first build compiles the speech library; a few minutes)..."
cargo install --quiet --path "${DEV}/audio-offset"
cargo install --quiet --path "$workspace"
echo "  ✓ audio-offset and yve are on PATH"

(cd "$workspace" && yve doctor)
echo "✓ Video setup complete! Open ${workspace} and run: claude"
