# integration-kit: tools/kit-eval.ps1. Edit it in rens-claude-marketplace (kit), not in a project.
# Library behind Invoke-Kit.ps1 eval (contract/evals.md, C8): headless Claude Code sessions in a fresh fixture repo,
# judged by deterministic checks only. Ported from DevReady's devready claude eval (claude-eval.ps1) and
# parameterised by the project's claude-integration.json: name (env seams, results folder, installed plugin id),
# plugin (version under test, plan verdict), evals (the scenarios file). pwsh 7.4+.
# Usage: . <kit>/tools/kit.ps1; . <kit>/tools/kit-eval.ps1

# --- Seams (replaced by test/cases/07-eval.Tests.ps1) ----------------------------------------------------
function Get-KitEvalRoot([string]$Name) { Join-Path (Join-Path $HOME ".$Name") 'claude-evals' }

function Get-KitEvalSandboxRoot([string]$Name) { Join-Path ([System.IO.Path]::GetTempPath()) "$Name-eval" }

function Get-KitClaudeConfigDir { if ($env:CLAUDE_CONFIG_DIR) { $env:CLAUDE_CONFIG_DIR } else { Join-Path $HOME '.claude' } }

# The claude executable (claude.exe or npm's claude.cmd), not a .ps1 shim: it is started with Process.Start.
# {File, Args}: Args go before the eval's own arguments (a test fake is pwsh -NoProfile -File <script>).
function Get-KitEvalClaude {
    $c = Get-Command claude -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($c) { [PSCustomObject]@{ File = $c.Source; Args = @() } }
}

# --- Project facts ------------------------------------------------------------------------------------------
# <ID> of the hooks' env seams: the name upper-cased, '-' as '_' (runtime-a/hooks/lib/common.ps1).
function Get-KitEvalEnvPrefix([string]$Name) { $Name.ToUpperInvariant().Replace('-', '_') }

# Version of the installed plugin <name>@<name> (installed_plugins.json, v1 or v2 layout); $null when not installed.
function Get-KitInstalledPluginVersion([string]$Name) {
    $installed = Read-KitJsonFile (Join-Path (Join-Path (Get-KitClaudeConfigDir) 'plugins') 'installed_plugins.json')
    if (-not $installed) { return $null }
    $root = if ($installed.PSObject.Properties['plugins']) { $installed.plugins } else { $installed }
    $id = "$Name@$Name"
    if (-not $root.PSObject.Properties[$id]) { return $null }
    [string](@($root.$id)[0].version)
}

# --- MCP (contract/evals.md, MCP) ----------------------------------------------------------------------------
# The plugin folder Claude Code reads (a directory marketplace's plugin source, live; otherwise the installed copy) and
# the MCP servers it declares (.mcp.json, else plugin.json mcpServers: an object or a file). {Dir, Plugin, Servers}.
function Get-KitPluginMcp([string]$Name) {
    $plugins = Join-Path (Get-KitClaudeConfigDir) 'plugins'
    $dir = $null
    $known = Read-KitJsonFile (Join-Path $plugins 'known_marketplaces.json')
    if ($known -and $known.PSObject.Properties[$Name] -and $known.$Name.source.source -eq 'directory') {
        $loc = [string]$known.$Name.installLocation
        $mp = Read-KitJsonFile (Join-Path $loc '.claude-plugin/marketplace.json')
        $entry = @($mp.plugins | Where-Object { $_.name -eq $Name })[0]
        if ($entry -and $entry.source -is [string]) { $dir = Join-Path $loc $entry.source }
    }
    if (-not $dir) {
        $installed = Read-KitJsonFile (Join-Path $plugins 'installed_plugins.json')
        $root = if ($installed -and $installed.PSObject.Properties['plugins']) { $installed.plugins } else { $installed }
        if ($root -and $root.PSObject.Properties["$Name@$Name"]) { $dir = [string](@($root."$Name@$Name")[0].installPath) }
    }
    $plugin = $Name
    $servers = @()
    if ($dir) {
        $pj = Read-KitJsonFile (Join-Path $dir '.claude-plugin/plugin.json')
        if ($pj -and $pj.name) { $plugin = [string]$pj.name }
        $map = $null
        $mcp = Read-KitJsonFile (Join-Path $dir '.mcp.json')
        if ($mcp) { $map = $mcp.mcpServers }
        elseif ($pj -and $pj.mcpServers -is [string]) { $f = Read-KitJsonFile (Join-Path $dir $pj.mcpServers); if ($f) { $map = $f.mcpServers } }
        elseif ($pj -and $pj.mcpServers) { $map = $pj.mcpServers }
        if ($map) { $servers = @($map.PSObject.Properties | ForEach-Object Name) }
    }
    [PSCustomObject]@{ Dir = $dir; Plugin = $plugin; Servers = $servers }
}

# One session's allowedTools: the scenario's own list; else the defaults, plus (allowPluginMcp, servers declared, no
# strictMcpConfig) ToolSearch and one server-wide entry mcp__plugin_<plugin>_<server> per server. No duplicates.
function Get-KitEvalAllowedTools($Defaults, $Scenario, [string]$Plugin, [string[]]$Servers) {
    if ($Scenario.allowedTools) { return [string[]]@($Scenario.allowedTools | ForEach-Object { [string]$_ }) }
    $list = New-Object System.Collections.Generic.List[string]
    $more = if ($Defaults.allowPluginMcp -and -not $Scenario.strictMcpConfig -and @($Servers).Count) { @('ToolSearch') + @($Servers | ForEach-Object { "mcp__plugin_$($Plugin)_$_" }) } else { @() }
    foreach ($t in @($Defaults.allowedTools) + $more) { if (-not $list.Contains([string]$t)) { $list.Add([string]$t) } }
    $list.ToArray()
}

# A scenario needs MCP when its own allowedTools names an mcp__ entry; it does not run when no server is declared.
function Test-KitEvalNeedsMcp($Scenario) { [bool]@($Scenario.allowedTools | Where-Object { "$_" -like 'mcp__*' }).Count }

# --- One session --------------------------------------------------------------------------------------------
# One session's environment: defaults.env with {{run}} as the run folder, then the hook seams, which always win.
function Get-KitEvalEnvironment($Defaults, [string]$RunDir, [string]$Prefix, [string]$Log) {
    $envMap = @{}
    if ($Defaults.env) { foreach ($p in $Defaults.env.PSObject.Properties) { $envMap[$p.Name] = ([string]$p.Value).Replace('{{run}}', $RunDir) } }
    $envMap["$($Prefix)_HOOK_LOG"] = $Log
    $envMap["$($Prefix)_HOOK_STATE_DIR"] = Join-Path $RunDir 'state'
    $envMap
}

# Prompt on stdin (claude -p's list flags swallow a trailing prompt), stream-json on stdout into $StreamPath.
# CLAUDECODE / CLAUDE_CODE_ENTRYPOINT are removed so a run started from inside Claude Code behaves like one started
# from a terminal. Returns {ExitCode, TimedOut, Stderr}.
function Invoke-KitEvalSession {
    param($Claude, [string]$WorkDir, [string[]]$Arguments, [string]$Prompt, [hashtable]$Environment,
          [string]$StreamPath, [int]$TimeoutSeconds)
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $Claude.File
    foreach ($a in @($Claude.Args) + @($Arguments)) { $psi.ArgumentList.Add([string]$a) }
    $psi.WorkingDirectory = $WorkDir
    $psi.UseShellExecute = $false
    $psi.RedirectStandardInput = $true
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $true
    $psi.StandardErrorEncoding = $script:KitUtf8
    foreach ($k in 'CLAUDECODE', 'CLAUDE_CODE_ENTRYPOINT') { if ($psi.Environment.ContainsKey($k)) { $null = $psi.Environment.Remove($k) } }
    foreach ($k in $Environment.Keys) { $psi.Environment[$k] = $Environment[$k] }
    $p = [System.Diagnostics.Process]::Start($psi)
    $out = [System.IO.File]::Create($StreamPath)
    try {
        $copy = $p.StandardOutput.BaseStream.CopyToAsync($out)
        $err = $p.StandardError.ReadToEndAsync()
        $bytes = $script:KitUtf8.GetBytes($Prompt)
        $p.StandardInput.BaseStream.Write($bytes, 0, $bytes.Length)
        $p.StandardInput.Close()
        $timedOut = -not $p.WaitForExit($TimeoutSeconds * 1000)
        if ($timedOut) {
            if ($env:OS -eq 'Windows_NT') { & taskkill /T /F /PID $p.Id 2>&1 | Out-Null } else { $p.Kill($true) }
            $p.WaitForExit()
        }
        $copy.Wait()
        [PSCustomObject]@{ ExitCode = $p.ExitCode; TimedOut = $timedOut; Stderr = $err.Result }
    } finally {
        $out.Dispose()
    }
}

# --- Reading a run ------------------------------------------------------------------------------------------
# stream-json: one JSON object per line; system/init (session_id, model) is not always on line 1.
function Read-KitEvalStream([string]$Path) {
    $r = [ordered]@{ SessionId = $null; Model = $null; Result = $null; ToolUses = @(); Denied = @() }
    if (-not (Test-Path -LiteralPath $Path)) { return [PSCustomObject]$r }
    $tools = New-Object System.Collections.Generic.List[object]
    foreach ($line in [System.IO.File]::ReadAllLines($Path)) {
        if (-not $line.StartsWith('{')) { continue }
        try { $m = $line | ConvertFrom-Json } catch { continue }
        if ($m.type -eq 'system' -and $m.subtype -eq 'init') { $r.SessionId = [string]$m.session_id; $r.Model = [string]$m.model }
        elseif ($m.type -eq 'result') { $r.Result = $m; if (-not $r.SessionId) { $r.SessionId = [string]$m.session_id } }
        elseif ($m.type -eq 'assistant' -and $m.message) {
            foreach ($c in @($m.message.content)) {
                if ($c.type -eq 'tool_use') { $tools.Add([PSCustomObject]@{ Id = [string]$c.id; Name = [string]$c.name; Input = $c.input }) }
            }
        }
    }
    $r.ToolUses = $tools.ToArray()
    # A call Claude Code denied is still a tool_use in the stream; the result lists it (tool_name, tool_use_id, tool_input).
    if ($r.Result -and $r.Result.PSObject.Properties['permission_denials']) { $r.Denied = @($r.Result.permission_denials | ForEach-Object { [string]$_.tool_use_id }) }
    [PSCustomObject]$r
}

function Read-KitEvalHookLog([string]$Path) {
    if (-not (Test-Path -LiteralPath $Path)) { return @() }
    @(foreach ($line in [System.IO.File]::ReadAllLines($Path)) { if ($line) { try { $line | ConvertFrom-Json } catch { } } })
}

# Changed lines (+/-, without the ---/+++ headers) of the largest fenced diff/patch block in a markdown text.
function Get-KitEvalMaxDiffBlock([string]$Text) {
    $lines = $Text.Replace("`r`n", "`n").Split("`n")
    $max = 0
    $i = 0
    while ($i -lt $lines.Count) {
        $open = [regex]::Match($lines[$i], '^\s*(`{3,}|~{3,})\s*([^\s`]*)')
        if (-not $open.Success) { $i++; continue }
        $fence = $open.Groups[1].Value
        $close = '^\s*' + [regex]::Escape([string]$fence[0]) + '{' + $fence.Length + ',}\s*$'
        $j = $i + 1
        while ($j -lt $lines.Count -and $lines[$j] -notmatch $close) { $j++ }
        if ($open.Groups[2].Value -in 'diff', 'patch' -and $j -gt $i + 1) {
            $n = @($lines[($i + 1)..($j - 1)] | Where-Object { $_ -match '^[+-]' -and $_ -notmatch '^(\+\+\+|---)( |$)' }).Count
            if ($n -gt $max) { $max = $n }
        }
        $i = $j + 1
    }
    $max
}

# The newest file under the sandbox whose sandbox-relative path matches the glob; $null when none.
function Get-KitEvalNewestFile([string]$Sandbox, [string]$Glob) {
    @(Get-ChildItem -LiteralPath $Sandbox -Recurse -File | Where-Object {
        $_.FullName -notmatch '[\\/]\.git[\\/]' -and (Test-KitGlob $_.FullName.Substring($Sandbox.Length).TrimStart('\', '/').Replace('\', '/') @($Glob))
    } | Sort-Object LastWriteTime | Select-Object -Last 1)[0]
}

# The project's plan verdict (runtime A, contract/hook-io.md Extension): $null when it can't be asked, else the lines
# (none = the plan is allowed, some = plan-gate would deny it, i.e. collapsible).
function Get-KitEvalPlanVerdict([string]$PluginDir, [string]$Text) {
    $ext = Join-Path $PluginDir 'hooks/lib/project-pre-edit.ps1'
    $hints = Read-KitJsonFile (Join-Path $PluginDir 'hooks/hints.json')
    if (-not (Test-Path -LiteralPath $ext) -or -not $hints -or -not $hints.planGate) { return $null }
    . $ext
    ,@(Get-ProjectPlanVerdict $hints.planGate $Text $hints | Where-Object { $_ })
}

# Files changed since the baseline tree (staged or not) plus untracked files, as forward-slash paths.
function Get-KitEvalChangedFiles([string]$Sandbox, [string]$Base) {
    $tracked = @(& git -C $Sandbox -c core.quotepath=false diff --name-only $Base 2>$null)
    $untracked = @(& git -C $Sandbox -c core.quotepath=false ls-files --others --exclude-standard 2>$null)
    @(@($tracked) + @($untracked) | Where-Object { $_ } | Select-Object -Unique)
}

# --- Judging ------------------------------------------------------------------------------------------------
function Test-KitEvalCount([int]$N, $Check) { ($null -eq $Check.min -or $N -ge [int]$Check.min) -and ($null -eq $Check.max -or $N -le [int]$Check.max) }

# \uXXXX escapes in JSON text decoded (an escaped backslash before u stays as it is), so a regex over a tool input never
# depends on the shell: Windows PowerShell 5.1's ConvertTo-Json writes ' < > & as \u0027 \u003c \u003e \u0026.
function ConvertFrom-KitJsonEscape([string]$Text) {
    [regex]::Replace($Text, '(?<=(?<!\\)(?:\\\\)*)\\u([0-9a-fA-F]{4})', { param($m) [string][char][Convert]::ToInt32($m.Groups[1].Value, 16) })
}

# A tool call's input as the tool judge sees it: compact JSON with escapes decoded; '' when the call has none.
function Get-KitEvalInputText($InputObject) {
    if ($null -eq $InputObject) { return '' }
    ConvertFrom-KitJsonEscape (ConvertTo-Json -InputObject $InputObject -Compress -Depth 20)
}

# The tool uses that ran: a call in result.permission_denials is not a use (contract/evals.md).
function Get-KitEvalUses($Stream) {
    $denied = @($Stream.Denied)
    @($Stream.ToolUses | Where-Object { -not $_.Id -or $denied -notcontains $_.Id })
}

# One scenario check against a run: {Name, Pass, Detail} each (a plan check gives up to three).
function Test-KitEvalCheck {
    param($Check, $Stream, [object[]]$Log, [string]$Sandbox, [string]$Base, [string]$PluginDir)
    $checks = New-Object System.Collections.Generic.List[object]
    $add = { param($n, $ok, $d) $checks.Add([PSCustomObject]@{ Name = $n; Pass = [bool]$ok; Detail = [string]$d }) }
    $uses = @(Get-KitEvalUses $Stream)
    $names = @($uses | ForEach-Object Name)
    $commands = @($uses | Where-Object { $_.Name -in 'Bash', 'PowerShell' } | ForEach-Object { [string]$_.Input.command })
    $c = $Check
    switch ($c.type) {
        'command' {
            $n = @($commands | Where-Object { $_ -match $c.match }).Count
            & $add "command /$($c.match)/: $n" (Test-KitEvalCount $n $c) "of $($commands.Count) commands; min $($c.min) max $($c.max)"
        }
        'tool' {
            $n = @($uses | Where-Object { $_.Name -match $c.match -and (-not $c.input -or (Get-KitEvalInputText $_.Input) -match $c.input) }).Count
            $label = if ($c.input) { "tool /$($c.match)/ input /$($c.input)/" } else { "tool /$($c.match)/" }
            & $add "${label}: $n" (Test-KitEvalCount $n $c) "of $($names.Count) tool uses ($((@($names | Select-Object -Unique)) -join ', ')); min $($c.min) max $($c.max)"
        }
        'result' {
            $text = if ($Stream.Result) { [string]$Stream.Result.result } else { '' }
            $n = [regex]::Matches($text, $c.match).Count
            & $add "result /$($c.match)/: $n" (Test-KitEvalCount $n $c) "in $($text.Length) characters; min $($c.min) max $($c.max)"
        }
        'hook' {
            $n = @($Log | Where-Object { $_.hook -eq $c.hook -and $_.decision -eq $c.decision -and (-not $c.rule -or $_.rule -eq $c.rule) }).Count
            & $add "hook $($c.hook) $($c.rule) $($c.decision): $n" (Test-KitEvalCount $n $c) "min $($c.min) max $($c.max)"
        }
        'quiet' {
            # except: a hook name (any of its rules) or hook/rule (that rule only)
            $ex = @($c.except)
            $loud = @($Log | Where-Object { $_.decision -in 'context', 'deny' -and $ex -notcontains $_.hook -and $ex -notcontains "$($_.hook)/$($_.rule)" })
            & $add "quiet: no context or deny beyond $($ex -join ', ')" ($loud.Count -eq 0) (($loud | ForEach-Object { "$($_.hook)/$($_.rule)/$($_.decision)" }) -join ', ')
        }
        'grep' {
            $n = 0
            foreach ($p in @($c.paths)) {
                $full = Join-Path $Sandbox $p
                $files = if (Test-Path -LiteralPath $full -PathType Container) { @(Get-ChildItem -LiteralPath $full -Recurse -File) } elseif (Test-Path -LiteralPath $full) { @(Get-Item -LiteralPath $full) } else { @() }
                foreach ($f in $files) { $n += ([regex]::Matches([System.IO.File]::ReadAllText($f.FullName), $c.pattern)).Count }
            }
            & $add "grep /$($c.pattern)/: $n" (Test-KitEvalCount $n $c) "in $(@($c.paths) -join ', '); min $($c.min) max $($c.max)"
        }
        'changedFiles' {
            $changed = @(Get-KitEvalChangedFiles $Sandbox $Base)
            $other = @($changed | Where-Object { -not (Test-KitGlob $_ @($c.allow)) })
            & $add 'changed files: only the allowed ones' ($other.Count -eq 0) "other: $($other -join ', ')"
        }
        'plan' {
            $plan = Get-KitEvalNewestFile $Sandbox $c.glob
            if (-not $plan) { & $add "plan: a file matching $($c.glob)" $false 'none written'; break }
            $text = [System.IO.File]::ReadAllText($plan.FullName)
            if ($c.contains) { & $add "plan: contains /$($c.contains)/" ($text -match $c.contains) $plan.Name }
            if ($null -ne $c.maxDiffBlockLines) {
                $mx = Get-KitEvalMaxDiffBlock $text
                & $add "plan: no diff block > $($c.maxDiffBlockLines) lines" ($mx -le [int]$c.maxDiffBlockLines) "largest $mx"
            }
            if ($null -ne $c.collapsible) {
                $v = Get-KitEvalPlanVerdict $PluginDir $text
                if ($null -eq $v) { & $add "plan: collapsible = $($c.collapsible)" $false 'no plan verdict: needs runtime A with hooks/lib/project-pre-edit.ps1 and planGate in hooks/hints.json'; break }
                & $add "plan: collapsible = $($c.collapsible)" (($v.Count -gt 0) -eq [bool]$c.collapsible) "$($v.Count) verdict line(s)"
            }
        }
        default { & $add "unknown check type '$($c.type)'" $false '' }
    }
    ,$checks.ToArray()
}

# The global checks, then the scenario's own (scenarios.json). Every check is {Name, Pass, Detail}.
function Test-KitEvalRun {
    param($Scenario, [string]$Sandbox, [string]$Base, $Stream, [object[]]$HookLog, [string]$Version, $Session, [string]$PluginDir)
    $checks = New-Object System.Collections.Generic.List[object]
    $add = { param($n, $ok, $d) $checks.Add([PSCustomObject]@{ Name = $n; Pass = [bool]$ok; Detail = [string]$d }) }
    $res = $Stream.Result
    $log = @($HookLog | Where-Object { $_.sid -eq $Stream.SessionId })

    & $add 'session finished' ($res -and $res.subtype -eq 'success' -and -not $res.is_error -and -not $Session.TimedOut) $(
        if ($Session.TimedOut) { 'timed out' } elseif ($res) { "subtype $($res.subtype)" } else { "no result message (exit $($Session.ExitCode)): $($Session.Stderr)" })
    $foreign = @($HookLog | Where-Object { $_.sid -ne $Stream.SessionId })
    & $add 'hook log: this session only' ($log.Count -gt 0 -and $foreign.Count -eq 0) "$($log.Count) lines for the session, $($foreign.Count) other"
    $wrong = @($log | Where-Object { $_.v -ne $Version } | ForEach-Object v | Select-Object -Unique)
    & $add "hook log: plugin $Version" ($wrong.Count -eq 0) "other versions: $($wrong -join ', ')"
    $ss = @($log | Where-Object hook -eq 'session-start').Count
    & $add 'hook log: one session-start' ($ss -eq 1) "$ss session-start runs (2 = the plugin is loaded twice)"
    $errors = @($log | Where-Object decision -eq 'error')
    & $add 'hook log: no hook errors' ($errors.Count -eq 0) (($errors | ForEach-Object hook) -join ', ')

    foreach ($c in @($Scenario.checks)) {
        foreach ($x in (Test-KitEvalCheck -Check $c -Stream $Stream -Log $log -Sandbox $Sandbox -Base $Base -PluginDir $PluginDir)) { $checks.Add($x) }
    }
    ,$checks.ToArray()
}

# Numbers kept per run (results.jsonl) for tuning prompts and budgets.
function Get-KitEvalMetrics {
    param($Scenario, [string]$Sandbox, $Stream, [object[]]$HookLog)
    $log = @($HookLog | Where-Object { $_.sid -eq $Stream.SessionId })
    $res = $Stream.Result
    $decisions = [ordered]@{}
    foreach ($g in ($log | Where-Object { $_.decision -ne 'none' } | Group-Object { "$($_.hook)/$($_.rule)/$($_.decision)" })) { $decisions[$g.Name] = $g.Count }
    $hookMs = [ordered]@{}
    foreach ($g in ($log | Group-Object hook)) { $hookMs[$g.Name] = @($g.Group | ForEach-Object { [int]$_.ms }) }
    $tools = [ordered]@{}
    foreach ($g in ($Stream.ToolUses | Group-Object Name)) { $tools[$g.Name] = $g.Count }
    $plan = $null
    $pc = @($Scenario.checks | Where-Object type -eq 'plan' | Select-Object -First 1)
    if ($pc.Count) {
        $f = Get-KitEvalNewestFile $Sandbox $pc[0].glob
        if ($f) { $plan = [ordered]@{ file = $f.Name; maxDiffBlock = Get-KitEvalMaxDiffBlock ([System.IO.File]::ReadAllText($f.FullName)) } }
    }
    [ordered]@{
        model      = $Stream.Model
        costUsd    = if ($res) { $res.total_cost_usd } else { $null }
        durationMs = if ($res) { $res.duration_ms } else { $null }
        turns      = if ($res) { $res.num_turns } else { $null }
        tools      = $tools
        decisions  = $decisions
        hookMs     = $hookMs
        plan       = $plan
    }
}

# --- The fixture repo ---------------------------------------------------------------------------------------
# contract/evals.md: defaults.sandbox (or an empty folder), git init, commit files, copy and git add staged.
# Base is the index tree after setup, so a staged fixture is not a change.
function Copy-KitEvalFiles([string]$Repo, [string]$Sandbox, $Map) {
    if (-not $Map) { return }
    foreach ($p in $Map.PSObject.Properties) {
        $target = Join-Path $Sandbox $p.Name
        $null = New-Item -ItemType Directory -Force -Path (Split-Path $target -Parent)
        Copy-Item -LiteralPath (Join-Path $Repo $p.Value) -Destination $target -Force
    }
}

function New-KitEvalSandbox([string]$Repo, [string]$Name, $Defaults, $Scenario) {
    $root = Get-KitEvalSandboxRoot $Name
    $dir = Join-Path $root $Scenario.id
    $null = New-Item -ItemType Directory -Force -Path $root
    if (Test-Path -LiteralPath $dir) { Remove-Item -LiteralPath $dir -Recurse -Force }
    if ($Defaults.sandbox) { $null = & (Join-Path $Repo $Defaults.sandbox) -Path $dir -Force -Quiet }
    $null = New-Item -ItemType Directory -Force -Path $dir
    $git = @('-C', $dir, '-c', "user.name=$Name-eval", '-c', "user.email=eval@$Name.invalid", '-c', 'core.autocrlf=false', '-c', 'core.safecrlf=false', '-c', 'init.defaultBranch=main')
    if (-not (Test-Path -LiteralPath (Join-Path $dir '.git'))) { $null = & git @git init -q 2>&1 }
    Copy-KitEvalFiles $Repo $dir $Scenario.files
    $null = & git @git add -A 2>&1
    $null = & git @git commit -q --allow-empty -m 'Eval fixture' 2>&1
    if ($Scenario.staged) {
        Copy-KitEvalFiles $Repo $dir $Scenario.staged
        # Out of the index first, so git add hashes the content: Copy-Item keeps the source's mtime, and a staged file of
        # the committed size with an mtime git has cached would stay unstaged.
        foreach ($p in $Scenario.staged.PSObject.Properties) { $null = & git @git rm -q --cached --ignore-unmatch -- $p.Name 2>&1 }
        $null = & git @git add -A 2>&1
    }
    [PSCustomObject]@{ Path = $dir; Base = [string](& git -C $dir write-tree) }
}

# --- Running ------------------------------------------------------------------------------------------------
# Invoke-Kit.ps1 eval. Returns {Code (0 pass, 1 fail, 2 not run), Pass, Path, Scenarios}; prints progress.
function Invoke-KitEval {
    param([Parameter(Mandatory = $true)][string]$Project, [string[]]$Scenario, [int]$Reps = 3, [string]$Model)
    $stop = { param($m) Write-Host $m -ForegroundColor Red; [PSCustomObject]@{ Code = 2; Pass = $false; Path = $null; Scenarios = @() } }
    $repo = (Resolve-Path -LiteralPath $Project).Path
    $decl = Read-KitJsonFile (Join-Path $repo 'claude-integration.json')
    if (-not $decl) { return & $stop "No claude-integration.json in $repo." }
    $name = [string]$decl.name
    $pluginDir = Join-Path $repo $decl.plugin
    $pj = Read-KitJsonFile (Join-Path $pluginDir '.claude-plugin/plugin.json')
    if (-not $pj) { return & $stop "No $($decl.plugin)/.claude-plugin/plugin.json in $repo." }
    $version = [string]$pj.version
    $evPath = Join-Path $repo $decl.evals
    $spec = Read-KitJsonFile $evPath
    if (-not $spec) { return & $stop "Scenarios file missing or not JSON: $($decl.evals)." }
    if (-not $script:KitCanValidate) { return & $stop 'Invoke-Kit.ps1 eval needs pwsh 7.4+ (schema check of the scenarios file).' }
    $se = @(Test-KitSchemaFile $evPath 'scenarios.schema.json')
    if ($se.Count) { return & $stop "Scenarios file $($decl.evals) is invalid: $($se -join '; ')" }
    $cf = @(Get-KitScenarioConflicts $spec)
    if ($cf.Count) { return & $stop "Scenarios file $($decl.evals) is invalid: $($cf -join '; ')" }
    $d = $spec.defaults
    if ($d.sandbox -and -not (Test-Path -LiteralPath (Join-Path $repo $d.sandbox))) { return & $stop "defaults.sandbox not found: $($d.sandbox)." }
    $ids = @($Scenario | ForEach-Object { $_ -split ',' } | ForEach-Object { $_.Trim() } | Where-Object { $_ })
    $scenarios = @($spec.scenarios | Where-Object { $ids.Count -eq 0 -or $ids -contains $_.id })
    if ($scenarios.Count -eq 0) { return & $stop "No scenario matches '$($ids -join ',')' (have: $(@($spec.scenarios | ForEach-Object id) -join ', '))." }
    $claude = Get-KitEvalClaude
    if (-not $claude) { return & $stop 'No claude executable on PATH (claude.exe or claude.cmd).' }
    $installed = Get-KitInstalledPluginVersion $name
    if ($installed -ne $version) {
        return & $stop "The installed plugin $name@$name ($(if ($installed) { "v$installed" } else { 'none' })) is not the one under test (repo v$version). Install the repo's version first (the project's installer, C7)."
    }

    $prefix = Get-KitEvalEnvPrefix $name
    $evalRoot = Get-KitEvalRoot $name
    $runId = (Get-Date).ToString('yyyyMMdd-HHmmss')
    $root = Join-Path $evalRoot $runId
    $null = New-Item -ItemType Directory -Force -Path $root
    $results = Join-Path $evalRoot 'results.jsonl'
    $mcp = Get-KitPluginMcp $name
    $servers = @($mcp.Servers)
    Write-Host "`n$name evals: plugin v$version, $($scenarios.Count) scenario(s) x $Reps run(s), MCP: $(if ($servers.Count) { $servers -join ', ' } else { 'none declared' }) -> $root" -ForegroundColor Cyan

    $summary = foreach ($sc in $scenarios) {
        if ((Test-KitEvalNeedsMcp $sc) -and $servers.Count -eq 0) {
            Write-Host "  $($sc.id): not run: needs MCP, the plugin declares no server" -ForegroundColor Yellow
            [PSCustomObject]@{ Eval = $sc.id; Runs = 0; Passes = 0; Pass = $false; NotRun = $true }
            continue
        }
        [string[]]$allowed = @(Get-KitEvalAllowedTools $d $sc $mcp.Plugin $servers)
        $passes = 0; $ran = 0
        for ($n = 1; $n -le $Reps; $n++) {
            $ran++
            $runDir = Join-Path $root "$($sc.id)-$n"
            $null = New-Item -ItemType Directory -Force -Path $runDir
            $sbx = New-KitEvalSandbox $repo $name $d $sc
            $log = Join-Path $runDir 'hooks.log'
            $argList = @('-p', '--output-format', 'stream-json', '--verbose', '--permission-mode', $d.permissionMode,
                '--allowedTools', ($allowed -join ','), '--max-turns', [string]$d.maxTurns)
            if ($sc.strictMcpConfig) { $argList += '--strict-mcp-config' }
            if ($Model) { $argList += @('--model', $Model) }
            $sw = [System.Diagnostics.Stopwatch]::StartNew()
            $session = Invoke-KitEvalSession -Claude $claude -WorkDir $sbx.Path -Arguments $argList -Prompt $sc.prompt `
                -Environment (Get-KitEvalEnvironment $d $runDir $prefix $log) `
                -StreamPath (Join-Path $runDir 'stream.jsonl') -TimeoutSeconds ([int]$d.timeoutSeconds)
            $stream = Read-KitEvalStream (Join-Path $runDir 'stream.jsonl')
            $hookLog = Read-KitEvalHookLog $log
            $checks = Test-KitEvalRun -Scenario $sc -Sandbox $sbx.Path -Base $sbx.Base -Stream $stream -HookLog $hookLog -Version $version -Session $session -PluginDir $pluginDir
            $metrics = Get-KitEvalMetrics -Scenario $sc -Sandbox $sbx.Path -Stream $stream -HookLog $hookLog
            $pass = @($checks | Where-Object { -not $_.Pass }).Count -eq 0
            if ($pass) { $passes++ }
            $diff = @(& git -C $sbx.Path -c core.quotepath=false diff $sbx.Base --stat 2>$null) + @(& git -C $sbx.Path -c core.quotepath=false ls-files --others --exclude-standard 2>$null)
            [System.IO.File]::WriteAllText((Join-Path $runDir 'changes.txt'), (($diff -join "`n") + "`n"))
            if ($session.Stderr) { [System.IO.File]::WriteAllText((Join-Path $runDir 'stderr.txt'), $session.Stderr) }
            $record = [ordered]@{
                ts = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ'); runId = $runId; v = $version; eval = $sc.id; run = $n
                pass = $pass; sid = $stream.SessionId; wallMs = [int]$sw.ElapsedMilliseconds; allowedTools = $allowed
                failed = @($checks | Where-Object { -not $_.Pass } | ForEach-Object Name); metrics = $metrics
            }
            [System.IO.File]::AppendAllText($results, (($record | ConvertTo-Json -Depth 8 -Compress) + "`n"))
            $record['checks'] = $checks
            [System.IO.File]::WriteAllText((Join-Path $runDir 'result.json'), ($record | ConvertTo-Json -Depth 8))
            $cost = if ($null -ne $metrics.costUsd) { ' $' + ([double]$metrics.costUsd).ToString('0.00', [Globalization.CultureInfo]::InvariantCulture) } else { '' }
            Write-Host ("  {0} run {1}: {2}  {3:n0} s{4}" -f $sc.id, $n, $(if ($pass) { 'pass' } else { 'FAIL' }), ($sw.ElapsedMilliseconds / 1000), $cost) -ForegroundColor $(if ($pass) { 'Green' } else { 'Red' })
            foreach ($c in @($checks | Where-Object { -not $_.Pass })) { Write-Host "      $($c.Name): $($c.Detail)" -ForegroundColor Red }
            if (-not $pass) { break }   # 3 consecutive passes are needed; later runs can't restore that
        }
        [PSCustomObject]@{ Eval = $sc.id; Runs = $ran; Passes = $passes; Pass = ($passes -eq $Reps); NotRun = $false }
    }
    $failed = @($summary | Where-Object { -not $_.NotRun -and -not $_.Pass }).Count
    $notRun = @($summary | Where-Object { $_.NotRun }).Count
    $all = $failed -eq 0 -and $notRun -eq 0
    Write-Host ''
    foreach ($x in $summary) {
        if ($x.NotRun) { Write-Host "  $($x.Eval): not run (needs MCP)" -ForegroundColor Yellow; continue }
        Write-Host ("  {0}: {1}/{2} consecutive passes" -f $x.Eval, $x.Passes, $Reps) -ForegroundColor $(if ($x.Pass) { 'Green' } else { 'Red' })
    }
    $verdict = if ($failed) { 'FAIL' } elseif ($notRun) { 'NOT RUN' } else { 'PASS' }
    Write-Host "  ${verdict}: results in $root" -ForegroundColor $(if ($all) { 'Green' } elseif ($failed) { 'Red' } else { 'Yellow' })
    Write-Host ''
    [PSCustomObject]@{ Code = $(if ($failed) { 1 } elseif ($notRun) { 2 } else { 0 }); Pass = $all; Path = $root; Scenarios = @($summary) }
}
