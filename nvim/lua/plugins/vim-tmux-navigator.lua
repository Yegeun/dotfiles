-- Loaded on demand: herdr-nvim-nav owns Ctrl+h/j/k/l and calls these commands under tmux.
return {
  'christoomey/vim-tmux-navigator',
  cmd = { "TmuxNavigateLeft", "TmuxNavigateDown", "TmuxNavigateUp", "TmuxNavigateRight" },
  init = function()
    vim.g.tmux_navigator_no_mappings = 1
  end,
}
