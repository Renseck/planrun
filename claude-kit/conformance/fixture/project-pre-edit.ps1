# Conformance fixture: plan verdict and edit keys (contract/hook-io.md, Extension).
function Get-ProjectPlanVerdict($Gate, [string]$Text, $Hints) { if ($Text.Contains('COLLAPSE')) { 'Verdict: collapsible.' } }
function Get-ProjectLineKeys([string]$Old, [string]$New) { if ($Old.Trim() -cne $New.Trim()) { ,@($Old.Trim() + [char]31 + $New.Trim()) } else { ,@() } }
function Format-ProjectEditRemedy([string]$Old, [string]$New) { "- fix '$Old' -> '$New'" }
