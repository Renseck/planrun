# integration-kit runtime A: hooks/command-rules.ps1. Edit it in rens-claude-marketplace (kit), not in a project.
# PreToolUse Bash|PowerShell (rules.json commandRules, contract C5): nudge when Claude hand-rolls what a project command does.
# hooks.json starts one handler per rule and "if" pattern (Claude Code skips the process when the pattern
# doesn't match), passing the rule id; without an id, every rule for the tool is tried (first match wins).
# Mode context: additionalContext once per rule per session, later matches are logged as repeats
# (promotion candidates). Mode deny: deny once, then allow.
param([string]$RuleId)
. (Join-Path $PSScriptRoot 'lib/common.ps1')

$script:HookResult.arg = $RuleId   # logged even when nothing matches: measures how often the if filter starts this handler
Invoke-Hook {
    $payload = Read-HookInput
    if (-not $payload -or -not $payload.tool_input) { return }
    $command = [string]$payload.tool_input.command
    if (-not $command) { return }
    $hints = Get-HookHints
    $tool = [string]$payload.tool_name
    $candidates = @($hints.commandRules | Where-Object { (-not $RuleId -or $_.id -eq $RuleId) -and @($_.tools) -contains $tool })
    if ($candidates.Count -eq 0) { return }

    . (Join-Path $PSScriptRoot 'lib/command-rules.ps1')
    $command = Remove-HookHeredocs $command
    if (Test-HookOwnCall $command @($hints.ownCalls)) { return }
    $rule = $null
    foreach ($c in $candidates) { if (Test-HookCommandRule $c $command) { $rule = $c; break } }
    if (-not $rule) { return }
    Set-HookResult $null $rule.id

    $eventName = [string]$payload.hook_event_name
    $deny = $rule.mode -eq 'deny' -and $eventName -eq 'PreToolUse'
    $session = [string]$payload.session_id
    if ($session) {
        $once = Register-HookOnce $session "rule-$($rule.id)" ([string]$payload.tool_use_id)
        if ($once -eq 'same-call') { Set-HookResult 'dup' $null; return }
        if ($once -eq 'again') { Set-HookResult $(if ($deny) { 'retry' } else { 'repeat' }) $null; return }
    } elseif ($deny) {
        $deny = $false   # deny-once needs state: without a session id, only remind
    }
    if ($deny) { Write-HookDecision 'deny' ((@($rule.lines) + $hints.commandRetry) -join "`n") }
    else { Write-HookContext $eventName @($rule.lines) }
}
