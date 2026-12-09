-- pacwiz commands; the work is in lua/pacwiz/init.lua.
if vim.g.loaded_pacwiz then
  return
end
vim.g.loaded_pacwiz = true

local p = function()
  return require("pacwiz")
end
vim.api.nvim_create_user_command("Pacwiz", function(o)
  p().ask(o.args, o)
end, { nargs = "*", range = true, desc = "pacwiz: ask a question (with the selection)" })
vim.api.nvim_create_user_command("PacwizRun", function(o)
  p().run(o)
end, { range = true, desc = "pacwiz: run the selection or buffer in a sandboxed lab" })
for _, c in ipairs({ { "PacwizUp", "up" }, { "PacwizRepos", "repos" }, { "PacwizLicense", "license" },
  { "PacwizLabs", "labs" } }) do
  vim.api.nvim_create_user_command(c[1], function(o)
    p().report(c[2] .. " " .. o.args)
  end, { nargs = "*", desc = "pacwiz " .. c[2] })
end
vim.api.nvim_create_user_command("PacwizName", function(o)
  p().report("name " .. o.args)
end, { nargs = "+", desc = "pacwiz: is a name free in every registry?" })
