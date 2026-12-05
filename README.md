# Dotfiles

My personal configuration files for macOS development setup.

## Quick Start

```bash
# Clone and install (asks about each component)
git clone https://github.com/Yegeun/dotfiles.git ~/dotfiles
cd ~/dotfiles && ./install-all-and-symlink.sh
```

Pick what gets installed:

```bash
./install-all-and-symlink.sh              # interactive [Y/n] per component
./install-all-and-symlink.sh --all        # everything, no prompts
./install-all-and-symlink.sh --only nvim,herdr
./install-all-and-symlink.sh --skip kitty,font
./install-all-and-symlink.sh --list       # show components
```

Components: `core`, `zsh`, `font`, `nvim`, `herdr`, `kitty`, `lazygit`, `filetypes`, `kiro`, `claude`, `routines`, `video`.
Each one installs its binary/app (if needed) *and* runs its `setup-*.sh` symlinking step.

## After Install

1. Restart terminal or `source ~/.zshrc`
2. `t` picks a project and opens its Herdr workspace
3. Open nvim → plugins auto-install

## Claude Code

`./setup-claude.sh` symlinks the global `CLAUDE.md` and every skill under `claude/skills/`, builds the Rust tools in `claude/tools/` into `~/.cargo/bin` (installing Rust first if it is missing), and registers the hooks in `~/.claude/settings.json`.

| Thing | What it does |
|-------|--------------|
| `/boris` | Boris Cherny's Claude Code tips, pinned here. `claude/skills/boris/update.sh` fetches a newer version as a git diff to read before committing |
| `/prompt-review` | Reads `~/.claude/history.jsonl` and reports which prompting habits to change, with your own prompts rewritten. `--days 30` or `--project <path>` narrows it |
| Chrome tabs hook | When a session ends (`/clear`, exit), the Chrome tabs it opened are closed. `touch ~/.claude/chrome-tabs/off` leaves them open, `rm` resumes |

## Documentation

| Doc | Contents |
|-----|----------|
| [Neovim](docs/neovim.md) | LSP, keybindings, plugins |
| [Herdr](herdr/README.md) | Workspaces, panes, shortcuts |
| [Shell](docs/shell.md) | Aliases, fzf, prompt |
| [Morning routines](docs/routines.md) | What runs each morning, and moving it to a new Mac |

## Quick Reference

### Neovim (`<Space>` = leader)

| Key | Action |
|-----|--------|
| `<leader>ff` | Find files |
| `<leader>fg` | Live grep |
| `<leader>cf` | Format |
| `<leader>ca` | Code action |
| `<leader>cr` | Rename |
| `<leader>e` | File explorer |
| `<leader>gg` | LazyGit |
| `<leader>db` | Toggle breakpoint |
| `<leader>dc` | Debug continue |
| `<leader>du` | Debug UI |

### Herdr (`` ` `` = prefix)

| Key | Action |
|-----|--------|
| `Prefix + f` | Project picker |
| `Prefix + ?` | Every key binding |
| `Prefix + \|` | Split side by side |
| `Prefix + -` | Split stacked |
| `Prefix + h/j/k/l` | Navigate panes |
| `Prefix + q` | Detach |

### Shell

| Key | Action |
|-----|--------|
| `Ctrl+R` | Search history |
| `Ctrl+T` | Search files |
| `t` | Project picker (herdr-sessionizer) |
| `ta` | Attach to Herdr |
| `lg` | lazygit |
| `routines` | Morning jobs and whether they ran |

## Contents

```
dotfiles/
├── nvim/           # Neovim config (lazy.nvim)
├── docs/           # Documentation
├── herdr/          # Herdr (terminal multiplexer) config
├── herdr-sessionizer  # Project picker
├── zshrc           # Zsh config (oh-my-zsh)
├── p10k.zsh        # Powerlevel10k theme
├── kitty/          # Terminal config (kitty, catppuccin macchiato)
├── filetypes/      # Open code/text files in nvim from Finder (Xcode for Xcode projects)
├── routines/       # Index of the morning jobs and the `routines` status command
├── check.sh        # shellcheck, the Rust checks, and skills hold instructions only (no dates, no stories); runs before every commit
├── claude/         # Claude Code global instructions, skills, hooks and the Rust tools behind them
├── kiro/           # Kiro CLI agents, hooks and skills
├── .env.example    # Names of the keys this machine needs; copy to .env (never committed)
└── lazygit-config.yml
```

## Update

```bash
cd ~/dotfiles && git pull && ./install-all-and-symlink.sh --all
```
