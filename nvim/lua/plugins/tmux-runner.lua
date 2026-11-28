-- Custom tmux runner for Python and Rust

-- Cache for project roots per buffer
local project_root_cache = {}

-- Helper function to find project root (with caching)
local function find_project_root()
  local bufnr = vim.api.nvim_get_current_buf()

  -- Return cached value if it exists
  if project_root_cache[bufnr] then
    return project_root_cache[bufnr]
  end

  local markers = {
    'pyproject.toml',  -- Python
    'Cargo.toml',      -- Rust
    'go.mod',          -- Go
    'package.json',    -- JS/TS
    'Gemfile',         -- Ruby
    '.git',            -- Generic
  }

  local current_dir = vim.fn.expand('%:p:h')

  -- Search upwards for project markers
  while current_dir ~= '/' do
    for _, marker in ipairs(markers) do
      if vim.fn.filereadable(current_dir .. '/' .. marker) == 1 or
         vim.fn.isdirectory(current_dir .. '/' .. marker) == 1 then
        -- Cache the result
        project_root_cache[bufnr] = current_dir
        return current_dir
      end
    end
    -- Move up one directory
    current_dir = vim.fn.fnamemodify(current_dir, ':h')
  end

  -- If no marker found, return current file's directory
  local fallback = vim.fn.expand('%:p:h')
  project_root_cache[bufnr] = fallback
  return fallback
end

-- Clear cache when buffer is deleted
vim.api.nvim_create_autocmd("BufDelete", {
  callback = function(ev)
    project_root_cache[ev.buf] = nil
  end,
})

-- Run a command in the pane below this one, making that pane first if there is none.
-- Herdr when Neovim is inside it, tmux otherwise.
local function send_to_pane_below(cmd, dir)
  if os.getenv("HERDR_PANE_ID") then
    local herdr = os.getenv("HERDR_BIN_PATH") or "herdr"
    local function call(args)
      local ok, reply = pcall(vim.json.decode, vim.fn.system(vim.list_extend({ herdr, "pane" }, args)))
      return ok and reply.result or nil
    end
    local found = call({ "neighbor", "--current", "--direction", "down" })
    local below = found and found.neighbor and found.neighbor.neighbor_pane_id
    if not below then
      local made = call({ "split", "--current", "--direction", "down", "--cwd", dir })
      below = made and made.pane and made.pane.pane_id
    end
    if not below then
      vim.notify("Herdr gave no pane to run in", vim.log.levels.ERROR)
      return
    end
    vim.fn.system({ herdr, "pane", "run", below, cmd })
    return
  end

  if not os.getenv("TMUX") then
    vim.notify("Not in a Herdr or tmux session!", vim.log.levels.ERROR)
    return
  end
  if tonumber(vim.fn.system("tmux list-panes | wc -l")) == 1 then
    vim.fn.system(string.format("tmux split-window -v -c '%s'", dir))
  end
  vim.fn.system(string.format("tmux send-keys -t {down-of} '%s' Enter", cmd))
end

-- Function to run current file in adjacent tmux pane
local function run_in_tmux()
  -- Save the file first before running
  vim.cmd('write')

  local filetype = vim.bo.filetype
  local filename = vim.fn.expand('%:p') -- Full path to file
  local file_dir = vim.fn.expand('%:p:h') -- Directory of the file

  -- Map filetypes to run commands
  local runners = {
    python = string.format('cd "%s" && uv run "%s"', file_dir, filename),
    rust = string.format('cd "%s" && cargo run', file_dir),
  }

  local cmd = runners[filetype]

  -- Check if filetype is supported
  if not cmd then
    vim.notify("No runner configured for filetype: " .. filetype, vim.log.levels.WARN)
    return
  end

  -- Confirm we recognized the filetype
  vim.notify("Detected " .. filetype .. " file, running...", vim.log.levels.INFO)

  send_to_pane_below(cmd, file_dir)
end

-- Function to run tests in adjacent tmux pane
local function run_tests_in_tmux()
  -- Save the file first before running
  vim.cmd('write')

  local filetype = vim.bo.filetype
  local project_root = find_project_root()

  -- Map filetypes to test commands
  local test_runners = {
    python = string.format('cd "%s" && uv run pytest', project_root),
    ruby = string.format('cd "%s" && rspec', project_root),
    go = string.format('cd "%s" && go test ./...', project_root),
    rust = string.format('cd "%s" && cargo test', project_root),
    javascript = string.format('cd "%s" && npm test', project_root),
    typescript = string.format('cd "%s" && npm test', project_root),
    javascriptreact = string.format('cd "%s" && npm test', project_root),
    typescriptreact = string.format('cd "%s" && npm test', project_root),
  }

  local cmd = test_runners[filetype]

  -- Check if filetype is supported
  if not cmd then
    vim.notify("No test runner configured for filetype: " .. filetype, vim.log.levels.WARN)
    return
  end

  -- Confirm we recognized the filetype
  vim.notify("Running " .. filetype .. " tests...", vim.log.levels.INFO)

  send_to_pane_below(cmd, project_root)
end

-- Keybindings
vim.keymap.set('n', '<leader>r', run_in_tmux, {
  desc = 'Run file in the pane below (Python with uv, Rust with cargo)',
  silent = true
})

vim.keymap.set('n', '<leader>ta', run_tests_in_tmux, {
  desc = 'Run tests in the pane below',
  silent = true
})

-- Return empty table so Lazy.nvim doesn't complain
return {}
