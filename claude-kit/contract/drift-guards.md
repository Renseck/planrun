# Drift guards (integration-kit)

A project's test suite, run like any other suite (not in the evals), that fails when a file the plugin depends on drifts.

| Family | Fails when |
|---|---|
| generated | the generator's check reports a stale file; plugin.json / hints.json version differs from the release version; a hooks.json script is missing; hook text isn't ASCII; SessionStart > 12, skill-nudge > 8, prompt-nudge > 2 lines |
| docs | a documented command doesn't parse the way the generator reads it; exported/published commands and documented ones differ (with named exceptions); an agent contract value is invalid |
| references | rules.json, hints.json or the skill's generated block name a command that isn't in the curated set, or with the wrong mode |
| PATH | an injected invocation can be hijacked by a program of the same name on PATH (DevReady: `replace` vs System32's replace.exe) |
| kit | the vendored kit doesn't match its `kit.json`; the plugin's runtime files differ from the vendored runtime; `claude-integration.json`, rules.json or the scenarios file don't validate; `Invoke-Kit.ps1 audit` reports a failure |

The docs and references families are project-specific (they follow the project's docs template); the generated, PATH
and kit families carry over. DevReady's implementation: `test/guards` (01 generated, 02 docs, 03 references, 04 PATH, 05 kit).
