# Integration contract C1-C9 (integration-kit)

Every project that integrates with Claude Code ships its own plugin, generated from its own repo, and declares it in
`claude-integration.json` (`schema/integration.schema.json`). `tools/Invoke-Kit.ps1 audit -Project <repo> [-Run]`
checks the deterministic part; the `/integrate audit` skill adds a line of judgement where a check says "confirm".

| Id | Requirement | Audit (deterministic) |
|---|---|---|
| C0 | `claude-integration.json` at the repo root | exists, valid against the schema (pwsh 7.4+) |
| K | The vendored kit is unmodified | every file matches the vendored `kit.json`; at the kit's own version, the same files as this kit; older: `/integrate upgrade` |
| C1 | `.claude-plugin/marketplace.json` at the root + the plugin folder with a skill (hooks optional) | marketplace name = plugin name = `name`, exactly one plugin with source `./<plugin>`; `plugin.json` name; every `skills/*/SKILL.md` has name and description |
| C2 | plugin.json version == the project's release version | `version.pattern`'s first group in `version.file` equals plugin.json `version` |
| C3 | Injected text derives from the project's own docs/metadata | `generator.check` exits 0 (with `-Run`); runtime A: hints.json and hooks.json carry a generated marker; SessionStart <= 11 + 1 lines |
| C4 | Agent contract per command (safe / dry-run-only / interactive) next to its docs, and nothing prompts when `CLAUDECODE` is set | `agentContract` and `nonInteractive` patterns match in their files |
| C5 | Anti-pattern rules from evidence: a committed extract of real transcripts; default mode context | every `commandRules` id has an occurrence in `ruleEvidence`; runtime A replays every fixture through the kit's matcher and gets its `expect`; deny-mode rules are listed (promotion needs the same correction twice: confirm) |
| C6 | Plan rules: how the tool appears in plans the user executes | rules.json `planRule`; plan-gate rule and globs listed |
| C7 | An installer/setup step registers the plugin when `claude` is present | `installer.pattern` matches in its files |
| C8 | >= 3 headless evals (positive, executed, noise), judged deterministically | the scenarios file is valid (the schema allows only deterministic judges); >= 3 scenarios, >= 1 with a `quiet` check, >= 2 with a `command`, `plan` or `tool` check; no scenario with `strictMcpConfig` and an `mcp__` entry in its own `allowedTools` |
| C9 | Hook runtime: the CLI itself (B) when the project ships a binary, else the kit's reference scripts (A) | every hooks.json command has the runtime's form; runtime A: every hook file equals the vendored runtime (minus its GENERATED line) and `hooks/lib/project.ps1` exists; with a `conformance` list, every registered hook is in it (`<hook>` or `<hook>:<feature>`); the runtime choice itself: confirm. The declared cases run in the project's tests (`Invoke-Kit.ps1 conformance`), not in the audit |

Also part of the contract, not machine-checked:

- Each project is its own marketplace. Its plugin is never listed again in rens-claude-marketplace: a second install fires every hook twice.
- New rules start as mode context; promotion to deny is manual, after the same correction happened twice (the hook log's `repeat` lines).
- Budgets: <= 12 injected lines at session start per integration; hooks within `hook-io.md`'s budgets.

Exit code of `audit`: 1 when any check fails; `skip` (C3 without `-Run`, schema checks below pwsh 7.4) is not a failure.
