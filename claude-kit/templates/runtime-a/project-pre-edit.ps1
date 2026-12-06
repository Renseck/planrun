# {{Name}}'s analysis for the integration-kit pre-edit hook (claude-kit/contract/hook-io.md, Extension).
# Dot-sourced by pre-edit.ps1 only, and only for plan files (planGlobs) and, with editStreak, for Edit calls.

# plan-gate: $null allows; lines deny once (between the plan rule's message and retry).
function Get-ProjectPlanVerdict($Gate, [string]$Text, $Hints) { }

# edit-streak: the keys of one changed line, each "<old core><char 31><new core>"; none = not a repeated edit.
function Get-ProjectLineKeys([string]$Old, [string]$New) { ,@() }

# edit-streak: one line naming the command that does all remaining edits at once.
function Format-ProjectEditRemedy([string]$Old, [string]$New) { "- '$Old' -> '$New': TODO the {{name}} command" }
