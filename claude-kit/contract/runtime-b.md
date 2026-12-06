# Runtime B: the tool answers its own hooks (integration-kit)

For a project that ships a CLI binary (C9). Status: specification plus the language-neutral conformance cases
(`conformance/cases.json`), run against a runtime B by `Invoke-Kit.ps1 conformance -Exe`. The first consumer is
planrun (Rust, clap; its spec `docs/superpowers/specs/2026-12-06-planrun-claude-integration-design.md`).

## Commands

- hooks.json (`templates/runtime-b/hooks.json`) calls `<tool> claude hook <hook>` with `<hook>` one of `session-start`, `prompt-nudge`, `skill-nudge`, `pre-edit`, `command-rules`: the same names as runtime A's scripts, so the log's `hook` field means the same thing in both runtimes. Plain commands, no shell wrapper: the plugin works on Windows and Linux (Claude Code resolves the tool through `PATH`, verified on Windows with Claude Code 2.1.322).
- A runtime registers only the hooks it implements; `claude-integration.json` `conformance` lists them (below).
- `command-rules` may take a rule id argument when the project keeps runtime A's one-handler-per-`if` layout; without one it tries every rule for the tool, first match wins. `if` patterns are optional for runtime B: a native process is cheap.
- `<tool> claude context` prints the SessionStart lines (for people and for tests).

## Never a blocking exit

Claude Code treats a PreToolUse hook that exits 2 as a block: the tool call is refused with the hook's stderr
(verified with Claude Code 2.1.322: an older binary without `claude` answered `planrun claude hook pre-edit` with its
argument parser's exit 2, and the Write was refused). A hook command that cannot start does not block. So:

- `claude hook` exits 0 whatever happens, including an unknown hook name and arguments it doesn't know: a later plugin
  may pass a flag an older binary has never seen. Parse the hook path's arguments by hand (or as one raw list), never
  with a parser that rejects unknown arguments, including global flags before `claude`; ignore what you don't know.
- Errors and panics are caught at the top: one stderr line `<tool> hook: <message>`, decision `error`, no output.
- Install the binary before the plugin, and keep the plugin from running ahead of the binary (a marketplace pinned to
  the release tag, `owner/repo#v<version>`).

## Behaviour

Exactly `hook-io.md`: input, output, decisions, state, locks, log (path `~/.<tool>/claude-hooks.log`, same fields and order), env seams (`<TOOL>_HOOK_LOG`, `<TOOL>_HOOK_STATE_DIR`), fail-open, budgets. Runtime B has no `Write-ProjectHookLog`: a tool that wants its own log store writes it in its binary, with the same fields. Differences:

- Rules are compiled into the binary at build time from the repo's rules.json (schema `rules.schema.json`), so the plugin is version-locked to the binary: zero drift between what the hook knows and what the tool does.
- SessionStart lines come from the tool's own command tree (e.g. clap) plus its agent contract annotations, not from a docs parser.
- The plan verdict and edit keys are native functions; the extension functions of runtime A don't exist.
- plan-gate: the native verdict may also claim a path outside `planGlobs` by the target's content (planrun: an existing file whose first line is its generated-plan marker), and it may use the path and whether the file exists. Deny once per file per session, the key, `retry` and the log stay as `hook-io.md` says.
- Locks: an exclusively created lock file (create-new) with a timeout works on Windows and Linux without a dependency; a named mutex is fine too. A hook never waits more than 5 s for the session state and 500 ms for the log, then goes on without the lock.

## Conformance

`Invoke-Kit.ps1 conformance -Project <repo> -Exe <test build>[,<arg>...]` runs the cases the integration declares:
`claude-integration.json` `conformance` lists hooks and hook features (`session-start`, `prompt-nudge`, `skill-nudge`,
`pre-edit:plan-gate`, `pre-edit:edit-streak`, `command-rules:context`, `command-rules:deny`), and a case runs when its
`requires` are all listed and its `runtimes` (absent = both) include B. Without the list every case runs. The runtime
passes when every step it runs produces the expected stdout and log line. Each step runs as
`<exe...> claude hook <hook> [arg]` with:

- `<TOOL>_HOOK_LOG` and `<TOOL>_HOOK_STATE_DIR` in a temp folder (`<TOOL>` from `-Name`, else the declaration's `name`);
- `<TOOL>_HOOK_RULES`: the fixture rules (`conformance/fixture/rules.json`), which a test build reads instead of its
  compiled-in rules; `<TOOL>_HOOK_VERSION=9.9.9`, the version a test build reports. Release builds ignore both;
- `{{sid}}`, `{{tu}}`, `{{dir}}` filled in per case/step.

A test build also provides the fixture's names and lines: `fixcmd` and `othercmd` resolve to `fixcmd (safe): Fixture
hint.` and `othercmd (safe): Other hint.`; its SessionStart lines are the fixture's `contextLines`, `planRule`, the
resolved `contextHints`, then `Project line for 9.9.9.`; the plan verdict `FixtureLint` denies with `Verdict:
collapsible.` when the text contains `COLLAPSE`; for `pre-edit:edit-streak`, edit keys are the whole trimmed line and the
remedy is `- fix '<old>' -> '<new>'`; for `command-rules:deny`, `SedBulk` is runtime A's matcher (`sed -i` with an `s///` script over two or more files, a
glob, files from xargs or a for-loop variable; `runtime-a/hooks/lib/command-rules.ps1`).
