# integration-kit: tools/Invoke-Kit.ps1. Edit it in rens-claude-marketplace (kit), not in a project.
# Command-line entry for the /integrate skill and for people (pwsh 7.4+; verify also runs on Windows PowerShell 5.1):
#   Invoke-Kit.ps1 audit    -Project <repo> [-Run] [-Json]   C1-C9 report (contract/integration.md); exit 1 on a fail
#   Invoke-Kit.ps1 upgrade  -Project <repo> [-Json]          compare the project's vendored kit with this kit
#   Invoke-Kit.ps1 vendor   -Project <repo> [-Apply]         copy this kit into the project (preview without -Apply)
#   Invoke-Kit.ps1 scaffold -Project <repo> -Name <id> -Runtime A|B [-Display <name>] [-Owner <name>] [-Apply]
#                                                            template files for a new integration; never overwrites
#   Invoke-Kit.ps1 verify   [-Path <kit folder>]             a kit folder matches its kit.json; exit 1 otherwise
#   Invoke-Kit.ps1 manifest [-Version x.y.z] [-Write]        (marketplace only) recompute this kit's kit.json
#   Invoke-Kit.ps1 eval     -Project <repo> [-Scenario <id>[,<id>]] [-Reps 3] [-Model <m>]
#                                                            headless evals (contract/evals.md); exit 0 pass, 1 fail, 2 not run
#   Invoke-Kit.ps1 conformance [-Project <repo>] [-Exe <exe>[,<arg>...]] [-Name <id>] [-Filter <case>]
#                                                            conformance/cases.json against runtime A, or with -Exe against
#                                                            runtime B; -Project: the cases its conformance list declares
param(
    [Parameter(Mandatory = $true, Position = 0)][ValidateSet('audit', 'upgrade', 'vendor', 'scaffold', 'verify', 'manifest', 'eval', 'conformance')][string]$Command,
    [string]$Project = '.', [string]$Path, [string]$Version, [string]$Name, [string]$Display, [string]$Owner = 'TODO', [string]$Runtime = 'A',
    [string[]]$Scenario, [int]$Reps = 3, [string]$Model, [string[]]$Exe, [string]$Filter = '*',
    [switch]$Run, [switch]$Json, [switch]$Apply, [switch]$Write
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'kit.ps1')
$kitRoot = Split-Path $PSScriptRoot -Parent

function Get-ProjectKitDir([string]$Repo) {
    $decl = Read-KitJsonFile (Join-Path $Repo 'claude-integration.json')
    $rel = if ($decl -and $decl.kit) { [string]$decl.kit } else { 'claude-kit' }
    Join-Path $Repo $rel
}

switch ($Command) {
    'audit' {
        $r = Invoke-KitAudit -Project $Project -Run:$Run
        if ($Json) { $r | ConvertTo-Json -Depth 4 } else { Format-KitAudit $r | ForEach-Object { Write-Output $_ } }
        exit [int](@($r | Where-Object Status -eq 'fail').Count -gt 0)
    }
    'upgrade' {
        $c = Compare-KitVendor (Get-ProjectKitDir (Resolve-Path -LiteralPath $Project).Path) $kitRoot
        if ($Json) { $c | ConvertTo-Json -Depth 4; exit 0 }
        "Vendored integration-kit v$($c.Vendored), this kit v$($c.Kit): $($c.Status)"
        foreach ($x in $c.LocalChanges) { "  locally $($x.Status): $($x.Path)" }
        foreach ($x in $c.Changed) { "  changed: $x" }
        foreach ($x in $c.Added) { "  added:   $x" }
        foreach ($x in $c.Removed) { "  removed: $x" }
        if ($c.Notes) { ''; $c.Notes }
        exit 0
    }
    'vendor' {
        $repo = (Resolve-Path -LiteralPath $Project).Path
        $to = Get-ProjectKitDir $repo
        $c = if (Test-Path -LiteralPath (Join-Path $to 'kit.json')) { Compare-KitVendor $to $kitRoot } else { $null }
        if ($c -and $c.Status -eq 'modified') { Write-Error "The vendored kit in $to has local changes ($(($c.LocalChanges | ForEach-Object { "$($_.Path) $($_.Status)" }) -join ', ')). Move them into the kit first; vendoring would discard them." }
        if (-not $Apply) { "Would copy integration-kit v$(([string](Read-KitManifest $kitRoot).version)) from $kitRoot to $to$(if ($c) { " (now v$($c.Vendored), $($c.Status))" }). Rerun with -Apply."; exit 0 }
        Sync-KitVendor $kitRoot $to
        "Vendored integration-kit v$(([string](Read-KitManifest $to).version)) into $to. Next: the project's generator, then its tests."
        exit 0
    }
    'scaffold' {
        $files = @(Get-KitScaffold -Project (Resolve-Path -LiteralPath $Project).Path -Name $Name -Display $Display -Owner $Owner -Runtime $Runtime)
        foreach ($f in $files) {
            if ($f.Exists) { "exists, kept: $($f.Target)"; continue }
            if (-not $Apply) { "would write:  $($f.Target)"; continue }
            New-Item -ItemType Directory -Force -Path (Split-Path $f.Path -Parent) | Out-Null
            [System.IO.File]::WriteAllText($f.Path, $f.Text, $script:KitUtf8)
            "wrote:        $($f.Target)"
        }
        if (-not $Apply) { 'Rerun with -Apply to write them. Then: Invoke-Kit.ps1 vendor -Apply, fill the TODOs, run the generator.' }
        exit 0
    }
    'verify' {
        $root = if ($Path) { $Path } else { $kitRoot }
        $bad = @(Test-KitVendor $root)
        if ($bad.Count) { $bad | ForEach-Object { "$($_.Status): $($_.Path)" }; exit 1 }
        "integration-kit v$((Read-KitManifest $root).version): $(@(Get-KitFileList $root).Count) files match kit.json"
        exit 0
    }
    'manifest' {
        $v = if ($Version) { $Version } else { [string](Read-KitManifest $kitRoot).version }
        $text = New-KitManifestText $kitRoot $v
        if ($Write) { [System.IO.File]::WriteAllText((Join-Path $kitRoot 'kit.json'), $text, $script:KitUtf8); "kit.json: v$v, $(@(Get-KitFileList $kitRoot).Count) files" } else { $text }
        exit 0
    }
    'eval' {
        . (Join-Path $PSScriptRoot 'kit-eval.ps1')
        $r = Invoke-KitEval -Project $Project -Scenario $Scenario -Reps $Reps -Model $Model
        exit $r.Code
    }
    'conformance' {
        . (Join-Path $PSScriptRoot 'kit-conformance.ps1')
        $decl = if ($PSBoundParameters.ContainsKey('Project')) { Read-KitJsonFile (Join-Path (Resolve-Path -LiteralPath $Project).Path 'claude-integration.json') }
        $id = if ($Name) { $Name } elseif ($decl) { [string]$decl.name } else { 'kitfixture' }
        $implements = if ($decl -and $decl.conformance) { [string[]]@($decl.conformance) } else { $null }
        # pwsh -File passes '-Exe a,b' as one string: split it (an executable path with a comma is not supported).
        $argv = if ($Exe) { [string[]]@($Exe | ForEach-Object { $_ -split ',' } | Where-Object { $_ }) } else { $null }
        $r = @(Invoke-KitConformance -Exe $argv -Name $id -Implements $implements -Filter $Filter)
        foreach ($x in $r) { if ($x.Pass) { "ok   $($x.Case) step $($x.Step)" } else { "FAIL $($x.Case) step $($x.Step): $($x.Detail)" } }
        $fail = @($r | Where-Object { -not $_.Pass }).Count
        "runtime $(if ($Exe) { 'B' } else { 'A' }), $(if ($implements) { "declared: $($implements -join ', ')" } else { 'all cases' }): $(@($r | Select-Object -ExpandProperty Case -Unique).Count) cases, $($r.Count - $fail) steps passed, $fail failed"
        exit [int]($fail -gt 0 -or $r.Count -eq 0)
    }
}
