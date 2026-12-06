# integration-kit runtime A: hooks/lib/plan-gate.ps1. Edit it in rens-claude-marketplace (kit), not in a project.
# plan-gate, run by pre-edit.ps1 for paths that match planGlobs: lint a plan before it is written.
# The verdict is the project's (Get-ProjectPlanVerdict in lib/project-pre-edit.ps1): $null allows, a list of lines
# denies once per file per session with those lines between the rule's message and retry; then allow.

# The plan text as it will be after this tool call; $null when it can't be known (then the call is allowed).
function Get-PlanAfterTool([string]$Tool, $ToolInput, [string]$Path) {
    if ($Tool -eq 'Write') { return [string]$ToolInput.content }
    if (-not (Test-Path -LiteralPath $Path)) { return $null }
    $text = [System.IO.File]::ReadAllText($Path, $script:Utf8NoBom).Replace("`r`n", "`n")
    $edits = if ($Tool -eq 'MultiEdit') { @($ToolInput.edits) } else { @($ToolInput) }
    foreach ($e in $edits) {
        $old = ([string]$e.old_string).Replace("`r`n", "`n")
        $new = ([string]$e.new_string).Replace("`r`n", "`n")
        $at = $text.IndexOf($old, [StringComparison]::Ordinal)
        if (-not $old -or $at -lt 0) { return $null }   # the edit itself will fail
        if ($e.replace_all) { $text = $text.Replace($old, $new) }
        else { $text = $text.Substring(0, $at) + $new + $text.Substring($at + $old.Length) }
    }
    $text
}

# Writes the deny when the project's verdict says so.
function Invoke-PlanGate($Payload, $Hints, $State, [string]$Session, [string]$Norm) {
    $gate = $Hints.planGate
    $key = $Norm.ToLowerInvariant()
    if (@($State.planGateDenied) -contains $key) { Set-HookResult 'retry' $gate.rule; return }   # denied once already: allow

    $text = Get-PlanAfterTool ([string]$Payload.tool_name) $Payload.tool_input ([string]$Payload.tool_input.file_path)
    if (-not $text) { return }
    $verdict = @(Get-ProjectPlanVerdict $gate $text $Hints | Where-Object { $_ })
    if ($verdict.Count -eq 0) { return }

    $State.planGateDenied = @(@($State.planGateDenied) + $key)
    Save-HookState $Session $State

    Set-HookResult $null $gate.rule
    Write-HookDecision 'deny' ((@($gate.message) + $verdict + @($gate.retry)) -join "`n")
}
