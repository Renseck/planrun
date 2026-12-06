<#
.SYNOPSIS
The fixture repository of planrun's Claude Code evals (kit contract/evals.md, defaults.sandbox): a copy of
tests/fixtures/greeter. The kit runner then runs git init, commits the scenario's files and judges the run
against that commit.
#>
param(
    [Parameter(Mandatory = $true)][string]$Path,
    [switch]$Force,
    [switch]$Quiet
)

$ErrorActionPreference = 'Stop'
$greeter = Join-Path $PSScriptRoot '../../fixtures/greeter'
if ((Test-Path -LiteralPath $Path) -and $Force) { Remove-Item -LiteralPath $Path -Recurse -Force }
New-Item -ItemType Directory -Force -Path $Path | Out-Null
Copy-Item -Path (Join-Path $greeter '*') -Destination $Path -Recurse -Force
Copy-Item -LiteralPath (Join-Path $greeter '.gitignore') -Destination $Path -Force
if (-not $Quiet) { "eval sandbox: $Path" }
