-- :checkhealth pacwiz
local M = {}
function M.check()
  local h = vim.health
  h.start("pacwiz")
  if vim.fn.has("nvim-0.10") == 1 then
    h.ok("Neovim 0.10 or later")
  else
    h.error("needs Neovim 0.10 or later (vim.system)")
  end
  local cmd = require("pacwiz").config.cmd
  if vim.fn.executable(cmd) == 1 then
    local v = vim.system({ cmd, "version" }, { text = true }):wait()
    h.ok(("%s: %s"):format(cmd, vim.trim(v.stdout or "")))
  else
    h.error(cmd .. " is not on PATH", { "curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh" })
  end
end
return M
