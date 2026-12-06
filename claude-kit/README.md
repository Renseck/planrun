# integration-kit

Format and contract for a project's Claude Code integration: each project ships its own plugin (skill + hooks + evals),
generated from its own repo. The kit is vendored into each project (no runtime dependency between projects) and
maintained in rens-claude-marketplace, at `plugins/integrate/skills/integrate/kit`. The `/integrate` skill uses it.

| Path | What |
|---|---|
| `kit.json` | name, version (semver) and the sha256 of every kit file (LF-normalised) |
| `contract/hook-io.md` | events, inputs, outputs, decisions, state, log format, budgets, runtime A extension |
| `contract/integration.md` | C1-C9 and how the audit checks them |
| `contract/runtime-b.md` | `<tool> claude hook <hook>` for projects that ship a CLI |
| `contract/evals.md`, `contract/drift-guards.md` | eval scenarios and judges; drift-guard families |
| `schema/` | JSON Schemas: rules.json, scenarios.json, claude-integration.json |
| `runtime-a/hooks/` | reference runtime A (pwsh 7 hooks), copied into the plugin by the project's generator |
| `tools/` | `Invoke-Kit.ps1` (audit, upgrade, vendor, scaffold, verify, manifest, eval, conformance), `kit.ps1`, `kit-build.ps1` (generators), `kit-conformance.ps1`, `kit-eval.ps1` (eval runner) |
| `templates/` | marketplace.json, plugin.json, rules.json, SKILL.md.template, scenarios.json, claude-integration.json, runtime A project files and generator, runtime B hooks.json |
| `conformance/` | language-neutral hook cases + fixture (runtime A, and runtime B through `Invoke-Kit.ps1 conformance -Exe`); `eval-vectors.json`, the eval judges' shared cases |

Tools need pwsh 7.4+ (Test-Json with JSON Schema 2020-12); `verify` and the hooks also run on older versions.

## In a project

- Vendored at `<repo>/claude-kit/` (the `kit` field of `claude-integration.json`), byte for byte. Never edit it there: change the kit in the marketplace, release it, upgrade.
- Vendor or upgrade: `pwsh -NoProfile -File <kit>/tools/Invoke-Kit.ps1 vendor -Project <repo>` (preview), then with `-Apply`; then the project's generator and its tests. `upgrade` shows what changed first.
- The project's drift guard runs `Invoke-Kit.ps1 verify -Path claude-kit` and `audit`, so a local edit fails its tests.

## Changing the kit (marketplace)

1. Edit the kit files.
2. Bump `version` (semver: a breaking change to hints.json, rules.json, the log or the extension functions is major) and add a CHANGELOG section.
3. `pwsh -NoProfile -File plugins/integrate/skills/integrate/kit/tools/Invoke-Kit.ps1 manifest -Version <x.y.z> -Write`.
4. `pwsh -NoProfile -File test/Test-Kit.ps1`; bump the integrate plugin's version.
