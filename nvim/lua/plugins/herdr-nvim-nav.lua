-- Ctrl+h/j/k/l across Neovim splits and the panes around them: Herdr, or tmux through vim-tmux-navigator.
-- Pinned to the commit that was read; the Herdr half is the plugin of the same name (setup-herdr.sh).
return {
  'aimdevlee/herdr-nvim-nav',
  commit = 'ec047fd6d8d0269d54a34e9405af28d8aad4c8f0',
  lazy = false,
  opts = {
    keymaps = { left = { '<C-h>' }, down = { '<C-j>' }, up = { '<C-k>' }, right = { '<C-l>' } },
  },
}
