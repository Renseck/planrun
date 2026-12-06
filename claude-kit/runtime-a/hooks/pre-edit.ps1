# integration-kit runtime A: hooks/pre-edit.ps1. Edit it in rens-claude-marketplace (kit), not in a project.
# PreToolUse Write|Edit|MultiEdit: plan-gate (planRules) and edit-streak (editStreak) in one process (contract/hook-io.md).
# Plan files (planGlobs) go to plan-gate only; other Edit/MultiEdit calls go to edit-streak; other Writes stop early.
# The analysis is the project's: lib/project-pre-edit.ps1 defines Get-ProjectPlanVerdict, Get-ProjectLineKeys and
# Format-ProjectEditRemedy (loaded only here, and only past the early exits).
. (Join-Path $PSScriptRoot 'lib/common.ps1')

Invoke-Hook {
    $payload = Read-HookInput
    if (-not $payload -or -not $payload.tool_input) { return }
    $path = [string]$payload.tool_input.file_path
    $session = [string]$payload.session_id
    if (-not $path -or -not $session) { return }   # without a session id, deny-once can't be kept: allow
    $tool = [string]$payload.tool_name

    $hints = Get-HookHints
    $norm = ConvertTo-HookPath $path
    $isPlan = $hints.planGate -and (Test-HookGlob $norm @($hints.planGate.globs))
    if (-not $isPlan -and ($tool -eq 'Write' -or -not $hints.editStreak)) { return }   # most Writes stop here

    . (Join-Path $PSScriptRoot 'lib/project-pre-edit.ps1')
    if ($isPlan) { . (Join-Path $PSScriptRoot 'lib/plan-gate.ps1') } else { . (Join-Path $PSScriptRoot 'lib/edit-streak.ps1') }
    # Parallel tool calls run their hooks in parallel: state read, decision and save happen under one lock.
    Invoke-HookSessionLocked $session {
        $state = Read-HookState $session
        if ($isPlan) { Invoke-PlanGate $payload $hints $state $session $norm }
        else { Invoke-EditStreak $payload $hints $state $session }
    }
}
