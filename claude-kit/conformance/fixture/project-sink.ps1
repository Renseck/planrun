# Conformance fixture: a project that stores the hook log line itself (contract/hook-io.md, Log: Write-ProjectHookLog).
# KITFIXTURE_SINK names its file; KITFIXTURE_SINK_THROW makes it fail, so the kit writes its own line.
$HookProject = 'kitfixture'
function Write-ProjectHookLog($Fields) {
    if ($env:KITFIXTURE_SINK_THROW) { throw 'fixture sink failure' }
    [System.IO.File]::AppendAllText($env:KITFIXTURE_SINK, ($Fields | ConvertTo-Json -Compress) + "`n")
}
