<#
.SYNOPSIS
Installs planrun on Windows: the latest release, or a build of this clone (D83).

.DESCRIPTION
Without -FromSource: downloads the latest release's x86_64-pc-windows-msvc archive from GitHub
and puts planrun.exe in -InstallDir. With -FromSource: builds this clone with
`cargo install --locked` into the same directory. Either way -InstallDir is added to the user
PATH when it is missing, and `planrun update` keeps the install current.

One line, without a clone:
  irm https://raw.githubusercontent.com/Renseck/planrun/main/scripts/install.ps1 | iex

.PARAMETER FromSource
Build the clone this script is in, instead of downloading a release. Needs cargo.

.PARAMETER InstallDir
Where planrun.exe goes. Default: $env:LOCALAPPDATA\Programs\planrun\bin. With -FromSource its
name must be bin (cargo installs into <root>\bin).

.PARAMETER NoPath
Leave the user PATH as it is.

.PARAMETER NoClaude
Do not register planrun's Claude Code plugin. Without it, when `claude` is on PATH, the plugin is
registered after the binary (D109): from GitHub pinned to the installed release's tag, or for
-FromSource from a copy of this clone's plugin staged in $env:LOCALAPPDATA\planrun\claude-marketplace
(a folder marketplace is read live, so the clone itself would follow its checked-out branch).
#>
param(
    [switch]$FromSource,
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA 'Programs\planrun\bin'),
    [switch]$NoPath,
    [switch]$NoClaude
)

$ErrorActionPreference = 'Stop'
$repo = 'Renseck/planrun'
$target = 'x86_64-pc-windows-msvc'

function Install-FromSource {
    param([string]$Dir)
    if (-not $PSScriptRoot) {
        throw 'planrun: -FromSource builds a clone: git clone https://github.com/Renseck/planrun, then run scripts\install.ps1 -FromSource in it'
    }
    $root = Split-Path -Parent $PSScriptRoot
    if (-not (Test-Path (Join-Path $root 'crates\planrun-cli\Cargo.toml'))) {
        throw "planrun: $root is not a planrun clone"
    }
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        throw 'planrun: -FromSource needs cargo on PATH (https://rustup.rs)'
    }
    if ((Split-Path -Leaf $Dir) -ne 'bin') {
        throw "planrun: -FromSource needs an -InstallDir named bin (cargo installs into <root>\bin): $Dir"
    }
    $cargoRoot = Split-Path -Parent $Dir
    cargo install --path (Join-Path $root 'crates\planrun-cli') --locked --force --root $cargoRoot
    if ($LASTEXITCODE -ne 0) { throw "planrun: cargo install failed (exit code $LASTEXITCODE)" }
}

function Install-Release {
    param([string]$Dir)
    # Windows PowerShell 5.1 (the one-liner may run there) must be told to use TLS 1.2.
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
    $headers = @{ 'User-Agent' = 'planrun-install'; 'Accept' = 'application/vnd.github+json' }
    $release = Invoke-RestMethod -Headers $headers "https://api.github.com/repos/$repo/releases/latest"
    $script:ReleaseTag = $release.tag_name
    $name = "planrun-$($release.tag_name)-$target.zip"
    $asset = $release.assets | Where-Object name -eq $name
    if (-not $asset) { throw "planrun: release $($release.tag_name) has no $name" }
    $temp = Join-Path ([System.IO.Path]::GetTempPath()) "planrun-install-$PID"
    New-Item -ItemType Directory -Force $temp | Out-Null
    try {
        $zip = Join-Path $temp $name
        Invoke-WebRequest -Headers $headers -UseBasicParsing -Uri $asset.browser_download_url -OutFile $zip
        Expand-Archive -Path $zip -DestinationPath $temp -Force
        New-Item -ItemType Directory -Force $Dir | Out-Null
        Copy-Item (Join-Path $temp 'planrun.exe') (Join-Path $Dir 'planrun.exe') -Force
    } finally {
        Remove-Item -Recurse -Force $temp -ErrorAction SilentlyContinue
    }
}

function Add-ToUserPath {
    param([string]$Dir)
    # Read and write the registry value as it is: [Environment]::SetEnvironmentVariable would
    # expand the %VARIABLES% in the user PATH and store it as a plain string.
    $key = Get-Item 'HKCU:\Environment'
    $path = $key.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
    $entries = @($path -split ';' | Where-Object { $_ })
    if ($entries -contains $Dir) { return }
    Set-ItemProperty 'HKCU:\Environment' -Name Path -Value (($entries + $Dir) -join ';') -Type ExpandString
    # Setting and clearing a variable through .NET tells running programs that the environment
    # changed, so a terminal started from Explorer sees the new PATH.
    [Environment]::SetEnvironmentVariable('PLANRUN_INSTALL', '1', 'User')
    [Environment]::SetEnvironmentVariable('PLANRUN_INSTALL', $null, 'User')
    $env:Path = "$env:Path;$Dir"
    "added $Dir to the user PATH (new terminals see it)"
}

function Register-ClaudePlugin {
    param([string]$Exe)
    if (-not (Get-Command claude -ErrorAction SilentlyContinue)) { return }
    # This function's own scope: claude's stderr must not stop the install (Windows PowerShell 5.1
    # turns redirected native stderr into errors), and a plugin failure is only a warning.
    $ErrorActionPreference = 'Continue'
    # A different planrun first on PATH would answer the plugin's hooks; an old one blocks every
    # Write and Edit with its argument parser's exit code 2 (D109).
    $first = (Get-Command planrun -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1).Source
    if ($first -and ([System.IO.Path]::GetFullPath($first) -ne [System.IO.Path]::GetFullPath($Exe))) {
        Write-Warning "planrun: $first comes before $Exe on PATH; the Claude Code plugin runs that one"
    }
    if ($FromSource) {
        $root = Split-Path -Parent $PSScriptRoot
        $source = Join-Path $env:LOCALAPPDATA 'planrun\claude-marketplace'
        if (Test-Path $source) { Remove-Item -Recurse -Force $source }
        New-Item -ItemType Directory -Force (Join-Path $source '.claude-plugin') | Out-Null
        Copy-Item (Join-Path $root '.claude-plugin\marketplace.json') (Join-Path $source '.claude-plugin\marketplace.json')
        Copy-Item -Recurse (Join-Path $root 'claude-plugin') (Join-Path $source 'claude-plugin')
    } else {
        $source = "$repo#$($script:ReleaseTag)"
    }
    # `add` refuses another source for a name it knows: remove first (a no-op when absent).
    claude plugin marketplace remove planrun 2>$null | Out-Null
    claude plugin marketplace add $source
    if ($LASTEXITCODE -eq 0) { claude plugin install planrun@planrun }
    if ($LASTEXITCODE -ne 0) { Write-Warning "planrun: the Claude Code plugin was not registered; rerun the installer" }
}

$InstallDir = [System.IO.Path]::GetFullPath($InstallDir).TrimEnd('\')
if ($FromSource) { Install-FromSource $InstallDir } else { Install-Release $InstallDir }
if (-not $NoPath) { Add-ToUserPath $InstallDir }
$exe = Join-Path $InstallDir 'planrun.exe'
# The capability file beside the executable, which the hooks read (D108).
& $exe capabilities --write
# The plugin after the binary, never before (D109).
if (-not $NoClaude) { Register-ClaudePlugin $exe }
& $exe --version
