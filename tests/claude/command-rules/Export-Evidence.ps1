<#
.SYNOPSIS
The evidence for planrun's command rules (kit contract C5; spec 2026-12-06 section 9): every Bash and
PowerShell command in Claude Code's transcripts that a rule matches, and the fixed sample that labels.json labels.

.DESCRIPTION
Reads ~/.claude/projects/*/*.jsonl and the commandRules of claude-plugin/rules.json. A command matches a rule
when, with heredoc bodies removed, every `match` regex matches and no `unless` regex does (ignoring case, as the
hooks do). Each hit's id is the first 12 hex digits of SHA-256("<transcript file name>:<line index>:<tool_use id>").
The sample of a rule is its 40 hits with the lowest ids (all of them when there are fewer): ids are hashes, so
that is a fixed pseudo-random draw that does not depend on a random generator.

Writes the hits, with their commands, to tests/corpus/local/claude-evidence.json: git-ignored, because the
commands are private (CLAUDE.md hard rule 10). Prints per rule the hits, the sample, the labelled share of the
sample and its precision (hit labels over labelled rows). A rule ships at a precision of 0.80 or more.

.PARAMETER Projects
The transcripts folder. Default: ~/.claude/projects.
#>
param([string]$Projects = (Join-Path $HOME '.claude/projects'))

$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path (Split-Path $PSScriptRoot -Parent) -Parent) -Parent
$rules = @((Get-Content -Raw (Join-Path $root 'claude-plugin/rules.json') | ConvertFrom-Json).commandRules)
$labels = Get-Content -Raw (Join-Path $PSScriptRoot 'labels.json') | ConvertFrom-Json
$sha = [System.Security.Cryptography.SHA256]::Create()

function Remove-Heredocs([string]$Command) {
    $out = New-Object System.Collections.Generic.List[string]
    $end = $null
    foreach ($line in $Command.Replace("`r`n", "`n").Split("`n")) {
        if ($end) { if ($line.Trim() -ceq $end) { $end = $null }; continue }
        $m = [regex]::Match($line, "<<-?\s*(['""]?)([A-Za-z_][A-Za-z0-9_]*)\1")
        if ($m.Success) { $end = $m.Groups[2].Value }
        $out.Add($line)
    }
    $out -join "`n"
}

function Test-Rule($Rule, [string]$Command) {
    $c = Remove-Heredocs $Command
    foreach ($rx in @($Rule.match)) { if ($c -notmatch $rx) { return $false } }
    foreach ($rx in @($Rule.unless)) { if ($rx -and $c -match $rx) { return $false } }
    $true
}

$hits = [ordered]@{}
foreach ($r in $rules) { $hits[$r.id] = New-Object System.Collections.Generic.List[object] }
foreach ($file in Get-ChildItem -Path (Join-Path $Projects '*/*.jsonl') -File | Sort-Object FullName) {
    $n = -1
    foreach ($line in [System.IO.File]::ReadLines($file.FullName)) {
        $n++
        if (-not $line.Contains('"tool_use"')) { continue }
        try { $o = $line | ConvertFrom-Json -Depth 64 } catch { continue }
        foreach ($b in @($o.message.content)) {
            if ($b.type -ne 'tool_use' -or $b.name -notin 'Bash', 'PowerShell') { continue }
            $cmd = [string]$b.input.command
            foreach ($r in $rules) {
                if (-not (Test-Rule $r $cmd)) { continue }
                $bytes = [Text.Encoding]::UTF8.GetBytes("$($file.Name):$($n):$($b.id)")
                $id = (-join ($sha.ComputeHash($bytes) | ForEach-Object { $_.ToString('x2') })).Substring(0, 12)
                $hits[$r.id].Add([ordered]@{ id = $id; project = $file.Directory.Name; ts = $o.timestamp; tool = $b.name; command = $cmd })
            }
        }
    }
}

$out = Join-Path $root 'tests/corpus/local/claude-evidence.json'
New-Item -ItemType Directory -Force -Path (Split-Path $out -Parent) | Out-Null
$hits | ConvertTo-Json -Depth 6 | Set-Content -Encoding utf8 $out
foreach ($id in $hits.Keys) {
    $sample = @($hits[$id] | Sort-Object { $_.id } | Select-Object -First 40)
    $known = @{}
    foreach ($row in @($labels.$id.sample)) { $known[$row.id] = $row.label }
    $labelled = @($sample | Where-Object { $known.ContainsKey($_.id) })
    $good = @($labelled | Where-Object { $known[$_.id] -eq 'hit' }).Count
    $precision = if ($labelled.Count) { [math]::Round($good / $labelled.Count, 3) } else { 0 }
    [string]::Format([cultureinfo]::InvariantCulture, "{0}: {1} hits, sample {2}, labelled {3}, precision {4}", $id, $hits[$id].Count, $sample.Count, $labelled.Count, $precision)
}
"raw hits: $out"
