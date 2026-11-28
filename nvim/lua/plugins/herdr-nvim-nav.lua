-- Ctrl+h/j/k/l across Neovim splits and the Herdr panes around them.
-- Pinned to the commit that was read; the Herdr half is the plugin of the same name, installed by setup-herdr.sh at the same commit.
return {
  'aimdevlee/herdr-nvim-nav',
  commit = 'ec047fd6d8d0269d54a34e9405af28d8aad4c8f0',
  lazy = false,
  opts = {
    keymaps = { left = { '<C-h>' }, down = { '<C-j>' }, up = { '<C-k>' }, right = { '<C-l>' } },
  },
}
