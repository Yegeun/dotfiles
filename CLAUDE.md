# CLAUDE.md — dotfiles

Personal macOS dev environment config. Not an app: running code here means shell scripts that symlink config into `$HOME`, plus one small Rust crate (`claude/tools`). `./check.sh` checks both.

## What this repo is

`~/dotfiles` is the source of truth for config; the actual tool config paths (`~/.zshrc`, `~/.config/nvim`, `~/.config/herdr/config.toml`, `~/.claude/skills/*`, `~/.kiro/*`, etc.) are **symlinks pointing back into this repo**. Editing a symlinked file anywhere edits the tracked file here — that's intentional, not a bug.

## Layout

| Path | Purpose |
|---|---|
| `install-all-and-symlink.sh` | Setup entry point — component picker (interactive by default; `--all` / `--only a,b` / `--skip a,b` / `--list`). Each component installs its binaries and runs its `setup-*.sh`. Homebrew is only installed if a selected component needs it. Add a new component to the `COMPONENTS` array + its own `if wants <name>` block. |
| `setup-*.sh` | Per-tool setup — each `mkdir -p`s the real config dir and `ln -sf`s from this repo into it |
| `update.sh` | Pulls, upgrades Homebrew packages and re-runs the setup scripts. It has its own list of them, so a new `setup-*.sh` needs a line here as well as in the installer |
| `check.sh`, `.githooks/pre-commit` | shellcheck over every tracked shell script, then `cargo fmt`, clippy (pedantic) and the tests for `claude/tools`. Runs before every commit once `core.hooksPath` is `.githooks`, which the installer and `update.sh` both set |
| `zshrc`, `p10k.zsh` | Zsh (oh-my-zsh) + Powerlevel10k, symlinked via `setup-zsh.sh` |
| `nvim/` | Neovim config (lazy.nvim), symlinked via `setup-nvim.sh` |
| `herdr/`, `herdr-sessionizer` | Herdr (the terminal multiplexer; tmux is gone) config, via `setup-herdr.sh`, linked to `~/.config/herdr/config.toml`. `herdr-sessionizer` is the project picker behind the `t` alias and prefix `f`, run from its `~/dotfiles` path. `nvim/lua/plugins/herdr-runner.lua` sends `<leader>r` / `<leader>ta` to the Herdr pane below. Human guide: `herdr/README.md` |
| `.env`, `.env.example` | Keys for this machine, read from the file by the tool that needs one (`yve`). Never export them from `zshrc`: every program a shell starts could then read them. `.env` is ignored by git and must never be committed; `.env.example` lists the names only |
| `setup-video.sh` | The `video` component: ffmpeg, yt-dlp, Rust, Handy, and the `audio-offset` and `yve` tools. The editing workspace is a private repo, so it is found by a `Developer/*` search and never named or cloned here |
| `kitty/` | Terminal config (`kitty.conf` + the Catppuccin Macchiato palette it `include`s), via `setup-kitty.sh`. `term` is pinned to `xterm-256color` rather than kitty's `xterm-kitty` default, because ssh hosts without kitty's terminfo need a name they know |
| `lazygit-config.yml` | via `setup-lazygit.sh` |
| `filetypes/` | Finder default-app routing, via `setup-filetypes.sh` — builds `~/Applications/Open in Neovim.app` and makes it the default for every extension in `filetypes/extensions`. `filetypes/open-file` sends files inside an Xcode project to Xcode and the rest to nvim in a new kitty window. Swift and Objective-C are pinned to Xcode everywhere (`XCODE_EXTENSIONS` in the setup script). Edits to `open-file` apply immediately; edits to `extensions` need the setup script re-run |
| `kiro/` | Kiro CLI agents/hooks/skills, via `setup-kiro.sh` — symlinked into `~/.kiro/` |
| `claude/CLAUDE.md` | Global Claude Code instructions for every project, via `setup-claude.sh` — symlinked to `~/.claude/CLAUDE.md`. Not this file, which only describes this repo |
| `claude/skills/<name>/SKILL.md` | Claude Code skills, via `setup-claude.sh` — symlinked into `~/.claude/skills/<name>/SKILL.md`. `/prompt-review` gets its numbers from the `prompt-review` binary (`claude/tools`). `boris/` is Boris Cherny's Claude Code tips, pinned: the published file re-downloads itself, this copy never does; `boris/update.sh` refreshes it as a reviewable git diff |
| `claude/tools/`, `claude/hooks.json`, `claude/hooks-retired` | One Rust crate, three binaries that `setup-claude.sh` installs to `~/.cargo/bin` with `cargo install`. `chrome-tabs` is the hook: it notes every Chrome tab a session opens (PostToolUse on the `tabs_create_mcp` / `tabs_context_mcp` tools) and closes them through AppleScript at SessionEnd (`/clear`, exit), plus the day-old tabs of sessions that died without one; `~/.claude/chrome-tabs/off` leaves tabs open. `prompt-review` prints the numbers for the skill. `claude-hooks` merges the entries in `hooks.json` (once each, by command) into `~/.claude/settings.json`, which itself stays out of this repo, and removes every command listed in `hooks-retired`: when a hook's command changes, add the old one there. A running Claude session keeps the hooks it started with. `tests/fixtures/expected-*.txt` is what the Python original of `prompt-review` printed; do not regenerate it from the Rust binary |
| `routines/`, `setup-routines.sh` | Morning launchd jobs. `routines/jobs` is the index, one line per job. Each job's code and plist stay in its own repo; `setup-routines.sh` finds that repo, pulls it and runs its install script, but never clones it. `routines/status` is the `routines` command and flags any `com.yegeun.*` job not in the index, so add a line there for every new job. **This repo is public: never add private repo names, clone URLs or vault content.** That is why the vault is found by a `Vault/*` pattern and not named. Human guide: `docs/routines.md` |
| `docs/` | Deeper reference for neovim/shell/routines (keybindings etc.) |

## Adding a new symlinked skill/config

1. Put the real file under the matching source dir here (e.g. `claude/skills/<name>/SKILL.md`, `kiro/skills/<name>/SKILL.md`).
2. Make sure the tool's `setup-*.sh` picks it up — `setup-claude.sh` already loops over every dir in `claude/skills/*`, so a new Claude skill needs no script changes, just the folder. Other tools' scripts may need an explicit new `ln -sf` line (check `setup-kiro.sh` for the pattern).
3. Re-run that one `setup-*.sh` (or the full `install-all-and-symlink.sh`) to (re)create the symlink.
4. Never edit the `~/.foo` symlinked path expecting it to be gitignored-local — it's the same file as the one in this repo.

## Conventions

- Idempotent setup scripts: every `setup-*.sh` and the tool-install steps in `install-all-and-symlink.sh` check before installing/symlinking so re-running is always safe.
- Symlink individual files, not whole directories, when a target dir might also hold non-dotfiles-managed content (see `setup-kiro.sh`, `setup-claude.sh`).
- `README.md` is the human-facing quick start; this file is the map for Claude.
