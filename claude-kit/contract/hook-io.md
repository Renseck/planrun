# Hook I/O contract (integration-kit)

What every hook runtime does, whichever language implements it. Runtime A (`runtime-a/`, pwsh) is the reference;
runtime B (`runtime-b.md`) is a tool's own `claude hook` subcommand. `conformance/cases.json` checks both.
Facts marked (P0-P5) were verified on Claude Code 2.1.319-2.1.321 while building DevReady's integration.

## Events

| Hook | Event | Matcher | Reads | Emits | Lines | Budget (p50, isolated) |
|---|---|---|---|---|---|---|
| session-start | SessionStart | `startup\|resume\|clear\|compact` | nothing (drains stdin) | additionalContext | <= 12 (11 generated + 1 project) | 500 ms |
| prompt-nudge | UserPromptSubmit | none | `prompt` | additionalContext | <= 2 (`promptMaxLines`) | 500 ms |
| skill-nudge | PostToolUse | `Skill` | `tool_input.skill` | additionalContext | <= 8 | 500 ms |
| pre-edit | PreToolUse | `Write\|Edit\|MultiEdit` | `session_id`, `tool_name`, `tool_input` (`file_path`, `content`, `old_string`, `new_string`, `replace_all`, `edits`) | deny or nothing | reason | Write 500 ms, Edit 600 ms, deny 2 s |
| command-rules | PreToolUse | `Bash\|PowerShell` (+ one `if` per rule pattern) | `session_id`, `tool_name`, `tool_use_id`, `tool_input.command` | additionalContext, deny or nothing | rule message | 500 ms |

- Every payload carries `session_id`, `transcript_path`, `cwd`, `hook_event_name`; tool events add `tool_name`, `tool_input`, `tool_use_id`; PostToolUse adds `tool_response` (P0).
- Matchers are explicit tool lists, never `*`: every hooked tool call costs a process start (pwsh p50 about 0.3 s).
- Command rules: hooks.json has one handler per rule and `if` pattern (Claude Code permission-rule syntax), the rule id as argument. Commands Claude Code can't parse (`for` loops, heredocs) run every handler; handlers of one call run in parallel (P4, P5).
- Hooks never load the project's module or start its tool chain: they read generated `hooks/hints.json` (runtime A) or rules embedded in the binary (runtime B).

## Input

- stdin is the payload as UTF-8 bytes. Drop one BOM (a .NET Framework parent on a 65001 console prepends one). Empty or malformed input: do nothing, exit 0.
- Never set the console's input/output encoding: in a child process that changes the code page of the console it shares with its parent (P2).
- Windows paths arrive with backslashes: normalise `\` to `/` before glob matching; globs are case-insensitive, `**/` spans folders.

## Output

One JSON object on stdout as UTF-8 bytes, or nothing. Exit code always 0.

- Context: `{"hookSpecificOutput": {"hookEventName": "<event>", "additionalContext": "<lines joined by \n>"}}`. Works from SessionStart, UserPromptSubmit, PreToolUse (without a decision) and PostToolUse (P0, P4).
- Deny (PreToolUse only): `{"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "deny", "permissionDecisionReason": "<lines>"}}`. Claude sees the reason verbatim and retries (P3).
- Lines are plain ASCII, injected verbatim; no backticks in lines that go into plans.

## Decisions (deny once, remind once)

- Command rule, mode context: additionalContext the first time the rule matches in a session; later matches log `repeat` (two repeats = "the same correction twice": a promotion candidate). Mode deny: deny once per session with `commandRetry`, then allow and log `retry`. Without a session id: context only.
- Several handlers for one tool call: the first registers `<sid>.rule-<id>.once` atomically (create-new) with the tool_use_id; a handler of the same call logs `dup`, a later call `repeat`/`retry`.
- plan-gate: a path matching `planGlobs`; the project's verdict denies once per file per session (key: normalised, lower-case path), then `retry`. Write lints `content`; Edit/MultiEdit lint the file as it will be (read, CRLF to LF, edits applied in order); a missing file or `old_string` allows. Runtime B's native verdict may also claim a path outside `planGlobs` by its content, with the same once-per-file rule (`runtime-b.md`).
- edit-streak: per Edit (MultiEdit: its keys once), keys of changed lines (equal ends dropped, equal line counts only, both cores non-empty, old core with a letter or digit), counted per session across files, ordinal; the `minEdits`-th Edit carrying a key denies once per key, then `retry`. Write and plan files don't count.
- `ownCalls` regexes: the project's own calls are never nudged.

## State and locks

- Per-session state `<temp>/<id>-claude/<sid>.json` = `{planGateDenied [paths], editKeys [{k, n}], editStreakDenied [keys]}`, written only by pre-edit; `editKeys` is a list (JSON property names are case-insensitive in PowerShell). `.json`/`.once` files older than 7 days are pruned when a session writes its first state.
- pre-edit reads, decides and saves under a per-session lock (`Local\<id>-claude-state-<sid>`, 5 s, then run anyway): Claude Code runs the hooks of parallel tool calls at the same time, and unlocked runs lose updates on Windows (P5).

## Log

`~/.<id>/claude-hooks.log`, JSONL, one line per hook run, fields in this order:

`{"ts": "<UTC yyyy-MM-ddTHH:mm:ss.fffZ>", "v": "<plugin version>", "hook": "<hook name>", "event": "<hook_event_name>", "tool": <tool_name|null>, "sid": "<session_id>", "rule": <rule id|null>, "decision": "<decision>", "arg": <handler argument|null>, "tu": <tool_use_id|null>, "ms": <process start to write>}`

- decision is one of `none`, `context`, `deny`, `repeat`, `retry`, `dup`, `error`. `rule` is the matched rule, prompt keyword ids (comma-joined), the skill name, the plan rule id or `edit-streak`. `arg` is logged even without a match (it measures how often an `if` pattern starts a handler).
- Above 1 MB the file is copied to `.log.1` and emptied. Rotation and write run under a named lock (`Local\<id>-claude-hooks-log`, 500 ms): appends are not atomic on Windows (P4).
- Project log writer (1.3.0): if `project.ps1` defines `Write-ProjectHookLog($Fields)` and `<ID>_HOOK_LOG` is not set, `Write-HookLog` calls it instead of writing the file. `$Fields` is an ordered dictionary: `ts, v, hook, event, tool, sid, rule, decision, arg, tu, ms` as above, then `cwd` and `transcript` (the payload's `cwd` and `transcript_path`, null when absent). The kit then takes no lock and rotates nothing: the project owns storage, locking, retention and failure. If the function throws, the kit writes its own line to the file, as without the function, so a project store that fails loses nothing; a project whose writer reports failure by a return value must throw on it.
- Env seams: `<ID>_HOOK_LOG`, `<ID>_HOOK_STATE_DIR`, `<ID>_HOOK_HINTS` (`<ID>` = upper-case id, `-` as `_`). Hooks inherit the environment of `claude -p` (P5), so evals and probes redirect the log and state per run and never reach the real log.

## Fail-open

Any error becomes one stderr line (`<id> hook: <message>`), decision `error` in the log, no output, exit 0. That includes a project extension that fails to load (then `<id>` is `claude-kit`).

## Extension (runtime A)

The project adds two hand-written files next to the kit's `hooks/lib`:

- `project.ps1`, dot-sourced by every hook: `$HookProject = '<id>'` (lower-case; names the log, state, locks, env seams), optionally `Get-ProjectSessionLines($Hints)` (at most one extra SessionStart line, e.g. a version check) and optionally `Write-ProjectHookLog($Fields)` (the project stores the log line; Log).
- `project-pre-edit.ps1`, dot-sourced by pre-edit only, past its early exits:
  - `Get-ProjectPlanVerdict($Gate, [string]$Text, $Hints)`: nothing allows; lines deny (placed between the plan rule's message and retry);
  - `Get-ProjectLineKeys([string]$Old, [string]$New)`: keys of one changed line, `<old core><char 31><new core>`;
  - `Format-ProjectEditRemedy([string]$Old, [string]$New)`: one line naming the command that does the rest at once.

Everything else under `hooks/` is the kit's, copied by the project's generator behind a `# GENERATED` line.

## Budgets

Isolated per-hook timing (a fresh process per run): context hooks and command rules p50 <= 500 ms; pre-edit Write <= 500 ms, Edit <= 600 ms; a plan deny <= 2 s. DevReady (Windows, P5): 406-511 ms, plan deny 670 ms. Report numbers from real sessions next to the budget, not instead of it (several plugins' SessionStart hooks run at once).
