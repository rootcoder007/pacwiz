# pacwiz 0.1.0

The first release.

- **Ollama:** pacwiz offers to start it when it is not running, setup finds model folders (on external drives too) and lets you pick the folder, local or cloud, and the model.
- **Screen:** pacwiz opens on a clean screen; the input line is framed with a status bar under it; the opening panel names your MCP servers and skills; an expired Claude Code sign-in offers to sign in again.
- **First run:** the installer goes straight into `pacwiz setup`, which first offers to bring over what Claude Code, Codex, Hermes and others already know; choices are made with the arrow keys.
- pacwiz is licensed GPL-3.0-or-later; the benchmark results and data stay CC BY-SA 4.0.
- **Packages:** `pacwiz add` installs R, Python, Node (JavaScript and TypeScript), Rust, Go, Ruby and Java packages where each language keeps them. `pacwiz up` finds updates across 24 package managers and the git clones and GitHub installs no manager tracks.
- **Repositories:** `pacwiz repos` compares the copies of a repository (branches, worktrees, stashes, staged, changed and untracked files), says which one is current, and can stop a push from a copy that is behind.
- **Research questions:** with a model (Ollama, Ollama cloud, Anthropic, OpenAI, OpenRouter, any OpenAI-compatible server, or Claude Code), pacwiz answers by running code in a lab and keeps every step to replay. The model can also use the package manager in plain words.
- **Code in many languages:** the model runs R, Python, JavaScript, TypeScript (Node 22.6 and later run it directly), Rust, Go, Ruby and Java, each in a new process in the question's lab.
- **Sandbox:** model code runs in Seatbelt (macOS), bubblewrap (Linux) or an AppContainer (Windows, R included). It writes only to its lab, cannot read credentials, gets no secrets from the environment, and reaches only the sites you list, with keys swapped in for reading requests only.
- **Text from outside:** tool results are cleaned of hidden characters and checked for injected orders, for pacwiz's own model and for agents using it through MCP. Approvals ask about risky steps; `pacwiz audit` reports settings that leave openings and what was stopped.
- **Long questions:** the conversation is kept inside the model's context window by trimming old tool output and condensing, as Hermes and Claude Code do.
- **Other agents:** `pacwiz import` brings over memories, MCP servers (project servers included), keys and the model from Claude Code, Claude Desktop, Codex, Hermes, Cursor and OpenCode. `pacwiz serve` gives other agents pacwiz's tools over MCP.
- **Clients:** R, Python, TypeScript, Go, Java, C++ and Rust.
- **Licence:** Apache-2.0 OR BSD-3-Clause OR MIT (your choice of any); the benchmark results and data are CC BY-SA 4.0.
