# integration-kit runtime A: hooks/skill-nudge.ps1. Edit it in rens-claude-marketplace (kit), not in a project.
# PostToolUse Skill: when a planning skill starts, remind Claude of the plan rules (contract/hook-io.md).
# At most 8 lines from hints.json; never imports the project's module (budget 500 ms).
. (Join-Path $PSScriptRoot 'lib/common.ps1')

Invoke-Hook {
    $payload = Read-HookInput
    if (-not $payload -or -not $payload.tool_input) { return }
    $skill = [string]$payload.tool_input.skill
    if (-not $skill) { return }
    $hints = Get-HookHints
    if (@($hints.skillNudge.skills) -notcontains $skill) { return }
    Set-HookResult $null $skill
    Write-HookContext 'PostToolUse' @($hints.skillNudge.lines)
}
