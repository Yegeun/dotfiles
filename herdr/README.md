# Herdr

My old tmux setup, moved to [Herdr](https://herdr.dev): a terminal multiplexer that knows which coding
agent in which pane is working, idle or waiting for me.

## Install

```bash
bash setup-herdr.sh
```

Installs Herdr, fzf and jq with Homebrew and the pane navigation plugin, links `herdr/config.toml`
to `~/.config/herdr/config.toml`, and adds Herdr's Claude Code integration so a session resumes
after a restart.

## Daily use

| Do | Keys or command |
|---|---|
| Pick a project and open its workspace | `t` in a shell, or prefix `f` inside Herdr |
| Attach to the running session | `ta` (or `herdr`) |
| Detach, leaving everything running | prefix `q` |
| Split side by side / stacked | prefix `\|` / prefix `-` |
| Move between panes | prefix `h` `j` `k` `l` |
| New tab / rename tab | prefix `c` / prefix `r` |
| Resize mode | prefix `T` (Shift+t; `r` went to rename) |
| Copy mode (vi keys) | prefix `[`, then `v` to select, `y` to copy |
| Type a real backtick | press it twice |
| Every key binding | prefix `?` |

The prefix is the backtick, as it was in tmux.

## What came from tmux.conf

| tmux | Here |
|---|---|
| Backtick prefix, `\|` and `-` splits in the current directory | Same |
| `tmux-sessionizer` on prefix `f` | `herdr-sessionizer`: same picker, same `new:`, `uvnew:` and `uvtddnew:` prefixes |
| Catppuccin, status bar on top with the date | Catppuccin theme, tab bar on top with the same clock |
| tmux-resurrect and continuum | Persistent sessions, pane history kept, agent sessions resumed |
| vim-tmux-navigator (Ctrl+h/j/k/l) | [aimdevlee/herdr-nvim-nav](https://github.com/aimdevlee/herdr-nvim-nav), pinned to a commit I read |
| `<leader>r` and `<leader>ta` run in the pane below | Same keys; `nvim/lua/plugins/herdr-runner.lua` |
| Command menu on prefix `:` | Herdr's own help on prefix `?` |

New: a desktop notification and a sound when an agent finishes or needs me. Herdr hands the
notification to kitty (`delivery = "terminal"`), so clicking it brings kitty forward. With
`delivery = "system"` macOS files it under Script Editor and a click opens that instead.

## Ctrl+h/j/k/l

The keys move between Neovim splits and, at an edge, into the next Herdr pane. From a shell pane
they move between Herdr panes, so Ctrl+l no longer clears the screen there (`clear` does).

It is one plugin in two halves, both pinned to the same commit: the Neovim half in
`nvim/lua/plugins/herdr-nvim-nav.lua`, the Herdr half installed by `setup-herdr.sh`. The four
`ctrl+` bindings are in `herdr/config.toml`.

## tmux

Uninstalled, and its config is out of this repo. The last commit that had `tmux.conf`,
`tmux-sessionizer` and `setup-tmux.sh` is `e843342`.
