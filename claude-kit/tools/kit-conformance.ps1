# integration-kit: tools/kit-conformance.ps1. Edit it in rens-claude-marketplace (kit), not in a project.
# Runs conformance/cases.json. Runtime A (no -Exe, pwsh 7): a fixture plugin is built from runtime-a/hooks, the fixture
# project files and a hints.json from fixture/rules.json (New-KitHints), then every step runs as hooks.json would
# start it. Runtime B (-Exe): every step runs as '<exe...> claude hook <hook> [arg]' (contract/runtime-b.md), with the
# env seams of -Name. -Implements runs only the cases whose requires it covers (claude-integration.json conformance).
# Usage: . <kit>/tools/kit-conformance.ps1; Invoke-KitConformance   -> one result per step {Case, Step, Pass, Detail}
. (Join-Path $PSScriptRoot 'kit-build.ps1')

function New-KitConformancePlugin([string]$Dir, [string]$Project = 'project.ps1') {
    $kit = $script:KitBuildRoot
    $fx = Join-Path $kit 'conformance/fixture'
    $hooks = Join-Path $Dir 'hooks'
    New-Item -ItemType Directory -Force -Path (Join-Path $hooks 'lib') | Out-Null
    Copy-Item -Path (Join-Path $kit 'runtime-a/hooks/*') -Destination $hooks -Recurse -Force
    Copy-Item -LiteralPath (Join-Path $fx $Project) -Destination (Join-Path $hooks 'lib/project.ps1') -Force
    Copy-Item -LiteralPath (Join-Path $fx 'project-pre-edit.ps1') -Destination (Join-Path $hooks 'lib/project-pre-edit.ps1') -Force
    $rules = [System.IO.File]::ReadAllText((Join-Path $fx 'rules.json'), $script:KitUtf8) | ConvertFrom-Json
    $names = @{ fixcmd = 'fixcmd (safe): Fixture hint.'; othercmd = 'othercmd (safe): Other hint.' }
    $resolve = { param($n) if (-not $names.ContainsKey($n)) { throw "unknown fixture command $n" }; $names[$n] }.GetNewClosure()
    $hints = New-KitHints -Rules $rules -Version '9.9.9' -ResolveHint $resolve -PlanScripts 'FixtureLint'
    [System.IO.File]::WriteAllText((Join-Path $hooks 'hints.json'), (ConvertTo-KitJsonText $hints 6), $script:KitUtf8)
    $hooks
}

function ConvertTo-KitJsonEscaped([string]$s) { $s.Replace('\', '\\').Replace('"', '\"') }

# Whether a case runs: its runtimes include this one, and -Implements (when given) covers every entry of its requires.
function Test-KitConformanceCase($Case, [string]$Runtime, [string[]]$Implements) {
    if ($Case.runtimes -and @($Case.runtimes) -notcontains $Runtime) { return $false }
    if (-not $Implements) { return $true }
    @(@($Case.requires) | Where-Object { $Implements -notcontains $_ }).Count -eq 0
}

function Invoke-KitConformance {
    param([string]$Cases = (Join-Path $script:KitBuildRoot 'conformance/cases.json'), [string]$Pwsh = 'pwsh', [string]$Filter = '*',
        [string[]]$Exe, [string]$Name = 'kitfixture', [string[]]$Implements)
    $runtime = if ($Exe) { 'B' } else { 'A' }
    # Runtime B's env seams: <ID>_HOOK_LOG and _STATE_DIR, and for its test build _RULES (the fixture rules) and _VERSION.
    $idB = $Name.ToUpperInvariant().Replace('-', '_')
    $fixtureRules = Join-Path $script:KitBuildRoot 'conformance/fixture/rules.json'
    $spec = [System.IO.File]::ReadAllText($Cases, $script:KitUtf8) | ConvertFrom-Json
    $root = Join-Path ([System.IO.Path]::GetTempPath()) "kit-conformance-$PID"
    if (Test-Path -LiteralPath $root) { Remove-Item -LiteralPath $root -Recurse -Force }
    $plugins = @{}
    $logFields = 'ts', 'v', 'hook', 'event', 'tool', 'sid', 'rule', 'decision', 'arg', 'tu', 'ms'
    try {
        foreach ($case in @($spec.cases | Where-Object { $_.id -like $Filter -and (Test-KitConformanceCase $_ $runtime $Implements) })) {
            $hooks = $null
            if ($runtime -eq 'A') {
                $project = if ($case.project) { [string]$case.project } else { 'project.ps1' }
                if (-not $plugins.ContainsKey($project)) { $plugins[$project] = New-KitConformancePlugin (Join-Path $root "plugin-$($plugins.Count)") $project }
                $hooks = $plugins[$project]
            }
            $dir = Join-Path $root "case-$($case.id)"
            New-Item -ItemType Directory -Force -Path $dir | Out-Null
            if ($case.files) { foreach ($p in $case.files.PSObject.Properties) { $f = Join-Path $dir $p.Name; New-Item -ItemType Directory -Force -Path (Split-Path $f -Parent) | Out-Null; [System.IO.File]::WriteAllText($f, [string]$p.Value) } }
            $log = Join-Path $dir 'hooks.log'
            $sid = "conf-$($case.id)-$PID"
            $n = 0
            foreach ($step in @($case.steps)) {
                $n++
                $tu = if ($step.tu) { [string]$step.tu } else { "tu-$($case.id)-$n" }
                $stdin = if ($null -ne $step.payload) {
                    ($step.payload | ConvertTo-Json -Depth 8 -Compress).Replace('{{sid}}', (ConvertTo-KitJsonEscaped $sid)).Replace('{{tu}}', (ConvertTo-KitJsonEscaped $tu)).Replace('{{dir}}', (ConvertTo-KitJsonEscaped $dir))
                } else { [string]$step.stdin }
                $psi = New-Object System.Diagnostics.ProcessStartInfo
                if ($runtime -eq 'A') {
                    $psi.FileName = $Pwsh
                    $psi.Arguments = "-NoProfile -ExecutionPolicy Bypass -File `"$(Join-Path $hooks $step.script)`"$(if ($step.arg) { " $($step.arg)" })"
                } else {
                    $psi.FileName = $Exe[0]
                    $argv = @($Exe | Select-Object -Skip 1) + @('claude', 'hook', [System.IO.Path]::GetFileNameWithoutExtension($step.script)) + @($step.arg | Where-Object { $_ })
                    foreach ($a in $argv) { $psi.ArgumentList.Add([string]$a) }
                }
                $psi.UseShellExecute = $false
                $psi.RedirectStandardInput = $true; $psi.RedirectStandardOutput = $true; $psi.RedirectStandardError = $true
                $psi.StandardOutputEncoding = $script:KitUtf8; $psi.StandardErrorEncoding = $script:KitUtf8
                # A sink case (project Write-ProjectHookLog, contract Log) runs without <ID>_HOOK_LOG unless it tests the
                # override; its home is the case folder, so the kit's fallback file stays inside it.
                $useLog = -not $case.sink -or $case.sinkOverride
                $prefixes = if ($runtime -eq 'A') { 'KITFIXTURE', 'CLAUDE_KIT' } else { $idB }
                foreach ($prefix in $prefixes) {
                    if ($useLog) { $psi.EnvironmentVariables["${prefix}_HOOK_LOG"] = $log }
                    $psi.EnvironmentVariables["${prefix}_HOOK_STATE_DIR"] = Join-Path $dir 'state'
                }
                if ($runtime -eq 'B') {
                    $psi.EnvironmentVariables["${idB}_HOOK_RULES"] = $fixtureRules
                    $psi.EnvironmentVariables["${idB}_HOOK_VERSION"] = '9.9.9'
                }
                $sink = Join-Path $dir 'sink.jsonl'
                $kitHome = Join-Path $dir '.kitfixture/claude-hooks.log'
                $checkLog = $log; $wantFields = $logFields
                if ($case.sink) {
                    $psi.EnvironmentVariables['USERPROFILE'] = $dir; $psi.EnvironmentVariables['HOME'] = $dir
                    $psi.EnvironmentVariables['KITFIXTURE_SINK'] = $sink
                    if ($step.sinkThrow) { $psi.EnvironmentVariables['KITFIXTURE_SINK_THROW'] = '1' }
                    if (-not $useLog) {
                        if ($step.sinkThrow) { $checkLog = $kitHome } else { $checkLog = $sink; $wantFields = @($logFields) + 'cwd', 'transcript' }
                    }
                }
                $countLines = { param($f) if (Test-Path -LiteralPath $f) { @([System.IO.File]::ReadAllLines($f) | Where-Object { $_ }).Count } else { 0 } }
                $before = & $countLines $checkLog
                $p = [System.Diagnostics.Process]::Start($psi)
                $bytes = $script:KitUtf8.GetBytes($stdin)
                if ($step.bom) { $bytes = [byte[]](0xEF, 0xBB, 0xBF) + $bytes }
                $p.StandardInput.BaseStream.Write($bytes, 0, $bytes.Length); $p.StandardInput.Close()
                $outTask = $p.StandardOutput.ReadToEndAsync()
                $stderr = $p.StandardError.ReadToEnd().Trim()
                $p.WaitForExit()
                $stdout = $outTask.Result
                $fails = New-Object System.Collections.Generic.List[string]
                $e = $step.expect
                if ($p.ExitCode -ne 0) { $fails.Add("exit $($p.ExitCode)") }
                $wantErr = if ($e.stderr) { [string]$e.stderr } else { '' }
                if ($stderr -cne $wantErr) { $fails.Add("stderr '$stderr', expected '$wantErr'") }
                $json = $null
                if ($stdout.Trim()) { try { $json = $stdout | ConvertFrom-Json } catch { $fails.Add("stdout is not JSON: $stdout") } }
                $o = $json.hookSpecificOutput
                switch ($e.output) {
                    'none' { if ($stdout.Trim()) { $fails.Add("expected no output, got $stdout") } }
                    'context' {
                        if (-not $o -or -not $o.additionalContext) { $fails.Add("expected additionalContext, got '$stdout'"); break }
                        if ($o.PSObject.Properties['permissionDecision']) { $fails.Add('context must carry no permissionDecision') }
                        if ($e.event -and $o.hookEventName -ne $e.event) { $fails.Add("hookEventName $($o.hookEventName), expected $($e.event)") }
                        if ($e.lines -and (($o.additionalContext -split "`n") -join '|') -cne (@($e.lines) -join '|')) { $fails.Add("lines: $($o.additionalContext -replace "`n", ' | ')") }
                    }
                    'deny' {
                        if (-not $o -or $o.permissionDecision -ne 'deny' -or $o.hookEventName -ne 'PreToolUse') { $fails.Add("expected a PreToolUse deny, got '$stdout'"); break }
                        if ($e.reason -and (($o.permissionDecisionReason -split "`n") -join '|') -cne (@($e.reason) -join '|')) { $fails.Add("reason: $($o.permissionDecisionReason -replace "`n", ' | ')") }
                    }
                }
                if ($case.sink) {
                    foreach ($pair in @(@('kitLog', $kitHome), @('sinkLines', $sink))) {
                        if ($null -ne $e.($pair[0]) -and (& $countLines $pair[1]) -ne [int]$e.($pair[0])) { $fails.Add("$($pair[0]): $(& $countLines $pair[1]) lines, expected $($e.($pair[0]))") }
                    }
                }
                $lines = @(if (Test-Path -LiteralPath $checkLog) { [System.IO.File]::ReadAllLines($checkLog) | Where-Object { $_ } })
                if ($lines.Count -ne $before + 1) { $fails.Add("expected 1 new log line, got $($lines.Count - $before)") }
                else {
                    $l = $lines[-1] | ConvertFrom-Json
                    $names = @($l.PSObject.Properties | ForEach-Object Name)
                    if (($names -join ',') -cne ($wantFields -join ',')) { $fails.Add("log fields: $($names -join ',')") }
                    if ($l.hook -ne [System.IO.Path]::GetFileNameWithoutExtension($step.script)) { $fails.Add("log hook $($l.hook)") }
                    if ($l.v -ne '9.9.9') { $fails.Add("log v '$($l.v)'") }
                    # Raw text: pwsh 7's ConvertFrom-Json turns an ISO timestamp into a DateTime.
                    if ($lines[-1] -notmatch '^\{"ts":"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d{3}Z",') { $fails.Add("log ts: $($lines[-1])") }
                    # A hook that fails before reading stdin (decision error) logs no event.
                    if ($null -ne $step.payload -and $l.decision -ne 'error' -and $l.event -ne $step.event) { $fails.Add("log event '$($l.event)'") }
                    if ($e.log) {
                        foreach ($k in $e.log.PSObject.Properties) {
                            if ([string]$l.($k.Name) -cne [string]$k.Value) { $fails.Add("log $($k.Name) '$($l.($k.Name))', expected '$($k.Value)'") }
                        }
                    }
                }
                [PSCustomObject]@{ Case = $case.id; Step = $n; Pass = ($fails.Count -eq 0); Detail = ($fails -join '; ') }
            }
        }
    } finally {
        if (-not $env:KIT_CONFORMANCE_KEEP) { Remove-Item -LiteralPath $root -Recurse -Force -ErrorAction SilentlyContinue }
    }
}
