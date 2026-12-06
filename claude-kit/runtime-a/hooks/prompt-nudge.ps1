# integration-kit runtime A: hooks/prompt-nudge.ps1. Edit it in rens-claude-marketplace (kit), not in a project.
# UserPromptSubmit: keyword gate -> at most promptMaxLines (2) lines (contract/hook-io.md).
# Never imports the project's module (budget 500 ms). Patterns and lines come from hints.json.
. (Join-Path $PSScriptRoot 'lib/common.ps1')

Invoke-Hook {
    $payload = Read-HookInput
    $prompt = if ($payload) { [string]$payload.prompt } else { '' }
    if (-not $prompt) { return }

    $hints = Get-HookHints
    $lines = New-Object System.Collections.Generic.List[string]
    $ids = New-Object System.Collections.Generic.List[string]
    foreach ($entry in @($hints.prompt)) {
        if ($prompt -notmatch $entry.match) { continue }
        $ids.Add($entry.id)
        foreach ($line in @($entry.lines)) {
            if ($lines.Count -lt $hints.promptMaxLines -and -not $lines.Contains($line)) { $lines.Add($line) }
        }
    }
    if ($ids.Count) { Set-HookResult $null ($ids -join ',') }
    Write-HookContext 'UserPromptSubmit' $lines.ToArray()
}
