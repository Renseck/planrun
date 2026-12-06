# integration-kit runtime A: hooks/lib/command-rules.ps1. Edit it in rens-claude-marketplace (kit), not in a project.
# Command rules (rules.json commandRules, contract C5), run by command-rules.ps1: what Claude hand-rolls in a Bash or
# PowerShell command instead of one of the project's commands. Matching is regex on the command text, plus named
# scripts for what a regex can't see (SedBulk: a light shell-word split). Heredoc bodies are ignored.

# Drop heredoc bodies (cat > f <<'EOF' ... EOF): their text is data, not commands.
function Remove-HookHeredocs([string]$Command) {
    $out = New-Object System.Collections.Generic.List[string]
    $end = $null
    foreach ($line in $Command.Replace("`r`n", "`n").Split("`n")) {
        if ($end) {
            if ($line.Trim() -ceq $end) { $end = $null }
            continue
        }
        $m = [regex]::Match($line, "<<-?\s*(['""]?)([A-Za-z_][A-Za-z0-9_]*)\1")
        if ($m.Success) { $end = $m.Groups[2].Value }
        $out.Add($line)
    }
    $out -join "`n"
}

# Command segments: the text split on ; && || | & and newlines outside quotes. Quotes stay in the segments.
function Split-HookCommandSegments([string]$Text) {
    $segs = New-Object System.Collections.Generic.List[string]
    $sb = New-Object System.Text.StringBuilder
    $quote = [char]0
    for ($i = 0; $i -lt $Text.Length; $i++) {
        $c = $Text[$i]
        if ($quote) {
            if ($c -eq $quote) { $quote = [char]0 }
            elseif ($c -eq '\' -and $quote -eq '"' -and $i + 1 -lt $Text.Length) { [void]$sb.Append($c); $i++; $c = $Text[$i] }
            [void]$sb.Append($c)
            continue
        }
        if ($c -eq "'" -or $c -eq '"') { $quote = $c; [void]$sb.Append($c); continue }
        if ($c -eq '\' -and $i + 1 -lt $Text.Length) { [void]$sb.Append($c).Append($Text[$i + 1]); $i++; continue }
        if (';|&'.IndexOf($c) -ge 0 -or $c -eq "`n") {
            if ($sb.ToString().Trim()) { $segs.Add($sb.ToString().Trim()) }
            [void]$sb.Clear()
            continue
        }
        [void]$sb.Append($c)
    }
    if ($sb.ToString().Trim()) { $segs.Add($sb.ToString().Trim()) }
    ,$segs.ToArray()
}

# Words of one segment, POSIX-style: '...' literal, "..." with backslash escapes, backslash escapes outside quotes.
function Split-HookShellWords([string]$Text) {
    $words = New-Object System.Collections.Generic.List[string]
    $sb = New-Object System.Text.StringBuilder
    $inWord = $false
    $i = 0
    while ($i -lt $Text.Length) {
        $c = $Text[$i]
        if ($c -eq "'") {
            $j = $Text.IndexOf("'", $i + 1)
            if ($j -lt 0) { $j = $Text.Length }
            [void]$sb.Append($Text.Substring($i + 1, $j - $i - 1))
            $inWord = $true; $i = $j + 1
            continue
        }
        if ($c -eq '"') {
            $i++
            while ($i -lt $Text.Length -and $Text[$i] -ne '"') {
                if ($Text[$i] -eq '\' -and $i + 1 -lt $Text.Length) { $i++ }
                [void]$sb.Append($Text[$i]); $i++
            }
            $inWord = $true; $i++
            continue
        }
        if ($c -eq '\' -and $i + 1 -lt $Text.Length) { [void]$sb.Append($Text[$i + 1]); $inWord = $true; $i += 2; continue }
        if ([char]::IsWhiteSpace($c)) {
            if ($inWord) { $words.Add($sb.ToString()); [void]$sb.Clear(); $inWord = $false }
            $i++
            continue
        }
        [void]$sb.Append($c); $inWord = $true; $i++
    }
    if ($inWord) { $words.Add($sb.ToString()) }
    ,$words.ToArray()
}

# SedBulk: sed -i with an s/// script over two or more files, a glob, files from xargs, or a for-loop variable.
# One sed -i on one file is a targeted edit and stays allowed.
function Test-HookSedBulk([string]$Command) {
    $loop = [regex]::Match($Command, '\bfor\s+(\w+)\s+in\b')
    foreach ($seg in (Split-HookCommandSegments $Command)) {
        $w = Split-HookShellWords $seg
        $k = [Array]::IndexOf($w, 'sed')
        if ($k -lt 0) { continue }
        $viaXargs = [Array]::IndexOf($w, 'xargs') -ge 0 -and [Array]::IndexOf($w, 'xargs') -lt $k
        $inPlace = $false
        $sedScript = $null
        $files = New-Object System.Collections.Generic.List[string]
        for ($j = $k + 1; $j -lt $w.Count; $j++) {
            $t = $w[$j]
            if ($t -eq '-e' -or $t -eq '--expression') {
                if (-not $sedScript -and $j + 1 -lt $w.Count) { $sedScript = $w[$j + 1] }
                $j++
                continue
            }
            if ($t -match '^--in-place' -or $t -match '^-[A-Za-z]*i') { $inPlace = $true; continue }
            if ($t.StartsWith('-')) { continue }
            if (-not $sedScript) { $sedScript = $t } else { $files.Add($t) }
        }
        if (-not $inPlace -or -not $sedScript -or $sedScript -notmatch '^\s*[0-9,$]*s(.).*\1.*\1') { continue }
        $fromLoop = $loop.Success -and @($files | Where-Object { $_ -match ('^\$\{?' + $loop.Groups[1].Value + '\b') }).Count -gt 0
        $glob = @($files | Where-Object { $_ -match '[*?]' }).Count -gt 0
        if ($viaXargs -or $fromLoop -or $glob -or $files.Count -ge 2) { return $true }
    }
    $false
}

# The project's own calls (rules.json ownCalls, e.g. the Bash form that imports the module) are never nudged.
function Test-HookOwnCall([string]$Command, [string[]]$Patterns) {
    foreach ($rx in @($Patterns)) { if ($rx -and $Command -match $rx) { return $true } }
    $false
}

# A rule matches when every match regex hits, no unless regex hits, and its script (if any) agrees.
function Test-HookCommandRule($Rule, [string]$Command) {
    foreach ($rx in @($Rule.match)) { if ($Command -notmatch $rx) { return $false } }
    foreach ($rx in @($Rule.unless)) { if ($rx -and $Command -match $rx) { return $false } }
    if ($Rule.script -eq 'SedBulk' -and -not (Test-HookSedBulk $Command)) { return $false }
    $true
}
