-- pacwiz for Neovim: ask questions, run code in a lab, and read pacwiz's reports, from the editor.
-- Installed by `pacwiz editor install nvim`; needs Neovim 0.10 or later (vim.system).
local M = {}

M.config = {
  cmd = "pacwiz", -- the program
  model = nil, -- e.g. "ollama:qwen3.5:4b"; nil uses pacwiz's own setting
  split = "vertical", -- "vertical", "horizontal" or "float"
}

local function args(extra)
  local a = { M.config.cmd }
  vim.list_extend(a, extra)
  if M.config.model then
    vim.list_extend(a, { "-m", M.config.model })
  end
  return a
end

-- a scratch buffer, reused, that shows text as markdown
local buf
local function show(title, text)
  if not (buf and vim.api.nvim_buf_is_valid(buf)) then
    buf = vim.api.nvim_create_buf(false, true)
    vim.bo[buf].filetype = "markdown"
    vim.bo[buf].bufhidden = "hide"
    pcall(vim.api.nvim_buf_set_name, buf, "pacwiz")
  end
  local lines = vim.split(("# %s\n\n%s"):format(title, text), "\n", { plain = true })
  vim.bo[buf].modifiable = true
  vim.api.nvim_buf_set_lines(buf, 0, -1, false, lines)
  vim.bo[buf].modifiable = false
  if vim.fn.bufwinid(buf) == -1 then
    local from = vim.api.nvim_get_current_win()
    if M.config.split == "float" then
      local w, h = math.floor(vim.o.columns * 0.7), math.floor(vim.o.lines * 0.7)
      vim.api.nvim_open_win(buf, true, { relative = "editor", width = w, height = h,
        row = math.floor((vim.o.lines - h) / 2), col = math.floor((vim.o.columns - w) / 2),
        border = "rounded", title = " pacwiz ", title_pos = "center" })
    else
      vim.cmd(M.config.split == "vertical" and "vsplit" or "split")
      vim.api.nvim_win_set_buf(0, buf)
      -- the answer is shown, the code keeps the cursor
      vim.api.nvim_set_current_win(from)
    end
  end
end

local function run(title, argv, parse)
  local cwd = vim.fn.expand("%:p:h")
  if cwd == "" or vim.fn.isdirectory(cwd) == 0 then
    cwd = vim.fn.getcwd()
  end
  vim.notify("pacwiz: " .. title .. " ...", vim.log.levels.INFO)
  vim.system(argv, { cwd = cwd, text = true }, function(o)
    vim.schedule(function()
      if o.code ~= 0 and (o.stdout or "") == "" then
        show(title, "pacwiz failed:\n\n```\n" .. (o.stderr or "") .. "\n```")
        return
      end
      show(title, parse and parse(o.stdout) or o.stdout)
    end)
  end)
end

-- the text the user selected (in visual mode), else nil
local function selection(opts)
  if not opts or opts.range == 0 then
    return nil
  end
  return table.concat(vim.api.nvim_buf_get_lines(0, opts.line1 - 1, opts.line2, false), "\n")
end

local function answer(stdout)
  local ok, j = pcall(vim.json.decode, stdout)
  if not ok or type(j) ~= "table" then
    return stdout
  end
  return ("%s\n\n---\n_lab %s · %s · %s steps · %.1f s_"):format(j.answer or "", j.lab or "?",
    j.model or "?", j.steps or 0, j.secs or 0)
end

--- Ask a question; with a selection, the selected text goes with it.
function M.ask(q, opts)
  local sel = selection(opts)
  if q == nil or q == "" then
    q = vim.fn.input("pacwiz: ")
    if q == "" then
      return
    end
  end
  local title = q:sub(1, 80)
  if sel then
    q = ("%s\n\n```%s\n%s\n```"):format(q, vim.bo.filetype, sel)
  end
  run(title, args({ "aye", "--json", "-q", q }), answer)
end

local langs = { r = "r", python = "python", javascript = "node", typescript = "typescript",
  rust = "rust", go = "go", ruby = "ruby", java = "java" }

--- Run the selection (or the buffer) in a new lab, in the sandbox, without a model.
function M.run(opts)
  local code = selection(opts) or table.concat(vim.api.nvim_buf_get_lines(0, 0, -1, false), "\n")
  local lang = langs[vim.bo.filetype] or "r"
  run("run " .. lang, { M.config.cmd, "call", "run", vim.json.encode({ lang = lang, code = code }) }, function(s)
    local ok, j = pcall(vim.json.decode, s)
    if not ok then
      return s
    end
    return ("```\n%s\n```\n\n_lab %s_"):format(j.text or "", j.lab or "?")
  end)
end

--- A pacwiz report: up, repos, license, name NAME, labs.
function M.report(a)
  local argv = { M.config.cmd }
  vim.list_extend(argv, vim.split(a, "%s+", { trimempty = true }))
  run("pacwiz " .. a, argv, function(s)
    return "```\n" .. s .. "\n```"
  end)
end

function M.setup(opts)
  M.config = vim.tbl_deep_extend("force", M.config, opts or {})
end

return M
