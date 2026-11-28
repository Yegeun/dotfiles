return {
    'nvim-telescope/telescope.nvim', tag = '0.1.8',
     dependencies = { 'nvim-lua/plenary.nvim' },
     config = function()
       require('telescope').setup({
         pickers = {
           find_files = {
             hidden = true,
             -- Everything git tracks or would track, dotfiles included, plus
             -- the .env files .gitignore hides. Never .git/ or node_modules/.
             find_command = {
               "sh", "-c",
               "{ rg --files --hidden -g '!.git/'; "
                 .. "rg --files --hidden --no-ignore -g '.env*' -g '!.git/' -g '!node_modules/'; } "
                 .. "| awk '!seen[$0]++'",
             },
           },
           grep_string = {
             additional_args = { "--hidden" },
           },
           live_grep = {
             additional_args = { "--hidden" },
           },
         },
       })
       
       local builtin = require('telescope.builtin')
       
       vim.keymap.set('n', '<C-p>', builtin.find_files, { desc = "Find files" })
       vim.keymap.set('n', '<leader>ff', function()
         builtin.find_files({ hidden = true })
       end, { desc = "Find all files, including dotfiles" })
       -- rg skips what .gitignore hides, but always searches a file it is
       -- handed by name: hand it the .env files git ignores, beside ".".
       local function ignored_env_files()
         local glob = " -g '.env*' -g '!.git/' -g '!node_modules/'"
         local seen = {}
         for _, f in ipairs(vim.fn.systemlist("rg --files --hidden" .. glob)) do seen[f] = true end
         local out = {}
         for _, f in ipairs(vim.fn.systemlist("rg --files --hidden --no-ignore" .. glob)) do
           if not seen[f] then out[#out + 1] = f end
         end
         return out
       end
       vim.keymap.set('n', '<leader>fg', function()
         local dirs = { "." }
         vim.list_extend(dirs, ignored_env_files())
         builtin.live_grep({ search_dirs = dirs })
       end, { desc = "Live grep, including dotfiles and .env files" })
     end
    }
