# integration-kit: tools/kit.ps1. Edit it in rens-claude-marketplace (kit), not in a project.
# Library behind tools/Invoke-Kit.ps1 and the projects' drift guards: file hashes and the manifest (kit.json),
# vendoring, upgrade comparison and the C1-C9 audit (contract/integration.md). Windows PowerShell 5.1 and pwsh 7;
# the JSON Schema checks need pwsh 7.4+ (Test-Json) and report "skip" otherwise.
# Usage: . <kit>/tools/kit.ps1

$script:KitRoot = Split-Path $PSScriptRoot -Parent
$script:KitUtf8 = New-Object System.Text.UTF8Encoding($false)

# --- Files and the manifest ---------------------------------------------------------------------------
# sha256 of the text with CRLF -> LF: a Windows checkout with core.autocrlf has CRLF in the working tree.
function Get-KitTextHash([string]$Path) {
    $text = [System.IO.File]::ReadAllText($Path, $script:KitUtf8).Replace("`r`n", "`n")
    $sha = [System.Security.Cryptography.SHA256]::Create()
    try { $bytes = $sha.ComputeHash($script:KitUtf8.GetBytes($text)) } finally { $sha.Dispose() }
    -join ($bytes | ForEach-Object { $_.ToString('x2') })
}

# Kit files as forward-slash paths relative to the kit root, ordinal order, without kit.json itself.
function Get-KitFileList([string]$Root) {
    $full = (Resolve-Path -LiteralPath $Root).Path.TrimEnd('\', '/')
    $names = New-Object System.Collections.Generic.List[string]
    foreach ($f in Get-ChildItem -LiteralPath $full -Recurse -File -Force) {
        $rel = $f.FullName.Substring($full.Length + 1).Replace('\', '/')
        if ($rel -ne 'kit.json') { $names.Add($rel) }
    }
    $names.Sort([StringComparer]::Ordinal)
    $names.ToArray()
}

function Read-KitManifest([string]$Root) {
    $path = Join-Path $Root 'kit.json'
    if (-not (Test-Path -LiteralPath $path)) { return $null }
    [System.IO.File]::ReadAllText($path, $script:KitUtf8) | ConvertFrom-Json
}

# Manifest files as an ordinal dictionary path -> hash.
function Get-KitManifestFiles($Manifest) {
    $d = New-Object 'System.Collections.Generic.Dictionary[string,string]' ([StringComparer]::Ordinal)
    if ($Manifest -and $Manifest.files) { foreach ($p in $Manifest.files.PSObject.Properties) { $d[$p.Name] = [string]$p.Value } }
    ,$d
}

# The manifest text for a kit folder (pwsh 7: the marketplace's release step, Invoke-Kit.ps1 manifest).
function New-KitManifestText([string]$Root, [string]$Version) {
    $files = [ordered]@{}
    foreach ($rel in (Get-KitFileList $Root)) { $files[$rel] = Get-KitTextHash (Join-Path $Root $rel) }
    ([ordered]@{ name = 'integration-kit'; version = $Version; files = $files } | ConvertTo-Json -Depth 3).Replace("`r`n", "`n") + "`n"
}

# Problems of a kit folder against its own kit.json: {Path, Status = missing|extra|modified}. None = unmodified.
function Test-KitVendor([string]$Root) {
    $m = Read-KitManifest $Root
    if (-not $m) { return @([PSCustomObject]@{ Path = 'kit.json'; Status = 'missing' }) }
    $files = Get-KitManifestFiles $m
    $present = @(Get-KitFileList $Root)
    $out = New-Object System.Collections.Generic.List[object]
    foreach ($rel in $files.Keys) {
        $full = Join-Path $Root $rel
        if (-not (Test-Path -LiteralPath $full -PathType Leaf)) { $out.Add([PSCustomObject]@{ Path = $rel; Status = 'missing' }); continue }
        if ((Get-KitTextHash $full) -ne $files[$rel]) { $out.Add([PSCustomObject]@{ Path = $rel; Status = 'modified' }) }
    }
    foreach ($rel in $present) { if (-not $files.ContainsKey($rel)) { $out.Add([PSCustomObject]@{ Path = $rel; Status = 'extra' }) } }
    $out.ToArray()
}

# Copy a clean kit into a project folder (vendor or upgrade): every manifest file plus kit.json; files the
# manifest doesn't list are removed. Refuses a source kit that doesn't match its own manifest.
function Sync-KitVendor([string]$From, [string]$To) {
    $bad = @(Test-KitVendor $From)
    if ($bad.Count) { throw "Source kit $From does not match its kit.json: $(($bad | ForEach-Object { "$($_.Path) $($_.Status)" }) -join ', ')" }
    $files = Get-KitManifestFiles (Read-KitManifest $From)
    if (-not (Test-Path -LiteralPath $To)) { New-Item -ItemType Directory -Force -Path $To | Out-Null }
    foreach ($rel in @(Get-KitFileList $To)) { if (-not $files.ContainsKey($rel)) { Remove-Item -LiteralPath (Join-Path $To $rel) -Force } }
    foreach ($rel in @($files.Keys) + 'kit.json') {
        $dst = Join-Path $To $rel
        $dir = Split-Path $dst -Parent
        if (-not (Test-Path -LiteralPath $dir)) { New-Item -ItemType Directory -Force -Path $dir | Out-Null }
        Copy-Item -LiteralPath (Join-Path $From $rel) -Destination $dst -Force
    }
    Get-ChildItem -LiteralPath $To -Recurse -Directory -Force | Sort-Object { $_.FullName.Length } -Descending |
        Where-Object { -not (Get-ChildItem -LiteralPath $_.FullName -Force) } | Remove-Item -Force
}

# Upgrade comparison (/integrate upgrade): the vendored kit against a current one.
# Status: current | upgrade | modified (vendored files differ from their kit.json) | unknown (same version, other
# files: not a released kit) | newer (vendored is newer than this kit).
function Compare-KitVendor([string]$Vendored, [string]$Kit = $script:KitRoot) {
    $vm = Read-KitManifest $Vendored
    $km = Read-KitManifest $Kit
    $local = @(Test-KitVendor $Vendored)
    $vf = Get-KitManifestFiles $vm
    $kf = Get-KitManifestFiles $km
    $added = @($kf.Keys | Where-Object { -not $vf.ContainsKey($_) })
    $removed = @($vf.Keys | Where-Object { -not $kf.ContainsKey($_) })
    $changed = @($kf.Keys | Where-Object { $vf.ContainsKey($_) -and $vf[$_] -ne $kf[$_] })
    $vv = if ($vm) { [string]$vm.version } else { '' }
    $kv = [string]$km.version
    $status = if ($local.Count) { 'modified' }
        elseif ([version]$vv -gt [version]$kv) { 'newer' }
        elseif ([version]$vv -lt [version]$kv) { 'upgrade' }
        elseif ($added.Count + $removed.Count + $changed.Count) { 'unknown' }
        else { 'current' }
    $notes = @()
    $log = Join-Path $Kit 'CHANGELOG.md'
    if ($status -eq 'upgrade' -and (Test-Path -LiteralPath $log)) {
        $take = $false
        foreach ($line in [System.IO.File]::ReadAllLines($log, $script:KitUtf8)) {
            $h = [regex]::Match($line, '^## (\d+\.\d+\.\d+)')
            if ($h.Success) { $take = [version]$h.Groups[1].Value -gt [version]$vv }
            if ($take) { $notes += $line }
        }
    }
    [PSCustomObject]@{ Status = $status; Vendored = $vv; Kit = $kv; LocalChanges = $local; Added = $added; Removed = $removed; Changed = $changed; Notes = $notes }
}

# --- Scaffold (/integrate new) -----------------------------------------------------------------------------
# The template files for a new integration (templates/scaffold.json), with {{name}} {{Name}} {{NAME}} {{owner}}
# {{runtime}} filled in: {Target, Text, Exists}. Write them with -Apply (Invoke-Kit.ps1 scaffold); existing files
# are never overwritten.
function Get-KitScaffold([string]$Project, [string]$Name, [string]$Display, [string]$Owner, [ValidateSet('A', 'B')][string]$Runtime) {
    if ($Name -cnotmatch '^[a-z][a-z0-9-]*$') { throw "Name '$Name' must be a lower-case id (a-z, 0-9, -)" }
    if (-not $Display) { $Display = $Name }
    $t = Join-Path $script:KitRoot 'templates'
    $map = [System.IO.File]::ReadAllText((Join-Path $t 'scaffold.json'), $script:KitUtf8) | ConvertFrom-Json
    $fill = { param([string]$s) $s.Replace('{{name}}', $Name).Replace('{{Name}}', $Display).Replace('{{NAME}}', $Name.ToUpperInvariant().Replace('-', '_')).Replace('{{owner}}', $Owner).Replace('{{runtime}}', $Runtime) }
    foreach ($f in @($map.files | Where-Object { @($_.runtime) -contains $Runtime })) {
        $target = & $fill ([string]$f.target)
        $full = Join-Path $Project $target
        [PSCustomObject]@{
            Target = $target
            Path   = $full
            Text   = & $fill ([System.IO.File]::ReadAllText((Join-Path $t $f.template), $script:KitUtf8).Replace("`r`n", "`n"))
            Exists = (Test-Path -LiteralPath $full)
        }
    }
}

# --- Audit (contract/integration.md) ------------------------------------------------------------------
function Test-KitGlob([string]$Path, [string[]]$Globs) {
    foreach ($g in $Globs) {
        $rx = '^' + [regex]::Escape($g).Replace('\*\*/', '(?:.*/)?').Replace('\*', '[^/]*').Replace('\?', '[^/]') + '$'
        if ($Path -match $rx) { return $true }
    }
    $false
}

# Repository files (git ls-files when it's a work tree, else every file), forward-slash relative paths.
function Get-KitRepoFiles([string]$Repo) {
    $git = Get-Command git -CommandType Application -ErrorAction SilentlyContinue
    if ($git) {
        $files = @(& git -C $Repo -c core.quotepath=false ls-files --cached --others --exclude-standard 2>$null)
        if ($LASTEXITCODE -eq 0 -and $files.Count) { return $files }
    }
    $full = (Resolve-Path -LiteralPath $Repo).Path.TrimEnd('\', '/')
    @(Get-ChildItem -LiteralPath $full -Recurse -File -Force | Where-Object { $_.FullName -notmatch '[\\/]\.git[\\/]' } |
        ForEach-Object { $_.FullName.Substring($full.Length + 1).Replace('\', '/') })
}

function Read-KitJsonFile([string]$Path) {
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) { return $null }
    try { [System.IO.File]::ReadAllText($Path, $script:KitUtf8) | ConvertFrom-Json } catch { $null }
}

# Test-Json validates JSON Schema 2020-12 from pwsh 7.4; under Windows PowerShell 5.1 (or older pwsh) the schema checks report skip.
$script:KitCanValidate = $PSVersionTable.PSVersion -ge [version]'7.4' -and [bool](Get-Command Test-Json -ErrorAction SilentlyContinue)

# Schema errors of a JSON file, "<message> at '<JSON pointer>'" each; none = valid. Only call it when $script:KitCanValidate.
# JsonSchema.Net directly (the library Test-Json uses, 7.0 in pwsh 7.4-7.6): from pwsh 7.6, Test-Json returns False
# for a nested violation without writing an error record, so its records can't be the answer.
function Test-KitJson([string]$Path, [string]$Schema) {
    $null = Test-Json -Json '{}' -ErrorAction SilentlyContinue   # loads JsonSchema.Net
    $s = [Json.Schema.JsonSchema]::FromText([System.IO.File]::ReadAllText($Schema, $script:KitUtf8))
    try { $node = [System.Text.Json.Nodes.JsonNode]::Parse([System.IO.File]::ReadAllText($Path, $script:KitUtf8)) }
    catch { return @("not valid JSON: $($_.Exception.InnerException.Message)") }
    $opt = [Json.Schema.EvaluationOptions]::new()
    $opt.OutputFormat = [Json.Schema.OutputFormat]::List
    $res = $s.Evaluate($node, $opt)
    if ($res.IsValid) { return @() }
    $errs = @($res.Details | Where-Object { $_.HasErrors } | ForEach-Object { $d = $_; $d.Errors.GetEnumerator() | ForEach-Object { "$($_.Value) at '$($d.InstanceLocation.ToString())'" } })
    if ($errs.Count -eq 0) { $errs = @('does not match the schema') }   # never report an invalid file as valid
    $errs
}

function Test-KitSchemaFile([string]$Path, [string]$SchemaName) {
    Test-KitJson $Path (Join-Path (Join-Path $script:KitRoot 'schema') $SchemaName)
}

# C1-C9 for a project with claude-integration.json. Status per check: pass | fail | skip | manual (needs judgement:
# the /integrate skill adds it). -Run executes the declared generator check (C3); without it C3's command is skipped.
# A scenario that needs MCP (an mcp__ entry in its own allowedTools) cannot run with --strict-mcp-config
# (contract/evals.md). One message per such scenario; none = fine. The audit (C8) and the eval runner use it.
function Get-KitScenarioConflicts($Spec) {
    @(foreach ($s in @($Spec.scenarios)) {
        if ($s.strictMcpConfig -and @($s.allowedTools | Where-Object { "$_" -like 'mcp__*' }).Count) {
            "$($s.id): strictMcpConfig together with an mcp__ entry in its own allowedTools"
        }
    })
}

function Invoke-KitAudit {
    param([Parameter(Mandatory = $true)][string]$Project, [switch]$Run)
    $repo = (Resolve-Path -LiteralPath $Project).Path
    $results = New-Object System.Collections.Generic.List[object]
    $add = { param($id, $name, $status, $detail) $results.Add([PSCustomObject]@{ Id = $id; Name = $name; Status = $status; Detail = @($detail | Where-Object { $_ }) }) }
    $at = { param($rel) Join-Path $repo $rel }

    $declPath = & $at 'claude-integration.json'
    $decl = Read-KitJsonFile $declPath
    if (-not $decl) { & $add 'C0' 'claude-integration.json' 'fail' 'missing or not JSON: every integrated project declares itself (templates/claude-integration.json)'; return $results.ToArray() }
    $schemaErr = if ($script:KitCanValidate) { @(Test-KitSchemaFile $declPath 'integration.schema.json') } else { @() }
    if (-not $script:KitCanValidate) { & $add 'C0' 'claude-integration.json' 'skip' 'schema check needs pwsh 7.4+' }
    elseif ($schemaErr.Count) { & $add 'C0' 'claude-integration.json' 'fail' $schemaErr; return $results.ToArray() }
    else { & $add 'C0' 'claude-integration.json' 'pass' "runtime $($decl.runtime), plugin $($decl.plugin), kit $($decl.kit)" }
    $files = @(Get-KitRepoFiles $repo)
    $grep = {
        param($spec)
        $hits = @()
        foreach ($f in @($files | Where-Object { Test-KitGlob $_ @($spec.files) })) {
            $n = @([regex]::Matches([System.IO.File]::ReadAllText((& $at $f), $script:KitUtf8), $spec.pattern, 'Multiline')).Count
            if ($n) { $hits += "${f}: $n" }
        }
        $hits
    }

    # Vendored kit: unmodified, and the same files as this kit when the versions match.
    $kitDir = & $at $decl.kit
    $local = @(Test-KitVendor $kitDir)
    $cmp = $null
    if ($local.Count) { & $add 'K' 'vendored kit unmodified' 'fail' @($local | ForEach-Object { "$($_.Path): $($_.Status)" }) }
    else {
        $cmp = Compare-KitVendor $kitDir
        switch ($cmp.Status) {
            'current' { & $add 'K' 'vendored kit unmodified' 'pass' "integration-kit v$($cmp.Vendored), same files as this kit" }
            'upgrade' { & $add 'K' 'vendored kit unmodified' 'pass' "integration-kit v$($cmp.Vendored); v$($cmp.Kit) is available: /integrate upgrade" }
            'newer'   { & $add 'K' 'vendored kit unmodified' 'pass' "integration-kit v$($cmp.Vendored) is newer than this kit (v$($cmp.Kit)): audit with the newer kit" }
            default   { & $add 'K' 'vendored kit unmodified' 'fail' "integration-kit v$($cmp.Vendored) differs from the released v$($cmp.Kit): $(@($cmp.Changed + $cmp.Added + $cmp.Removed) -join ', ')" }
        }
    }

    # C1 marketplace + plugin + skill.
    $plugin = & $at $decl.plugin
    $mkt = Read-KitJsonFile (& $at '.claude-plugin/marketplace.json')
    $pj = Read-KitJsonFile (Join-Path $plugin '.claude-plugin/plugin.json')
    $skills = @($files | Where-Object { $_ -like "$($decl.plugin)/skills/*/SKILL.md" })
    $c1 = @()
    if (-not $mkt) { $c1 += '.claude-plugin/marketplace.json missing or not JSON' }
    else {
        $entries = @($mkt.plugins)
        if ($mkt.name -ne $decl.name) { $c1 += "marketplace name '$($mkt.name)' is not '$($decl.name)' (each project is its own marketplace)" }
        if ($entries.Count -ne 1 -or $entries[0].name -ne $decl.name -or ([string]$entries[0].source).TrimEnd('/') -ne "./$($decl.plugin)") { $c1 += "marketplace must list exactly one plugin '$($decl.name)' with source ./$($decl.plugin)" }
    }
    if (-not $pj) { $c1 += "$($decl.plugin)/.claude-plugin/plugin.json missing or not JSON" } elseif ($pj.name -ne $decl.name) { $c1 += "plugin.json name '$($pj.name)' is not '$($decl.name)'" }
    $badSkills = @($skills | Where-Object { [System.IO.File]::ReadAllText((& $at $_), $script:KitUtf8) -notmatch '(?sm)\A---\s*\r?\n(?=.*^name:\s*\S)(?=.*^description:\s*\S).*?^---' })
    if ($skills.Count -eq 0) { $c1 += "no $($decl.plugin)/skills/*/SKILL.md" }
    $c1 += @($badSkills | ForEach-Object { "${_}: front matter needs name and description" })
    & $add 'C1' 'marketplace, plugin and skill' $(if ($c1.Count) { 'fail' } else { 'pass' }) $(if ($c1.Count) { $c1 } else { "$($skills.Count) skill(s): $($skills -join ', ')" })

    # C2 plugin version == release version.
    $vFile = & $at $decl.version.file
    $rv = $null
    if (Test-Path -LiteralPath $vFile) { $vm = [regex]::Match([System.IO.File]::ReadAllText($vFile, $script:KitUtf8), $decl.version.pattern, 'Multiline'); if ($vm.Success) { $rv = $vm.Groups[1].Value } }
    $pv = if ($pj) { [string]$pj.version } else { $null }
    & $add 'C2' 'plugin version == release version' $(if ($rv -and $rv -eq $pv) { 'pass' } else { 'fail' }) "release $($decl.version.file): $rv; plugin.json: $pv"

    # C3 generated context: the generator's check passes; runtime A: hints.json and hooks.json are generated.
    $c3 = @(); $c3s = 'pass'
    if ($decl.runtime -eq 'A') {
        foreach ($g in 'hooks/hints.json', 'hooks/hooks.json') {
            $p = Join-Path $plugin $g
            if (-not (Test-Path -LiteralPath $p)) { $c3 += "$($decl.plugin)/$g missing"; $c3s = 'fail'; continue }
            if ([System.IO.File]::ReadAllText($p, $script:KitUtf8) -notmatch 'GENERATED|Generated by') { $c3 += "$($decl.plugin)/$g has no generated marker"; $c3s = 'fail' }
        }
        $hints = Read-KitJsonFile (Join-Path $plugin 'hooks/hints.json')
        if ($hints -and @($hints.sessionStart).Count + 1 -gt 12) { $c3 += "SessionStart $(@($hints.sessionStart).Count) + 1 lines > 12 (G2)"; $c3s = 'fail' }
    }
    if (-not $Run) { $c3 += "not run (use -Run): $($decl.generator.check)"; if ($c3s -eq 'pass') { $c3s = 'skip' } }
    else {
        Push-Location $repo
        try {
            $out = @(& ([scriptblock]::Create($decl.generator.check)) 2>&1 | ForEach-Object { "$_" })
            $code = $LASTEXITCODE
        } finally { Pop-Location }
        if ($code -ne 0) { $c3 += "generator check exit $($code): $(($out | Select-Object -Last 3) -join ' / ')"; $c3s = 'fail' } else { $c3 += "generator check: exit 0 ($($decl.generator.check))" }
    }
    & $add 'C3' 'generated context' $c3s $c3

    # C4 agent contract next to the command docs + non-interactive guard.
    $ac = @(& $grep $decl.agentContract)
    $ni = @(& $grep $decl.nonInteractive)
    $c4 = @("agent contract: $(if ($ac.Count) { $ac -join ', ' } else { 'no match' })", "non-interactive guard: $(if ($ni.Count) { $ni -join ', ' } else { 'no match' })")
    & $add 'C4' 'agent contract + non-interactive guard' $(if ($ac.Count -and $ni.Count) { 'pass' } else { 'fail' }) $c4

    # C5 command rules from evidence: every rule has a real occurrence in the committed fixtures; runtime A replays them.
    $rulesPath = Join-Path $plugin 'rules.json'
    if ($decl.rules) { $rulesPath = & $at $decl.rules }
    $rules = Read-KitJsonFile $rulesPath
    $c5 = @(); $c5s = 'pass'
    if (-not $rules) { $c5 += "rules file missing: $rulesPath"; $c5s = 'fail' }
    else {
        $re = if ($script:KitCanValidate) { @(Test-KitSchemaFile $rulesPath 'rules.schema.json') } else { @() }
        if ($re.Count) { $c5 += @($re | ForEach-Object { "rules.json: $_" }); $c5s = 'fail' }
        $cr = @($rules.commandRules | Where-Object { $_ })
        $fx = @()
        if ($decl.ruleEvidence) { $fx = @((Read-KitJsonFile (& $at $decl.ruleEvidence))) | Where-Object { $_ } }
        if ($cr.Count -and $fx.Count -eq 0) { $c5 += "commandRules without evidence fixtures ($($decl.ruleEvidence))"; $c5s = 'fail' }
        foreach ($r in $cr) {
            $pos = @($fx | Where-Object { $_.expect -eq $r.id }).Count
            if ($pos -eq 0) { $c5 += "rule $($r.id): no occurrence in the evidence"; $c5s = 'fail' } else { $c5 += "rule $($r.id) ($($r.mode)): $pos occurrence(s)" }
        }
        if ($cr.Count) { $c5 += "$(@($fx | Where-Object { -not $_.expect }).Count) negative fixture(s)" }
        $deny = @($cr | Where-Object { $_.mode -eq 'deny' })
        if ($deny.Count) { $c5 += "deny-mode rules: $(($deny | ForEach-Object id) -join ', ') (needs the same correction twice; check the promotion record)" }
        if ($decl.runtime -eq 'A' -and $cr.Count -and $fx.Count) {
            . (Join-Path $script:KitRoot 'runtime-a/hooks/lib/command-rules.ps1')
            $miss = @(foreach ($f in $fx) {
                $cmd = Remove-HookHeredocs ([string]$f.command)
                $hit = @(foreach ($r in $cr) { if (@($r.tools) -contains $f.tool -and -not (Test-HookOwnCall $cmd @($rules.ownCalls)) -and (Test-HookCommandRule $r $cmd)) { $r.id } }) -join ','
                $want = if ($f.expect) { [string]$f.expect } else { '' }
                if ($hit -ne $want) { "fixture '$(([string]$f.command).Substring(0, [Math]::Min(60, ([string]$f.command).Length)))': expected '$want', got '$hit'" }
            })
            if ($miss.Count) { $c5 += $miss; $c5s = 'fail' } else { $c5 += "runtime A matcher replays all $($fx.Count) fixtures" }
        }
    }
    & $add 'C5' 'command rules from evidence' $c5s $c5

    # C6 plan rules.
    $c6 = @()
    if ($rules -and $rules.planRule) { $c6 += "planRule: $($rules.planRule)" }
    if ($rules -and $rules.planRules) { $c6 += "plan-gate: $(@($rules.planRules | ForEach-Object id) -join ', ') on $(@($rules.planGlobs) -join ', ')" }
    & $add 'C6' 'plan rules' $(if ($rules -and $rules.planRule) { 'pass' } else { 'fail' }) $(if ($c6.Count) { $c6 } else { 'rules.json has no planRule' })

    # C7 installer/setup step.
    $inst = @(& $grep $decl.installer)
    & $add 'C7' 'installer registers the plugin' $(if ($inst.Count) { 'pass' } else { 'fail' }) $(if ($inst.Count) { $inst } else { "no match for /$($decl.installer.pattern)/ in $(@($decl.installer.files) -join ', ')" })

    # C8 >= 3 headless evals: >= 2 positive (command, plan or tool check), >= 1 noise; deterministic judges (the schema allows nothing else).
    $evPath = & $at $decl.evals
    $ev = Read-KitJsonFile $evPath
    $c8 = @(); $c8s = 'pass'
    if (-not $ev) { $c8 += "missing: $($decl.evals)"; $c8s = 'fail' }
    else {
        $ee = if ($script:KitCanValidate) { @(Test-KitSchemaFile $evPath 'scenarios.schema.json') } else { @() }
        if ($ee.Count) { $c8 += @($ee | ForEach-Object { "scenarios: $_" }); $c8s = 'fail' }
        $cf = @(Get-KitScenarioConflicts $ev)
        if ($cf.Count) { $c8 += @($cf | ForEach-Object { "scenarios: $_" }); $c8s = 'fail' }
        $sc = @($ev.scenarios)
        $quiet = @($sc | Where-Object { @($_.checks | Where-Object type -eq 'quiet').Count })
        $positive = @($sc | Where-Object { @($_.checks | Where-Object { $_.type -in 'command', 'plan', 'tool' }).Count })
        $c8 += "$($sc.Count) scenarios; noise (quiet): $(($quiet | ForEach-Object id) -join ', '); positive (command/plan/tool): $(($positive | ForEach-Object id) -join ', ')"
        if ($sc.Count -lt 3 -or $quiet.Count -eq 0 -or $positive.Count -lt 2) { $c8 += 'needs >= 3 scenarios with >= 1 noise and >= 2 positive ones'; $c8s = 'fail' }
    }
    & $add 'C8' 'headless evals' $c8s $c8

    # C9 hook runtime: A = the kit's pwsh scripts, B = the tool's own claude hook subcommand.
    $hj = Read-KitJsonFile (Join-Path $plugin 'hooks/hooks.json')
    $cmds = @()
    if ($hj) { foreach ($ev2 in $hj.hooks.PSObject.Properties) { foreach ($g in @($ev2.Value)) { foreach ($h in @($g.hooks)) { $cmds += [string]$h.command } } } }
    $c9 = @(); $c9s = 'pass'
    if ($cmds.Count -eq 0) { $c9 += 'no hooks (allowed: hooks are optional, C1)' }
    $form = if ($decl.runtime -eq 'A') { '^pwsh -NoProfile -ExecutionPolicy Bypass -File "\$\{CLAUDE_PLUGIN_ROOT\}/hooks/[\w.-]+\.ps1"( [\w-]+)?$' } else { '^' + [regex]::Escape([string]$decl.name) + ' claude hook [\w-]+( [\w-]+)?$' }
    $off = @($cmds | Where-Object { $_ -notmatch $form })
    if ($off.Count) { $c9 += @($off | ForEach-Object { "not runtime $($decl.runtime): $_" }); $c9s = 'fail' } elseif ($cmds.Count) { $c9 += "$($cmds.Count) handler(s), all runtime $($decl.runtime)" }
    # The declared conformance list (K6) covers every registered hook: '<hook>' or '<hook>:<feature>'.
    $registered = @($cmds | ForEach-Object { if ($_ -match '/hooks/([\w-]+)\.ps1"|claude hook ([\w-]+)') { if ($Matches[1]) { $Matches[1] } else { $Matches[2] } } } | Select-Object -Unique)
    if ($decl.conformance) {
        $declared = @($decl.conformance)
        $c9 += "conformance declared: $($declared -join ', ')"
        $uncovered = @($registered | Where-Object { $h = $_; -not @($declared | Where-Object { $_ -eq $h -or $_ -like "${h}:*" }).Count })
        if ($uncovered.Count) { $c9 += "registered but not in conformance: $($uncovered -join ', ')"; $c9s = 'fail' }
    } elseif ($registered.Count) { $c9 += 'conformance: every case (no conformance list)' }
    if ($decl.runtime -eq 'A') {
        $src = Join-Path $kitDir 'runtime-a/hooks'
        $stale = @()
        if (Test-Path -LiteralPath $src) {
            foreach ($f in Get-ChildItem -LiteralPath $src -Recurse -File) {
                $rel = $f.FullName.Substring($src.Length + 1).Replace('\', '/')
                $dst = Join-Path (Join-Path $plugin 'hooks') $rel
                $want = [System.IO.File]::ReadAllText($f.FullName, $script:KitUtf8).Replace("`r`n", "`n").TrimEnd("`n")
                $have = if (Test-Path -LiteralPath $dst) { ([System.IO.File]::ReadAllText($dst, $script:KitUtf8).Replace("`r`n", "`n") -replace '\A# GENERATED [^\n]*\n', '').TrimEnd("`n") }
                if ($have -cne $want) { $stale += "$($decl.plugin)/hooks/$rel" }
            }
        }
        if ($stale.Count) { $c9 += "not the vendored runtime A: $($stale -join ', ')"; $c9s = 'fail' } else { $c9 += 'hook scripts = the vendored runtime A' }
        foreach ($x in 'lib/project.ps1') { if (-not (Test-Path -LiteralPath (Join-Path (Join-Path $plugin 'hooks') $x))) { $c9 += "missing $($decl.plugin)/hooks/$x"; $c9s = 'fail' } }
    }
    $c9 += "runtime $($decl.runtime) declared: $(if ($decl.runtime -eq 'B') { 'the project ships a CLI binary' } else { 'no CLI binary of its own; pwsh reference scripts' }) (confirm)"
    & $add 'C9' 'hook runtime' $c9s $c9
    $results.ToArray()
}

function Format-KitAudit([object[]]$Results) {
    foreach ($r in $Results) {
        "{0,-3} {1,-7} {2}" -f $r.Id, $r.Status.ToUpperInvariant(), $r.Name
        foreach ($d in @($r.Detail)) { "            $d" }
    }
    $fail = @($Results | Where-Object Status -eq 'fail').Count
    ''
    "$(@($Results | Where-Object Status -eq 'pass').Count) pass, $fail fail, $(@($Results | Where-Object Status -eq 'skip').Count) skip"
}
