# {{Name}}'s extension of the integration-kit runtime A hooks (claude-kit/contract/hook-io.md, Extension).
# Hand-written, project-owned; dot-sourced by lib/common.ps1 in every hook run: keep it small and cmdlet-free.
# $HookProject names the log (~/.{{name}}/claude-hooks.log), state folder, locks and env seams ({{NAME}}_HOOK_LOG, ...).
$HookProject = '{{name}}'

# Optional: extra SessionStart lines (at most one, e.g. "installed version differs from the plugin's").
function Get-ProjectSessionLines($Hints) { }

# Optional (kit 1.3.0): store the hook log line yourself instead of ~/.{{name}}/claude-hooks.log (contract Log).
# $Fields: ts, v, hook, event, tool, sid, rule, decision, arg, tu, ms, cwd, transcript. Throw on failure: the kit then
# writes its own line. Not called when {{NAME}}_HOOK_LOG is set.
# function Write-ProjectHookLog($Fields) { }
