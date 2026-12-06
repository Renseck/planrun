# integration-kit runtime A: hooks/session-start.ps1. Edit it in rens-claude-marketplace (kit), not in a project.
# SessionStart: the generated lines from hints.json, plus what the project's Get-ProjectSessionLines adds (e.g. a
# version check). At most 12 lines in all (contract/hook-io.md); never imports the project's module (budget 500 ms).
. (Join-Path $PSScriptRoot 'lib/common.ps1')

Invoke-Hook {
    $null = Read-HookInput   # drain stdin; SessionStart needs nothing from the payload
    $hints = Get-HookHints
    $extra = @()
    if (Test-HookFunction 'Get-ProjectSessionLines') { $extra = @(Get-ProjectSessionLines $hints) }
    Write-HookContext 'SessionStart' (@($hints.sessionStart) + $extra)
}
