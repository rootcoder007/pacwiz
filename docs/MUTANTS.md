# Mutation testing: what the tests do not pin down

`cargo mutants --shard N/16 -- --lib` runs weekly (`mutants.yml`) and by hand. A
**missed** mutant is a change the library tests did not notice, so it is behaviour
nobody checks. The workflow treats missed mutants as a report rather than a failure;
the red job is a separate question (see the note at the end).

Last full run: `50805425782`, main `9c8107f`, 21 Dec 2026. Shards 0 and 4 failed
before writing a report, so the tally below covers the 12 shards that finished:
**1,591 missed mutants**.

| file | missed | note |
| :--- | ---: | :--- |
| src/winbox.rs | 163 | Windows sandbox UI; needs a Windows runner to exercise |
| src/poly.rs | 114 | display and formatting |
| src/egress.rs | 109 | **security**: what leaves the machine |
| src/chat.rs | 107 | model chat loop |
| src/setup.rs | 105 | first-run prompt flow |
| src/vulns.rs | 97 | **security**: advisory matching |
| src/banner.rs | 95 | rendering |
| src/ollama.rs | 53 | provider plumbing |
| src/tools.rs | 48 | tool dispatch |
| src/sandbox.rs | 48 | **security**: the sandbox itself |
| src/connect.rs | 47 | upstream connections |
| src/skills.rs | 42 | |
| src/prov.rs | 39 | |
| src/licenses.rs | 39 | **security**: licence checks |
| src/gh.rs | 39 | |
| src/pkgs.rs | 37 | |
| src/sys.rs | 35 | |
| src/ctx.rs | 35 | |
| src/lab.rs | 31 | |
| src/config.rs | 31 | |
| src/export.rs | 25 | |
| src/names.rs | 24 | |
| src/mcpc.rs | 24 | |
| src/audit.rs | 24 | |
| src/llock.rs | 22 | **security**: Landlock rules |
| src/secrets.rs | 20 | **security**: key material |
| src/bridge.rs | 20 | |
| src/session.rs | 18 | |
| src/fmt.rs | 18 | |
| src/up.rs | 17 | |
| src/sast.rs | 15 | |
| src/review.rs | 14 | |
| src/db.rs | 12 | |
| src/tasks.rs | 9 | |
| src/editor.rs | 6 | |
| src/repos.rs | 5 | |
| src/mcp.rs | 3 | |
| src/guard.rs | 1 | **security**: base64 decoding |

## Order of work

1. The security files first: `guard.rs`, `llock.rs`, `secrets.rs`, `licenses.rs`,
   `sandbox.rs`, `vulns.rs`, `egress.rs` — 336 of the 1,591. A mutant that survives
   in the code that decides what may run, what may leave the machine, or which key
   is used is worth more than a hundred in a renderer.
2. Then the pure-logic files where a test is cheap: `names.rs`, `fmt.rs`, `config.rs`,
   `pkgs.rs`, `up.rs`, `repos.rs`, `mcp.rs`, `db.rs`.
3. Rendering and platform-specific UI last: `winbox.rs` (needs Windows),
   `poly.rs`, `banner.rs`, `chat.rs`, `setup.rs`. These are large because their
   output is interactive; some will stay missed on purpose, and saying which is part
   of closing this.

Each file gets its tests in the same commit as a line struck off this table, so the
table is the ledger: a file disappears from it when its mutants are killed or
declared out of scope with a reason.

## The red job is not about missed mutants

Shards 0 and 4 failed after about 2 h 30 m each (13:56 → 16:25 and 14:50 → 17:21) and
uploaded no report, while their siblings succeeded in the same window. The workflow's
own `|| true` means survivors cannot fail a shard, so the failure is elsewhere - the
log is sealed until the whole run finishes and will say. Two candidates worth checking
first: the 340-minute job limit against a shard that no longer fits in it, and the
19800-second inner timeout, which is *longer* than the job limit and so can never
fire first.
