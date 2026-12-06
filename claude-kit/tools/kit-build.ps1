# integration-kit: tools/kit-build.ps1. Edit it in rens-claude-marketplace (kit), not in a project.
# Build library for a project's plugin generator (pwsh 7): rules.json -> hooks/hints.json and hooks/hooks.json
# (runtime A), the runtime A hook files, and a write-or-check step. The project keeps what only it knows: where hint
# lines come from (-ResolveHint), extra SessionStart lines, its skill block, plugin.json. Contract: contract/hook-io.md.
# Usage (in the generator): . (Join-Path $repo 'claude-kit/tools/kit-build.ps1')

# pwsh 7.4+: Test-Json validates JSON Schema 2020-12 ($defs, dependentRequired) since 7.4 (JsonSchema.Net).
if ($PSVersionTable.PSVersion -lt [version]'7.4') { throw "integration-kit tools need pwsh 7.4 or later (Test-Json with JSON Schema 2020-12); this is $($PSVersionTable.PSVersion)." }
$script:KitBuildRoot = Split-Path $PSScriptRoot -Parent
$script:KitUtf8 = [System.Text.UTF8Encoding]::new($false)
$script:KitCommandScripts = @('SedBulk')          # named matchers runtime A implements (hooks/lib/command-rules.ps1)
$script:KitCommandTools = @('Bash', 'PowerShell')
$script:KitMaxSessionLines = 11                   # 12 (G2), minus one slot for the project's extra line
$script:KitMaxSkillLines = 8

function Get-KitVersion([string]$KitRoot = $script:KitBuildRoot) {
    [string]([System.IO.File]::ReadAllText((Join-Path $KitRoot 'kit.json'), $script:KitUtf8) | ConvertFrom-Json).version
}

function Test-KitPlainAscii([string]$Text) { $Text -and $Text -notmatch '[^\x20-\x7E]' -and -not $Text.Contains('`') }

# JSON Schema validation: Test-KitJson in kit.ps1 (one implementation for generators and the audit).
. (Join-Path $PSScriptRoot 'kit.ps1')

# hints.json (runtime A input) from rules.json. Throws on the first problem the schema can't express.
#   -ResolveHint { param($name) <one hint line> }  throws for a name that isn't one of the project's commands
#   -SessionExtra  project lines appended to SessionStart (e.g. DevReady's "Also" line)
#   -PlanScripts   the planRules script names the project's Get-ProjectPlanVerdict implements
function New-KitHints {
    param([Parameter(Mandatory = $true)]$Rules, [Parameter(Mandatory = $true)][string]$Version, [Parameter(Mandatory = $true)][scriptblock]$ResolveHint,
          [string[]]$SessionExtra = @(), [string[]]$PlanScripts = @(), [string]$Comment)

    $sessionStart = @(
        @($Rules.contextLines | Where-Object { $_ } | ForEach-Object { $_.Replace('{version}', $Version) })
        @($Rules.planRule | Where-Object { $_ })
        @($Rules.contextHints | Where-Object { $_ } | ForEach-Object { & $ResolveHint $_ })
        @($SessionExtra | Where-Object { $_ })
    )
    if ($sessionStart.Count -gt $script:KitMaxSessionLines) { throw "SessionStart would have $($sessionStart.Count) lines (max $($script:KitMaxSessionLines))" }
    foreach ($line in $sessionStart) { if ($line -match '[^\x20-\x7E]') { throw "Non-ASCII SessionStart line: $line" } }

    $prompt = @(foreach ($k in @($Rules.promptKeywords | Where-Object { $_ })) {
        $null = [regex]::new($k.match)   # throws on an invalid pattern
        $lines = @($k.functions | Where-Object { $_ } | ForEach-Object { & $ResolveHint $_ })
        if ($k.planRule) { $lines += $Rules.planRule }
        if ($lines.Count -eq 0) { throw "promptKeywords '$($k.id)' produces no lines" }
        [ordered]@{ id = $k.id; match = $k.match; lines = $lines }
    })

    $skillNudge = $null
    if ($Rules.skillNudge) {
        $skills = @($Rules.planningSkills | Where-Object { $_ })
        if ($skills.Count -eq 0) { throw 'rules.json planningSkills is empty' }
        $skillLines = @(
            @($Rules.planRule | Where-Object { $_ })
            @($Rules.skillNudge.lines)
            @($Rules.skillNudge.functions | Where-Object { $_ } | ForEach-Object { & $ResolveHint $_ })
        )
        if ($skillLines.Count -gt $script:KitMaxSkillLines) { throw "skill-nudge would have $($skillLines.Count) lines (max $($script:KitMaxSkillLines))" }
        foreach ($line in $skillLines) { if (-not (Test-KitPlainAscii $line)) { throw "skill-nudge line must be plain ASCII without backticks: $line" } }
        $skillNudge = [ordered]@{ skills = $skills; lines = $skillLines }
    }

    $planGate = $null
    if ($Rules.planRules) {
        $globs = @($Rules.planGlobs | Where-Object { $_ })
        if ($globs.Count -eq 0) { throw 'rules.json planGlobs is empty' }
        $r = @($Rules.planRules)
        if ($r.Count -ne 1) { throw 'rules.json planRules: runtime A implements exactly one plan rule' }
        $r = $r[0]
        if ($r.type -ne 'script' -or $PlanScripts -notcontains $r.script) { throw "planRules '$($r.id)': type script with one of: $($PlanScripts -join ', ')" }
        foreach ($t in $r.message, $r.retry) { if (-not (Test-KitPlainAscii $t)) { throw "planRules '$($r.id)': message and retry must be plain ASCII without backticks" } }
        $planGate = [ordered]@{ rule = [string]$r.id; globs = $globs; message = $r.message; retry = $r.retry; maxFindings = 3 }
    }

    $ruleIds = @{}
    $commandRules = @(foreach ($r in @($Rules.commandRules | Where-Object { $_ })) {
        $id = [string]$r.id
        if ($ruleIds.ContainsKey($id)) { throw "commandRules: duplicate id '$id'" }
        $ruleIds[$id] = $true
        $tools = @($r.tools | Where-Object { $_ })
        foreach ($p in @($r.if)) {
            if ($p -notmatch '^(Bash|PowerShell)\(.+\)$' -or $Matches[1] -notin $tools) { throw "commandRules '$id': if '$p' must be Tool(pattern) for one of its tools" }
        }
        foreach ($rx in @($r.match) + @($r.unless | Where-Object { $_ })) { $null = [regex]::new($rx) }   # throws on an invalid pattern
        if ($r.script -and $r.script -notin $script:KitCommandScripts) { throw "commandRules '$id': script must be one of $($script:KitCommandScripts -join ', ')" }
        foreach ($u in @($r.uses | Where-Object { $_ })) { $null = & $ResolveHint $u }   # a rule may only point at the project's commands
        if (-not (Test-KitPlainAscii $r.message)) { throw "commandRules '$id': message must be plain ASCII without backticks" }
        [ordered]@{
            id     = $id
            mode   = [string]$r.mode
            tools  = $tools
            if     = @($r.if)
            match  = @($r.match)
            unless = @($r.unless | Where-Object { $_ })
            script = if ($r.script) { [string]$r.script } else { $null }
            lines  = @($r.message)
        }
    })
    if ($commandRules.Count -and -not (Test-KitPlainAscii $Rules.commandRetry)) { throw 'rules.json commandRetry must be plain ASCII without backticks' }
    foreach ($rx in @($Rules.ownCalls | Where-Object { $_ })) { $null = [regex]::new($rx) }

    $editStreak = $null
    if ($Rules.editStreak) {
        $es = $Rules.editStreak
        foreach ($t in $es.message, $es.retry) { if (-not (Test-KitPlainAscii $t)) { throw 'editStreak message and retry must be plain ASCII without backticks' } }
        $editStreak = [ordered]@{ minEdits = [int]$es.minEdits; maxKeys = [int]$es.maxKeys; message = $es.message; retry = $es.retry }
    }

    $h = [ordered]@{}
    if ($Comment) { $h['//'] = $Comment }
    $h['version'] = $Version
    $h['sessionStart'] = $sessionStart
    $h['promptMaxLines'] = 2
    $h['prompt'] = $prompt
    $h['skillNudge'] = $skillNudge
    $h['planGate'] = $planGate
    $h['commandRules'] = $commandRules
    $h['ownCalls'] = @($Rules.ownCalls | Where-Object { $_ })
    $h['commandRetry'] = $Rules.commandRetry
    $h['editStreak'] = $editStreak
    $h
}

# hooks.json for runtime A: one registration per event the rules use. Matchers are explicit tool lists; command
# rules get one handler per rule and "if" pattern, with the rule id as the argument (Claude Code starts pwsh only
# for commands that can match).
function New-KitHooksJson {
    param([Parameter(Mandatory = $true)]$Hints, [Parameter(Mandatory = $true)][string]$Description)
    $handler = {
        param([string]$Script, [string]$Argument, [string]$If)
        $h = [ordered]@{ type = 'command' }
        if ($If) { $h['if'] = $If }
        $h['timeout'] = 10
        $cmd = 'pwsh -NoProfile -ExecutionPolicy Bypass -File "${CLAUDE_PLUGIN_ROOT}/hooks/' + $Script + '"'
        if ($Argument) { $cmd += " $Argument" }
        $h['command'] = $cmd
        $h
    }
    $events = [ordered]@{}
    $events['SessionStart'] = @([ordered]@{ matcher = 'startup|resume|clear|compact'; hooks = @(& $handler 'session-start.ps1') })
    if (@($Hints.prompt).Count) { $events['UserPromptSubmit'] = @([ordered]@{ hooks = @(& $handler 'prompt-nudge.ps1') }) }
    if ($Hints.skillNudge) { $events['PostToolUse'] = @([ordered]@{ matcher = 'Skill'; hooks = @(& $handler 'skill-nudge.ps1') }) }
    $pre = @()
    if ($Hints.planGate -or $Hints.editStreak) { $pre += [ordered]@{ matcher = 'Write|Edit|MultiEdit'; hooks = @(& $handler 'pre-edit.ps1') } }
    $rules = @($Hints.commandRules)
    if ($rules.Count) {
        $used = @($script:KitCommandTools | Where-Object { $t = $_; @($rules | Where-Object { $_.tools -contains $t }).Count })
        $handlers = @(foreach ($r in $rules) { foreach ($p in $r.if) { & $handler 'command-rules.ps1' $r.id $p } })
        $pre += [ordered]@{ matcher = ($used -join '|'); hooks = $handlers }
    }
    if ($pre.Count) { $events['PreToolUse'] = $pre }
    ConvertTo-KitJsonText ([ordered]@{ description = $Description; hooks = $events }) 8
}

# LF-only JSON text with one trailing newline (ConvertTo-Json uses CRLF on Windows).
function ConvertTo-KitJsonText($Object, [int]$Depth = 6) {
    ($Object | ConvertTo-Json -Depth $Depth).Replace("`r`n", "`n") + "`n"
}

# The runtime A hook files, as outputs for <plugin>/hooks: kit text behind one GENERATED header line.
function Get-KitRuntimeOutputs {
    param([Parameter(Mandatory = $true)][string]$PluginRoot, [Parameter(Mandatory = $true)][string]$Generator,
          [string]$KitRoot = $script:KitBuildRoot, [string]$KitRel = 'claude-kit')
    $version = Get-KitVersion $KitRoot
    $src = Join-Path $KitRoot 'runtime-a/hooks'
    foreach ($f in Get-ChildItem -LiteralPath $src -Recurse -File | Sort-Object FullName) {
        $rel = $f.FullName.Substring($src.Length + 1).Replace('\', '/')
        $text = [System.IO.File]::ReadAllText($f.FullName, $script:KitUtf8).Replace("`r`n", "`n")
        @{
            Path = Join-Path (Join-Path $PluginRoot 'hooks') $rel
            Text = "# GENERATED by $Generator from $KitRel/runtime-a/hooks/$rel (integration-kit v$version). Do not edit.`n" + $text.TrimEnd("`n") + "`n"
        }
    }
}

# Write the outputs, or with -Check only report them: returns the paths (relative to -Root) that differ.
function Write-KitOutputs {
    param([Parameter(Mandatory = $true)][object[]]$Outputs, [Parameter(Mandatory = $true)][string]$Root, [switch]$Check)
    foreach ($o in $Outputs) {
        $current = if (Test-Path -LiteralPath $o.Path) { [System.IO.File]::ReadAllText($o.Path, $script:KitUtf8).Replace("`r`n", "`n") }
        if ($current -ceq $o.Text) { continue }
        [IO.Path]::GetRelativePath($Root, $o.Path).Replace('\', '/')
        if (-not $Check) {
            New-Item -ItemType Directory -Force -Path (Split-Path $o.Path -Parent) | Out-Null
            [System.IO.File]::WriteAllText($o.Path, $o.Text, $script:KitUtf8)
        }
    }
}
