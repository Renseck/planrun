# integration-kit runtime A: hooks/lib/edit-streak.ps1. Edit it in rens-claude-marketplace (kit), not in a project.
# edit-streak, run by pre-edit.ps1: the same change made by Edit after Edit.
# Keys come from the project (Get-ProjectLineKeys in lib/project-pre-edit.ps1: "<old core><char 31><new core>" per
# changed line), so e.g. GetOrdersByCustomerId -> GetOrdersByClientId and the bare property share one key.
# The editStreak.minEdits-th Edit carrying a key -> deny once per key per session with the project's remedy
# (Format-ProjectEditRemedy); then allow.

# Keys of one edit: changed lines paired by position after dropping equal ends; unequal line counts give none.
# A key counts only when both cores are non-empty and the old core has a letter or digit
# (punctuation reshuffles and pure insertions/deletions are not something replace should do).
function Get-EditStreakKeys([string]$Old, [string]$New) {
    $o = @($Old.Replace("`r`n", "`n").Split("`n"))
    $n = @($New.Replace("`r`n", "`n").Split("`n"))
    $lo = 0
    while ($lo -lt $o.Count -and $lo -lt $n.Count -and $o[$lo] -ceq $n[$lo]) { $lo++ }
    $hi = 0
    while ($hi -lt $o.Count - $lo -and $hi -lt $n.Count - $lo -and $o[$o.Count - 1 - $hi] -ceq $n[$n.Count - 1 - $hi]) { $hi++ }
    $keys = New-Object System.Collections.Generic.List[string]
    if ($o.Count - $lo - $hi -ne $n.Count - $lo - $hi) { return ,$keys.ToArray() }
    for ($i = $lo; $i -lt $o.Count - $hi; $i++) {
        foreach ($k in (Get-ProjectLineKeys $o[$i] $n[$i])) {
            $parts = $k.Split([char]31)
            if (-not $parts[0].Trim() -or -not $parts[1].Trim() -or $parts[0] -notmatch '[A-Za-z0-9]') { continue }
            if (-not $keys.Contains($k)) { $keys.Add($k) }
        }
    }
    ,$keys.ToArray()
}

# Called for Edit/MultiEdit outside planGlobs. Counts this call's keys; denies when one reaches minEdits.
function Invoke-EditStreak($Payload, $Hints, $State, [string]$Session) {
    $cfg = $Hints.editStreak
    $edits = if ([string]$Payload.tool_name -eq 'MultiEdit') { @($Payload.tool_input.edits) } else { @($Payload.tool_input) }
    $keys = New-Object 'System.Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    foreach ($e in $edits) { foreach ($k in (Get-EditStreakKeys ([string]$e.old_string) ([string]$e.new_string))) { $null = $keys.Add($k) } }
    if ($keys.Count -eq 0) { return }

    # Ordinal counts: CustomerId -> ClientId and customerId -> clientId are separate streaks.
    $counts = New-Object 'System.Collections.Generic.Dictionary[string,int]' ([StringComparer]::Ordinal)
    foreach ($e in @($State.editKeys)) { if ($e.k) { $counts[[string]$e.k] = [int]$e.n } }
    $hits = New-Object System.Collections.Generic.List[string]
    $retry = $false
    foreach ($k in $keys) {
        $n = 1
        if ($counts.ContainsKey($k)) { $n = $counts[$k] + 1 }
        $counts[$k] = $n
        if ($n -lt $cfg.minEdits) { continue }
        if (@($State.editStreakDenied) -ccontains $k) { $retry = $true; continue }
        $hits.Add($k)
    }
    $State.editKeys = @(foreach ($k in $counts.Keys) { [ordered]@{ k = $k; n = $counts[$k] } })
    if ($hits.Count -eq 0) {
        Save-HookState $Session $State
        if ($retry) { Set-HookResult 'retry' 'edit-streak' }
        return
    }
    $State.editStreakDenied = @(@($State.editStreakDenied) + $hits)
    Save-HookState $Session $State

    $lines = @($cfg.message)
    foreach ($k in ($hits | Select-Object -First $cfg.maxKeys)) {
        $p = $k.Split([char]31)
        $lines += Format-ProjectEditRemedy $p[0] $p[1]
    }
    $lines += $cfg.retry
    Set-HookResult $null 'edit-streak'
    Write-HookDecision 'deny' ($lines -join "`n")
}
