# Evals (integration-kit, C8)

The only end-to-end check that Claude behaves differently because of the plugin; the suites and drift guards check
the files. They also catch drift from outside the repo: Claude Code, the model, superpowers, the global CLAUDE.md.

## Scenarios

`scenarios.json` (`schema/scenarios.schema.json`): `defaults` (`allowedTools`, `permissionMode`, `maxTurns`,
`timeoutSeconds`, `sandbox?`, `allowPluginMcp?`, `env?`) and `scenarios[]` = `{id, name, prompt, files?, staged?,
allowedTools?, strictMcpConfig?, checks[]}`. Template:
`templates/scenarios.json`. At least: one executed (Claude runs the tool), one noise (an unrelated task), and one
planned (the plan uses the tool) when the project's plan rule names a command. A negative plan rule ("plans never call
X") has no planned scenario.

The fixture repo, fresh per run: `defaults.sandbox` (a repo-relative pwsh script, called with `-Path <dir> -Force
-Quiet`) or an empty folder; `git init` unless the script made a repo; `files` (sandbox path -> repo path) committed;
`staged` copied over them and `git add`ed. The baseline is the index tree after setup (`git write-tree`), so a staged
fixture is not a change.

## Judges (deterministic only)

| type | passes when |
|---|---|
| `command` | Bash/PowerShell `tool_use` commands in the stream matching `match`: count within `min`/`max` |
| `tool` | `tool_use` entries (any tool, MCP tools included) whose name matches `match` and, with `input`, whose input matches `input`: count within `min`/`max` |
| `result` | regex matches of `match` in the session's final result text: count within `min`/`max` (for "contains all of", anchor it: `(?s)\A(?=.*a)(?=.*b)` counts 1) |
| `hook` | lines of the run's hook log with `hook`, `decision` (and `rule`): count within `min`/`max` |
| `quiet` | no `context` or `deny` from any hook except those in `except`, each a hook (any rule) or `hook/rule` (`none`, `repeat`, `retry`, `dup` are silent) |
| `grep` | regex matches in sandbox files after the run: count within `min`/`max` |
| `changedFiles` | every file changed since the baseline commit (incl. untracked) matches an `allow` glob |
| `plan` | the newest plan file matching `glob`: contains `contains`, no diff block over `maxDiffBlockLines`, the project's plan verdict equals `collapsible` |

Denied calls: a `tool_use` whose id is in the result's `permission_denials` did not run; `command` and `tool` skip it.
Tool input: compact JSON of the call's input with every `\uXXXX` escape decoded (an escaped backslash before `u`
stays), so a regex never depends on the runner's shell (Windows PowerShell 5.1's ConvertTo-Json writes `'` `<` `>` `&`
as escapes). A call without input is the empty string. The input is re-serialised after parsing, so a runner whose JSON
parser converts date strings (pwsh 7 ConvertFrom-Json) may write a date argument differently: do not match on date
values.

Case: `command` and `tool` (`match` and `input`) match case-insensitively (PowerShell `-match`); `result` and `grep`
are case-sensitive (.NET Regex). Use `(?i)` / `(?-i)` to override.

Shared vectors: `conformance/eval-vectors.json` holds the decoder, judge and allow-list cases. Every runner that
implements the judges (the kit's, and a project's own until it moves to the kit's) runs all of them in its tests, so
two runners cannot drift apart unnoticed.

Global checks on every run: the session finished (`result` subtype success); the hook log holds this session only, with
the plugin version under test; exactly one session-start (two = the plugin is loaded twice); no hook errors.

## MCP

- `defaults.allowPluginMcp: true` (opt-in): when the plugin under test declares MCP servers, `ToolSearch` and one
  server-wide entry `mcp__plugin_<plugin>_<server>` per server (Claude Code accepts a server-wide entry under `-p`)
  join the default allowedTools. Not for a scenario with its own `allowedTools` (its list is complete) or with
  `strictMcpConfig`.
- Where the declaration is read: where Claude Code reads it. For a directory marketplace that is the plugin's source
  folder, live (a restart picks up a change; the cache only refreshes on a reinstall); otherwise the installed
  `installPath`. `.mcp.json`, else `mcpServers` in plugin.json (an object, or a file name).
- A scenario **needs MCP** when its own `allowedTools` names an `mcp__` entry. Without a declared server it is not
  run ("not run: needs MCP"); the others run.
- `strictMcpConfig: true`: the session gets `--strict-mcp-config`, which drops plugin servers (a scenario for machines
  without the server). Together with an `mcp__` entry in its own `allowedTools` it is refused: the runner stops
  (exit 2) and audit C8 fails.

## Runner requirements

- `claude -p --output-format stream-json --verbose --permission-mode <m> --allowedTools <a,b> --max-turns <n>` (the allowedTools of MCP above; `--strict-mcp-config` when set), the prompt on stdin (the list flags swallow a trailing prompt), `CLAUDECODE` and `CLAUDE_CODE_ENTRYPOINT` removed, a timeout.
- A fresh fixture repo per run (above), so changes are judged against the baseline.
- Per-run hook log and state via the env seams (`<ID>_HOOK_LOG`, `<ID>_HOOK_STATE_DIR`): eval sessions never reach the real log, stats or promotion.
- `defaults.env`: more per-session environment, `{{run}}` = the run folder (e.g. a tool's data or scratch folder, so evals never touch the real one). `CLAUDECODE` and `CLAUDE_CODE_ENTRYPOINT` are refused by the schema; the hook seams are set after it and win.
- The `plan` judge's `collapsible` asks runtime A's `Get-ProjectPlanVerdict`; a runtime B project leaves it out.
- The plugin under test is the installed one at the repo's version, or a `--plugin-dir` copy (it shadows an installed plugin of the same name, P5): never both.
- Pass rule: 3 consecutive passes per scenario for a phase or release acceptance; a failure ends that scenario's runs. Never per commit, never in CI. Keep `results.jsonl` (one line per judged run) and per-run folders (result, stream, hook log, sandbox diff).
- Don't weaken a check or reword a prompt to make a run pass, except for a harness defect or a prompt that made Claude ask instead of work: change it once and record why.

Runner: `Invoke-Kit.ps1 eval -Project <repo> [-Scenario <id>[,<id>]] [-Reps 3] [-Model <m>]` (`tools/kit-eval.ps1`), ported from DevReady's `devready claude eval`. It reads `claude-integration.json`: `name` for the env seams, the results folder `~/.<name>/claude-evals/` and the installed plugin `<name>@<name>`, which must be at the repo's plugin.json version (else nothing runs, exit 2); `evals` for the scenarios. Exit 0 when every scenario has `-Reps` consecutive passes; 1 when a scenario failed; else 2 when one was not run
(needs MCP). Each run's `result.json` records the allowedTools it got. The `plan` judge's `collapsible` asks the project's `Get-ProjectPlanVerdict` (runtime A).
