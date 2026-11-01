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
./install-all-and-symlink.sh --only nvim,tmux
./install-all-and-symlink.sh --skip kitty,font
./install-all-and-symlink.sh --list       # show components
```

Components: `core`, `zsh`, `font`, `nvim`, `tmux`, `kitty`, `lazygit`, `filetypes`, `kiro`, `claude`, `routines`.
Each one installs its binary/app (if needed) *and* runs its `setup-*.sh` symlinking step.

## After Install

1. Restart terminal or `source ~/.zshrc`
2. Open tmux → `` ` + I `` to install plugins
3. Open nvim → plugins auto-install

## Claude Code

`./setup-claude.sh` symlinks the global `CLAUDE.md`, every skill under `claude/skills/` and every hook under `claude/hooks/`, and registers the hooks in `~/.claude/settings.json`.

| Thing | What it does |
|-------|--------------|
| `/boris` | Boris Cherny's Claude Code tips, pinned here. `claude/skills/boris/update.sh` fetches a newer version as a git diff to read before committing |
| `/prompt-review` | Reads `~/.claude/history.jsonl` and reports which prompting habits to change, with your own prompts rewritten. `--days 30` or `--project <path>` narrows it |
| Prompt coach hook | Every 4th real prompt, Claude ends its reply with one tip on the last 4 prompts. `echo 8 > ~/.claude/prompt-coach/every` changes the cadence; `touch ~/.claude/prompt-coach/off` pauses it, `rm` resumes |

## Documentation

| Doc | Contents |
|-----|----------|
| [Neovim](docs/neovim.md) | LSP, keybindings, plugins |
| [Tmux](docs/tmux.md) | Sessions, panes, shortcuts |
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

### Tmux (`` ` `` = prefix)

| Key | Action |
|-----|--------|
| `Prefix + f` | Session manager |
| `Prefix + :` | Command menu |
| `Prefix + \|` | Split horizontal |
| `Prefix + -` | Split vertical |
| `Ctrl+h/j/k/l` | Navigate panes |

### Shell

| Key | Action |
|-----|--------|
| `Ctrl+R` | Search history |
| `Ctrl+T` | Search files |
| `t` | tmux-sessionizer |
| `lg` | lazygit |
| `routines` | Morning jobs and whether they ran |

## Contents

```
dotfiles/
├── nvim/           # Neovim config (lazy.nvim)
├── docs/           # Documentation
├── tmux.conf       # Tmux config (catppuccin)
├── tmux-sessionizer
├── tmux-command-menu
├── zshrc           # Zsh config (oh-my-zsh)
├── p10k.zsh        # Powerlevel10k theme
├── kitty/          # Terminal config (kitty, catppuccin macchiato)
├── filetypes/      # Open code/text files in nvim from Finder (Xcode for Xcode projects)
├── routines/       # Index of the morning jobs and the `routines` status command
└── lazygit-config.yml
```

## Update

```bash
cd ~/dotfiles && git pull && ./install-all-and-symlink.sh --all
```
