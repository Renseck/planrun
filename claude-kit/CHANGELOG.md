# integration-kit changelog

## 1.0.0 (2026-11-10)

Extracted from DevReady 1.16.0 (P6).

- Contract: hook I/O (events, decisions, state, log format with arg/tu, budgets, fail-open), C1-C9 with audit rules, runtime B, evals, drift guards.
- Schemas: rules.json (incl. skillNudge, planRules with one script rule, editStreak, ownCalls), scenarios.json, claude-integration.json.
- Runtime A: DevReady's pwsh hooks made generic through `hooks/lib/project.ps1` ($HookProject, Get-ProjectSessionLines) and `project-pre-edit.ps1` (plan verdict, edit keys, edit remedy).
- Tools: audit, upgrade, vendor, scaffold, verify, manifest; build library for generators; conformance runner.
- Templates for runtime A and B; conformance cases.

## 1.2.0 (2026-12-03)

Minor: 1.1.x scenarios files and declarations stay valid, with one tightening (denied calls, below). For DevReady's
MCP server (DevReady spec docs/superpowers/specs/2026-12-02-mcp-server-design.md, sections 3.7 and 11).

- Judge `tool`: optional `input`, a regex over the call's input as compact JSON with `\uXXXX` escapes decoded.
- Judge `result`: a regex over the session's final result text, count within min/max.
- `command` and `tool` skip calls Claude Code denied (`result.permission_denials`). A scenario that passed on a denied
  call now fails.
- Scenarios: `defaults.allowPluginMcp` (ToolSearch and the plugin's MCP servers join the default allowedTools when it
  declares any), a scenario's own `allowedTools` (an `mcp__` entry = needs MCP: not run without a server, exit 2) and
  `strictMcpConfig` (`--strict-mcp-config`). Both together with an `mcp__` entry: refused by the runner and audit C8.
- `quiet` `except` takes `hook/rule` as well as a hook name.
- `conformance/eval-vectors.json`: shared judge vectors; a project with its own runner runs them in its tests.
- Fix: a `staged` file of the committed size was often left unstaged (Copy-Item keeps the source mtime, so git's stat
  cache saw no change; 39 of 40 in a tight loop). The runner now takes staged paths out of the index before `git add`.
- Upgrade: nothing to change; to use MCP in evals, set `defaults.allowPluginMcp`.

## 1.3.0 (2026-12-04)

Minor: a project without the new function gets byte-identical log lines. For DevReady's timeline (DevReady spec
docs/superpowers/specs/2026-12-04-timeline-design.md, sections 3.3 and 7).

- Log: optional `Write-ProjectHookLog($Fields)` in `project.ps1`. When it is defined and `<ID>_HOOK_LOG` is unset, the
  kit passes it the line's fields plus `cwd` and `transcript` (from the payload) and writes no file, takes no lock and
  rotates nothing. When it throws, the kit writes its own line.
- Conformance: fixture `project-sink.ps1`; cases `project-log-writer`, `-throws`, `-override`; case flags `sink`,
  `sinkOverride`, step flag `sinkThrow`, expectations `kitLog` and `sinkLines`.
- Template: a commented `Write-ProjectHookLog` in `templates/runtime-a/project.ps1`.
- Upgrade: nothing to change. Runtime B is unaffected.

## 1.4.0 (2026-12-06)

Minor: runtime A projects and 1.3.x declarations and scenarios files stay valid. Runtime B fixes for its first consumer,
planrun (planrun spec docs/superpowers/specs/2026-12-06-planrun-claude-integration-design.md, section 3, K1-K6). No
plan-gate guard in the kit: planrun's guard lives in planrun's own plugin.

- Conformance, runtime B: `Invoke-KitConformance -Exe <exe>[,<arg>...] [-Name <id>]` and `Invoke-Kit.ps1 conformance`
  run each step as `<exe> claude hook <hook> [arg]` with `<ID>_HOOK_LOG`, `_STATE_DIR`, `_RULES` (the fixture rules)
  and `_VERSION=9.9.9`. Without `-Exe`, runtime A as before.
- Conformance, declared cases: each case has `requires` (`session-start`, `prompt-nudge`, `skill-nudge`,
  `pre-edit:plan-gate`, `pre-edit:edit-streak`, `command-rules:context`, `command-rules:deny`) and optional
  `runtimes`; `project-load-error` and the three sink cases are runtime A only. `claude-integration.json`
  `conformance` (optional) lists what an integration implements; only those cases run. New cases
  `pre-edit-empty-stdin`, `pre-edit-malformed-json`, `pre-edit-bom-stdin`: input and fail-open for a runtime without
  prompt-nudge.
- Audit C9: with a `conformance` list, every hook in hooks.json must be in it.
- Contract: `runtime-b.md` rewritten (first consumer planrun; never a blocking exit, since exit 2 blocks a PreToolUse
  call, Claude Code 2.1.322; unknown arguments ignored; the declared cases; the test build's seams and fixture
  lines; lock files); `hook-io.md` plan-gate: runtime B's verdict may claim a path outside `planGlobs` by its content;
  `rules.schema.json` `planRules` wording for runtime B.
- Evals: `defaults.env` (`{{run}}` = the run folder; `CLAUDECODE` and `CLAUDE_CODE_ENTRYPOINT` refused; the hook seams
  win). `plan.collapsible` documented as runtime A only.
- Upgrade: nothing to change for runtime A. A runtime B project declares `conformance` and runs
  `Invoke-Kit.ps1 conformance -Project . -Exe <test build>` in its tests.

## 1.1.1 (2026-11-17)

Fix: `defaults.allowedTools` in scenarios.json accepts MCP tool names (`mcp__<server>__<tool>`, with `_` and `-`).
1.1.0 allowed letters only, so a scenario could not allow the MCP tools it judges. Permission-rule syntax
(`Bash(git:*)`) is still refused.

## 1.1.0 (2026-11-17)

Additive: 1.0.0 scenarios files and declarations stay valid. For llm-node (MCP tools, no CLI).

- Judge `tool`: `tool_use` names matching a regex, count within min/max (MCP tools included).
- Scenarios: `staged` (a staged change on top of the committed fixture) and `defaults.sandbox` (a project script that builds the fixture repo). The `changedFiles` baseline is the index tree after setup.
- Audit C8: a positive scenario has a `command`, `plan` or `tool` check. A planned scenario is required only when the plan rule names a command.
- Runner moved into the kit: `Invoke-Kit.ps1 eval` (`tools/kit-eval.ps1`), ported from DevReady's `devready claude eval`, parameterised by `claude-integration.json`. `command` now honours `max`. Not ported: DevReady's plan-lint numbers, the eval report, `--plugin-dir`.
- Upgrade: nothing to change in a project; to use the kit runner, point the project's eval step at `Invoke-Kit.ps1 eval`.
