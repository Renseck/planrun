# Decisions

Numbered, never renumbered. A changed decision gets a new number that supersedes the old one;
the old entry stays with a "superseded by" line. Code and docs cite them as `D<n>`.

Agreed between Rens and Claude on 2026-11-24, from two proposals (Rens' "Deterministic Plan
Execution CLI" and Claude's pattern study of six real plans).

## D1 Priorities, and what planrun is

Correctness > execution speed > low memory > predictability > maintainability/extensibility.
planrun is not an agent: it does exactly what the plan says, shows what it cannot do
mechanically, and decides nothing. Rust.

Order superseded by D25.

## D2 Four crates; parsing never executes, execution never parses

`planrun-model` (IR), `planrun-parse` (depends on model), `planrun-exec` (depends on model, **not**
on parse), `planrun-cli`. The crate graph enforces the separation.

## D3 A plan runs only when it parsed and checked without errors

Parse the whole document first; any error means no `Plan`. No partial execution.

## D4 The action set is closed

`WriteFile`, `ApplyPatch`, `ReplaceExact`, `Delete`, `Generated`, `RunScript`, `Commit`, `Note`,
`Manual`. Formats vary, actions don't. Adding one is a cross-cutting change (extending.md §4).

## D5 Phases are metadata

One plan file is one phase in every real plan. `PlanMeta::phase`, not a tree level.

## D6 Normalize the plan once

At load: strip a BOM, CRLF/CR → LF. Every span, fence body and line number refers to the
normalized text.

## D7 RepoPath is the only path in an action

Relative, forward slashes, no `..`/`.`/empty segments, no drive letter, no backslash, no NUL.
Symlink escapes are refused by the workspace at write time. Nothing outside the repository is
written except under `.git/planrun/` and the OS temp directory.

Amended by D42 (wildcards), D51 (Windows-reserved spellings), D52 (pre-images in the object
database, the writer's temp file), D83 (`planrun update` writes its own install directory) and
D106 (the scratch area, and the plan `planrun generate -o` writes).

## D8 Formats are data first; built-ins are specs too

Three extension levels: TOML spec (no rebuild) → recognizer kind (Rust) → Format (Rust). The
built-in formats are TOML specs embedded in the binary, so user formats take the same path.

## D9 Dependencies

Each dependency is justified here; add none without a line.

| Crate | Why |
|---|---|
| `pulldown-cmark` | CommonMark with byte offsets; correct nested-fence handling |
| `regex` | spec patterns; linear time, no backtracking blow-ups |
| `serde`, `toml` | format specs; `.planrun/config.toml` (planrun-exec, D96) |
| `serde_json` | the journal (JSONL); the release description `planrun update` reads (D83) |
| `thiserror` | error types |
| `sha1_smol` | git blob ids in-process: the `blob-chain` check from a created file's contents (planrun-parse only; planrun-exec asks `git hash-object`, D56) |
| `similar` | showing diffs of overwrites and replacements. **Not** for applying patches (D20) |
| `clap` | arguments |
| `annotate-snippets` | diagnostics with source context |
| `insta` (dev) | golden snapshots of the IR |
| `sha2` (Phase 1) | the plan fingerprint (SHA-256) |
| `ratatui` | the TUI's layout and widgets (planrun-tui only, D92) |
| `crossterm` | the TUI's terminal: raw mode, the alternate screen, key events (planrun-tui only, D92) |
| `unicode-width` | the TUI's cell widths, and the test that pins its glyphs to one cell (planrun-tui only, D89) |

Rejected: `rusqlite` (D18), `tracing` for now (the journal is the record),
`similar` as a patch engine (D20), `windows-sys` and `libc` for the process tree (D64), `dialoguer`
(D74: it refuses a stdin that is not a terminal), `ctrlc` (D73: it brings `nix` and
`windows-sys`), `ureq`, `reqwest`, `self_update`, `self-replace`, `zip` and `flate2` for
`planrun update` (D83: curl and tar do it, like git, with no TLS stack in the build).

Amended by D56 (no `sha1_smol` in planrun-exec), D64 (the hand-declared process-tree calls), D73
(`ctrlc` rejected), D74 (`dialoguer` dropped), D83 (`serde_json` in planrun-cli; the update
crates rejected), D92 (the TUI's crates, in planrun-tui only) and D96 (`toml` in planrun-exec).

## D10 Line endings of written files

Created files: as in the plan (LF). Overwrite and `ReplaceExact`: keep the target's existing
convention unless `.gitattributes` says `eol=lf`; `before` is matched in LF space. Patches: through
`git apply` unchanged.

Amended by D54 (attributes, files without or with mixed line endings).

## D11 Prose never passes a script on its own

`Expected: all pass` is mapped to an exit expectation, checked, and then shown for confirmation.
Only fenced summary lines and exit codes pass automatically.

Amended by D66 (the matching rules, what else asks).

## D12 Expected failures are skipped by default

A verification expected to fail (TDD "verify it fails", `Expected: build error`) is recorded in
the IR and skipped; `--run-expected-failures` runs it. Rens sees these failures in the IDE.

Amended by D67 (Verify scripts only).

## D13 Policy classes

Read < Build < Modify < Destructive; a script takes the highest class of its commands; unknown
commands are Destructive. Defaults: file actions automatic; Build/Modify ask; Destructive needs a
typed `yes`; Manual always waits.

Amended by D68 (the classifier, a built-in allowlist) and D69 (`--auto`, Read asks too).

## D14 Resume checks the disk, never the journal alone

An action recorded `Running` or `Done` is re-examined: postimages present → done; preimages
present → not done; otherwise the user decides.

Amended by D77 (resume, per action kind).

## D15 Line prompts first

`dialoguer` and plain output keep cargo's output in the terminal's scrollback. A ratatui TUI can
come later behind the `Ui` trait.

Amended by D74 (line prompts on std, without `dialoguer`) and D84–D92 (the TUI,
docs/tui-design.md).

## D16 Real plans stay local

The six real plans contain customer and internal details. They live in `tests/corpus/local/`
(git-ignored) and are parsed by an `#[ignore]`d test. Committed tests use synthetic plans.

## D17 The patch ceremony is absorbed

The `git apply "$env:TEMP\….patch"` / `Remove-Item` block after an exact diff is never run:
planrun applies the patch itself. There is no `--verbatim` mode.

## D18 The journal is JSONL in `.git/planrun/`

One writer, sequential, a few hundred records per plan: SQLite adds a C dependency and a binary
file nobody can read when it matters. JSONL is appendable, crash-tolerant (a torn last line is
dropped), and readable. Inside `.git/` so `git status --porcelain` stays empty.

Amended by D76 (one file per plan, the records, when they are synced).

## D19 Windows first

Every real plan is PowerShell 7 on Windows. Linux (pwsh and bash) is supported and is where CI
can run.

Amended by D83 (CI runs the gate on Windows and on Linux).

## D20 Patches are applied by `git apply`

With the patch on stdin, `--whitespace=nowarn`, after `--check`. Same semantics as Rens' manual
runs; exact context; no fuzz. Blob ids from `index` lines are verified before and after.

## D21 Note vs Manual

Prose no recognizer consumed is a `Note` (shown, never blocks). An unconsumed fence, prose that
matches a format's manual markers, and edits described in prose are `Manual` (always blocks).

## D22 Commits are gated twice

The plan's commit script runs as written (it may gate itself on `$gate`), and planrun runs it only
when every verification of the task passed or was skipped by policy (D12).

Amended by D75 (the commit gate, a question of its own).

## D23 File actions are transactional per step

All file actions of a step, up to the next non-file action, are validated in memory before any is
written; pre-images are stored in the git object database first; writes are temp-file + rename.

Amended by D52 (the virtual tree, the writer) and D53 (prepare, then commit).

## D24 One persistent session per shell kind per run

Variables and the working directory persist across blocks (`$gate`, `$P2`), as in Rens' terminal.

Amended by D60 (the protocol, and how a session differs from the terminal).

## D25 Maintainability/extensibility ranks second

Supersedes D1's order; the rest of D1 (not an agent, Rust) stands.
Correctness > maintainability/extensibility > execution speed > low memory > predictability.
Reason: new plan styles keep arriving, so planrun is only valuable if adding one stays cheap
and safe; speed and memory rarely decide anything, because cargo, npm and dotnet dominate
wall time.

Decisions D26–D40 were agreed on 2026-11-24 at the start of P2, from the review of the three
hand-written formats against their real plans.

## D26 The file operation decides Create or Overwrite

A lead that says create writes with `Create`, one that says replace writes with `Overwrite`,
whatever the manifest says: Create refuses an existing target at preflight (P3), so the op
deciding is safe. Only the `write` op takes the mode from the manifest. Where a task has a
manifest and its entry disagrees with the op (Create on a Modify/Rewrite/Delete entry, Overwrite
on a Create/Delete entry), `manifest-write-mode` is an error, in every format.

## D27 Optional manifests; `Generated` entries

`[outline.manifest] required` (default true) lets a format have tasks without a Files list; the
manifest checks skip such a task. The marker may capture `change` for formats whose items are
bare paths. `ChangeKind::Generated` is a manifest change of its own (a model variant, not an
action kind, so D4 does not apply): a generated entry needs no action, and `show` reports it
as generated.

## D28 A shell fence runs only behind a run lead in hand-written formats

`script` takes `leads` (regexes over the paragraph directly before the fence) and `first_block`
(the fence is the first block of a written step). With `leads` set, the kind claims a fence only
when one of the two holds; any other shell fence falls to the fallback, `Manual(Unrecognized)`.
`first_block` never applies to the implicit first step, so never to the block right after a
manifest. A body intent (`git commit` in the body) never qualifies a fence on its own: a plan
can create a script file whose contents contain git commands. Reason: hand-written plans put
file contents and code to insert in shell fences behind prose that no recognizer can reliably
name; unguarded, `script` would execute them. The assay spec sets no `leads` and is unchanged.

In a step whose boundary is kept (D46), the boundary label is the step's first block, so
`first_block` never matches there: a fence directly after a kept label runs only when the
label itself matches one of `leads`.

## D29 Script intents by lead; no `preview-apply` kind

An `intents` row of `script` matches the body, the lead paragraph, or both (`body`, `lead`).
`leads` decides whether the kind claims a fence; the per-intent `lead` decides which intent a
claimed fence gets. Preview/apply pairs need nothing more, so the `preview-apply` kind is
dropped.

## D30 Step marks replace the `expected-failure-step` kind

A recognizer cannot see a step's title, so the title is matched by the outline:
`[[step_marks]] title = '…', mark = "expected-failure" | "human-check"`.

- `expected-failure`: every `Verify` script of the step (never a commit or a gate) expects
  failure. A script with no expectation or with `any` becomes `Failure`; one that expects success
  is an error, `expected-conflict`.
- `human-check`: every prose `Note` of the step (a paragraph, list item or quote the fallback
  takes) becomes `Manual(HumanCheck)`; rules and tables stay Notes.

## D31 A spec may downgrade only the manifest coverage checks

`[checks]` maps a check code to `error`, `warning` or `off`, and only `manifest-untouched` and
`manifest-undeclared` may appear in it. Any other key is a spec load error, so a user spec can
never switch off a safety check: `manifest-write-mode` and every outline and recognizer error
stay errors in every format. Reason: in hand-written plans, prose edits (Manual) and scripts
(`replace`) change declared files, and manifests name ranges and globs.

## D32 Paths resolved from the manifest

Deterministic and only against the task's own manifest:

- In a manifest item, a `:lines` token adds lines to the path before it (every format).
- `[outline.manifest] siblings = true`: a token without `/` after a token with a directory is a
  file in that directory. Opt-in, because `crates/x/src/a.rs`, `Cargo.toml` in one item would
  otherwise mean `crates/x/src/Cargo.toml`.
- A recognizer parameter `file_name_from_manifest`: a lead path without `/` that is not itself
  an entry resolves to the one entry with that file name, when that entry was written in full
  (not a sibling). Otherwise the path stays as written.
- `before-after` parameter `infer_path`: a lead with no path takes the task's one entry that is
  not Test, Generated or Delete. Never for writes. With none or several, the lead and its fences
  are `Manual(ProseEdit)`.

Each resolved path carries its `PathOrigin`, and `show` marks it.

## D33 The DevReady `**Commit:** \`msg\`` line is Manual

`Manual(HumanCheck)` carrying the message. planrun synthesizes no commit and never runs
`git add -A`. P5 shows `git add -- <paths>; git commit -m "<msg>"` as a suggestion only when every
manifest path of the task is literal (no glob, range, sibling or unresolved file name);
otherwise it shows the message alone.

## D34 Inline edits are Manual for now

`Edit: \`a\` → \`b\``, `Old: \`a\`` / `New: \`b\`` and similar one-line edits become
`Manual(ProseEdit)`: code spans lose whitespace. Revisit after dogfooding.

## D35 Comment expectations in DevReady scripts

A `script` parameter `line_expect` (a regex over each line) turns trailing comments such as
`# feature/p2-tooling` into one prose expectation per fence: exit `Unknown`, confirmed (D11).
DevReady only. A fence that also has an `Expected:` after it is `expected-twice`.

Superseded in part by D48: an `Expected:` sentence or list after such a fence extends its
expectation instead of being `expected-twice`.

## D36 Imperative prose

Per-format `manual_markers` and `human-check` step marks catch the instructions that would
otherwise be Notes (D21). Each phase plan lists, by file, task and step, the imperative Notes
that remain in the real plans, so every slip is a recorded choice.

## D37 Outline fixes

- A manifest's items end at the first step boundary: a list-item step right after the manifest
  is in the same CommonMark list, and is a step, not an item.
- A heading that matches the task rule is a task; only a heading that is no task, at or above
  `tasks_end_level`, ends the tasks. A task heading after that end is an error, `task-after-end`:
  it would otherwise be text that never runs.

## D38 An expectation after a Manual joins it

An `Expected: …` sentence directly after a `Manual` (an `sql` fence, a fence no lead claimed)
becomes part of that Manual's text, instead of `expected-without-script`. After a `Note` it stays
an error.

## D39 `run-line` names its shell

Each `run-line` recognizer has a `shell` parameter; there is no format default. pwsh for the
superpowers format: its run lines share no variables with its bash commit fences (D24).

## D40 Target for DevReady plans

They are written for an agent (probes, conditional branches, "record"). The target is zero errors
and honest Manual coverage, not automation. P2 is split: P2a builds the schema, the kinds and the
superpowers and before-after formats; P2b the devready format on the same schema.

Decisions D41 onwards were agreed on 2026-11-25 at the start of P2b, from the review of the
devready format against its two real plans.

## D41 Pattern manifest entries

A Files item may name a set of files instead of one: a glob (a token with `*`, `?` or `{`) or
a range (an en dash between two code spans, `` `dir/0001`–`0007_*.sql` ``). Each is one manifest
entry whose target is a `PathPattern`, not a `RepoPath`: `ManifestEntry.path` is a
`ManifestPath`, either a file or a pattern.

- Ranges are found in the item text before `path_list` splits it, in every format, like the
  `:lines` tokens. A spec's `path_list` therefore never lists the en dash.
- Globs: `*` matches any run of characters except `/`, `?` one character except `/`,
  `{a,b}` either alternative. `**`, nested or unbalanced braces are `manifest-item`.
- A range `dir/A`–`B` names the files of `dir` whose name `f` has `A <= f` and, when `B` has
  no wildcard, `f <= B`. When it has one, with `B0` the part of `B` before its first wildcard:
  `f` has at least `|B0|` characters, its first `|B0|` characters are `<= B0`, and the rest of
  `f` matches the rest of `B` as a glob. Comparisons are by character. `B` may repeat `dir`;
  a `B` in another directory, or a wildcard in `A`, is `manifest-item`.
- A pattern is repository-relative as written and never resolved: a pattern relative to a
  subdirectory, or one with prose in it, matches nothing (at worst a `manifest-undeclared`
  warning).
- `manifest-undeclared` accepts a path a pattern entry matches; `manifest-untouched` counts a
  pattern entry as touched when any action path matches it. The write-mode check uses the
  entry's change as for a file.
- A pattern is never a candidate for `file_name_from_manifest` or `infer_path`, and never a
  write target (D42). D33 counts it as non-literal.
- P3 preflight skips the existence checks for pattern entries (architecture.md §6.1).

Handover P2a→P2b open item 1 proposed a `PathOrigin` for patterns; a target type of its own
was chosen instead, so "no write targets a wildcard" is a property of the types.

Amended by D96 (discovery globs, which allow `**`; manifest globs still refuse it).

## D42 RepoPath refuses wildcards

Amends D7: a `RepoPath` also refuses `*` and `?`. Both are invalid in Windows file names
(D19), and a path with one is a pattern (D41). A lead that names such a path is `bad-path`.

Amended by D51.

## D43 Inline Files clauses

A manifest may be written inside its marker paragraph: ``**Files:** create `a`; modify `b`.``

- The marker regex captures `items`. When that capture takes part, the paragraph holds the
  manifest and no list items are taken after it; a list at the marker's depth right after it is
  `manifest-item`. When the marker matches without `items`, list items are taken as before.
- `clause_list` splits `items` into clauses; each clause is matched by the same `item` regex as
  a list item. A clause with a code span that does not match is `manifest-item`.
- Text that declares nothing (a clause without a code span, such as "regenerate the README
  examples", and the text after the `items` capture) is not dropped: it is shown in place at the
  start of the task's intro step, as a `Note`, or as `Manual(Marked)` when it matches a manual
  marker. Coverage counts the marker paragraph once, as manifest. Each phase plan lists these
  leftovers with its imperative Notes (D36).

## D44 A change per path

`[outline.manifest] path_change` is a regex over the text right after a path token (the
separator up to the next token, or the rest of the item after the last one). Its `change`
capture, mapped through `changes`, overrides the change of that one path. The values are
therefore `ChangeKind`s and D26 stays strict: a wrong mapping is a loud `manifest-write-mode`,
or a preflight error in P3. Precedence: path > item > marker. A note binds to the path directly
before it; in the real plans no multi-path item has a note meant for the whole item.

Handover P2a→P2b open item 2 proposed mapping the "(full replacement)" note at item level. In
the real plan that note follows the first of six paths in one item; at item level the five new
files would become Rewrite entries and their create leads `manifest-write-mode` errors. The
item-level mapping was dropped for this rule.

## D45 Bare file names without siblings

Amends D32. With `siblings` off, a token without `/` that follows a token with a directory in
the same item (or clause) gets `PathOrigin::Bare`: its path stays as written, and its location
is unknown.

- `file_name_from_manifest` and `infer_path` never resolve to a Bare entry. For `infer_path`, a
  Bare entry still counts as one of the task's editable entries: dropping it would turn an
  ambiguous task into a confident guess.
- A Create-mode write (op `create`, or `write` resolved to Create) whose path equals a Bare
  entry is `Manual(AmbiguousPath)`, not a write. A Modify or Rewrite on a Bare entry stays an
  action: P3 preflight catches a wrong target.
- D33: a Bare entry is not literal, so the commit suggestion shows the message only.
- `show` marks Bare entries. `AmbiguousPath` is produced only by this rule; it is not a
  `manual-prose` reason.

## D46 Step labels that stay in their step

`[[outline.steps]] keep = true`: the boundary block is the first block of its step instead of
being consumed by the outline. Hand-written plans put the step's lead in its label
(``**2a.** `p`, edit 1 (old → new):``, ``**Verify:** `cmd` → …``, ``**Commit:** `msg` ``), and
recognizers see it only when it stays. A kept label no recognizer takes is a `Note`. With
`keep`, `first_block` cannot match in that step (see D28): only `leads` decide which fence after
a label runs.

## D47 `Expected:` with a list

`expected-prose` with `list = true`: a lead paragraph (``^Expected(?: \([^)]*\))?:$``) and the
list right after it are one prose expectation (D11: always confirmed). The list is the list
items at the lead's depth and, nested in them, paragraphs, list items and `text` fences; any
other block (a shell fence above all) ends it and goes through recognition as usual. A step
boundary ends it too. The exit table reads the whole text. A lead with no list after it is
`missing-block`. After a Manual, the lead and its list join the Manual (D38). The lead
`Expected and recorded:` is not a list lead: its items are instructions, not expectations.

## D48 A sentence after comment expectations extends them

Supersedes D35 in part. An `expected-prose` (plain or `list = true`) directly after a script
whose only expectation is its comment lines (`line_expect`) extends that expectation instead of
being `expected-twice`. The exit status comes from the sentence's exit table; the comment lines
and the sentence stay two labelled parts (`comments`, `prose`), so the confirmation (D11) shows
which is which. An `expected-block` there is still `expected-twice`, and so is a second
`Expected:` after one script. The body always runs unchanged: a comment that is a remark, or a
`#` inside a string, only adds text to what is shown for confirmation.

## D49 Numbered edit series

`before-after` parameter `series`: a regex with an `n` capture that reads the edit number of a
lead paragraph. A lead without a path whose own `n` capture is at least 2 continues the series
when the action directly before it in the same step is a ReplaceExact whose lead paragraph has
number `n - 1`: it edits that path, with `PathOrigin::PreviousEdit`.

- Any action in between (a Note included) breaks the series. A chain is fine: edit 3 continues
  the edit 2 that got `PreviousEdit`.
- A continuation is tried before `infer_path`, and only on leads without a path. D32's
  `infer_path` rule is unchanged.
- The spec load refuses `series` on a lead that does not capture `n`.
- The previous edit's number is read from its lead paragraph by `series`, because a
  recognizer cannot see another recognizer's captures (recognizers are pure and independent,
  extending.md §5); the edit with the path is usually matched by another recognizer instance.

Amended by D59 (a leading word names the file).

Decisions D50 onwards were agreed on 2026-11-25 at the start of P3, from the review of the
execution design (workspace, git, dry run) against the IR that P2 left.

## D50 Unscoped file actions are confirmed

A file action (WriteFile, ApplyPatch, ReplaceExact, Delete) is scoped when its task has a
manifest and either a file entry equal to its path whose origin is not Bare, or a pattern entry
that matches it (D41). Any other file action is unscoped: in a task without a manifest
(`required = false`), at a path no entry covers (`manifest-undeclared` downgraded, D31), or at
a path only a Bare entry names (D45).

- An unscoped file action never runs automatically: the runner shows its op, path, PathOrigin
  and plan line and asks, whatever `--auto` says. Preflight checks it like any other action;
  the dry run reports it as "would ask". P3 computes scope; P5 adds the prompt.
- An action is Bare-targeted when some Bare file entry of its task equals its path. A
  Bare-targeted WriteFile Overwrite or Delete is `path-ambiguous`, a preflight error in every
  format: nothing in the action confirms the target, where an ApplyPatch has `pre` and a
  ReplaceExact has "`before` exactly once". A Bare-targeted ApplyPatch or ReplaceExact stays an
  action; it is unscoped, and a missing target is `target-missing` with the D45 hint. A path
  with both a Written and a Bare entry is scoped and Bare-targeted at once: conservative, and
  loud.
- Paths resolved by D32 and D49 (FileName, OnlyEntry, PreviousEdit) are scoped: each resolves
  only to an entry written in full.
- Scope and Bare-targeting are `Manifest` methods in planrun-model, used by parse (D45's
  `Manual(AmbiguousPath)`) and exec alike. Scope is computed from the IR, never read from a
  spec: no format spec, `[checks]` entry or `--auto` value switches D50 off (as D31).

Actions never carry `PathOrigin::Bare`: the manifest sets it on entries only, and a lead that
names a bare file name resolves to `Written`. So the rule is keyed on the manifest, not on the
action's origin.

## D51 RepoPath refuses Windows-reserved spellings

Amends D7 and D42. Besides absolute paths, `..`, `.`, empty segments, backslashes and
wildcards, `RepoPath` refuses, as `bad-path` in `check`:

- `:` anywhere (an NTFS alternate data stream: `a.rs:x`), `<`, `>`, `"`, `|`, and the control
  characters 0x00–0x1F;
- a segment that equals `.git` after ASCII case-folding and stripping trailing dots and spaces
  (`.GIT`, `.git.`, `.git `), and its 8.3 alias `git~1` (CVE-2014-9390): a plan never writes
  into a git directory, hooks above all;
- a Windows device name as a segment, with or without an extension, in any case: `con`, `prn`,
  `aux`, `nul`, `com0`–`com9`, `lpt0`–`lpt9`, the superscript forms `com¹`–`com³` and
  `lpt¹`–`lpt³`, `conin$`, `conout$`;
- a segment that ends in a dot or a space.

`.gitattributes`, `.gitignore` and `.gitmodules` stay writable.

## D52 The virtual tree, pre-images and the writer

Amends D7 and D23; corrects architecture.md §6.2 and §7.

- **Virtual tree.** A temporary index file and object directory in a fresh directory under the
  OS temp directory, with the repository's objects as alternates. Its git calls get
  `GIT_INDEX_FILE`, `GIT_OBJECT_DIRECTORY` and `GIT_ALTERNATE_OBJECT_DIRECTORIES` on their own
  `Command`; no other git call inherits them, and nothing in the repository is written. A path
  is seeded from the working tree on first use (`hash-object -w --path`). The tree tells apart
  a path not seeded yet, one absent on disk, one deleted in this run, and one whose state a
  script that did not run may have changed (dry run, D55). Patches are applied to it with
  `git apply --cached` (D20 holds: git applies them), so preimage and postimage ids are
  compared in git's normalized space, with every filter and `autocrlf` applied by git.
- **Path identity.** With `core.ignorecase=true`, paths are compared case-insensitively in the
  virtual tree and within a step: two spellings of one path in a run are `path-collision`. A
  plan path whose existing segments differ in case from the disk is `path-case`.
- **Pre-images** of every path a step changes are stored in the repository's object database
  with `git hash-object -w --no-filters` (the exact bytes, CRLF and untracked files included)
  before anything is written. This id differs from the filtered blob id the checks use.
- **The writer.** Every write goes through one writer, which resolves the path first: the
  deepest existing ancestor, canonicalized, must equal the repository root plus the same
  segments, compared exactly. That refuses symlinks, junctions, 8.3 short names and case
  mismatches. Directories a write needs are created one segment at a time, each checked. The
  contents go to `.planrun-<random>.tmp`, created with `create_new` in the target's directory;
  the parent is checked again directly before the rename, and the rename replaces the target
  (a symlink placed there is replaced, never written through). The temp file is the one thing
  besides the plan's own writes that appears in the working tree, and only until the rename.
- **What is not closed:** a parent directory swapped for a link between the second check and
  the rename. planrun is no defence against a process racing it in the same tree.
- Status calls run as `git --no-optional-locks status --porcelain -z`, so even they leave
  `.git/index` alone.

## D53 A step transaction is prepare, then commit

Amends D23.

- **prepare** validates a step's file actions on a virtual tree seeded from the disk, stores
  the pre-images, and builds every post-image there: patches with `git apply --cached`, the
  other actions as D54 bytes (`hash-object -w --path`). It returns a `PreparedStep`: per path
  the pre-image id (or "absent"), the post-image bytes (or "delete"), and the directories it
  will create. The bytes of a patched file are `git cat-file --filters --path=<p> <blob>`, the
  same conversion to the working tree that `git apply` uses.
- **commit** writes the prepared post-images with the one writer (D52), in order. It first
  hands the `PreparedStep` to a write-ahead recorder; it cannot write without one. P5's recorder
  is the journal; a real run without that record is not allowed. P3's CLI has only `--dry-run`,
  so nothing in P3 commits outside the tests.
- **Rollback:** an error during commit restores every path already written from its pre-image
  (exact bytes), removes files it created and the directories it created (deepest first, when
  empty), and reports any path it could not restore.
- **The index:** a `Delete` with `via_git` also removes the path from the index, as one
  `git update-index --force-remove` call after every working-tree write succeeded. It is the
  last effect of the step and writes the index once, under git's lock: it either happens whole
  or not at all, and when it fails the working-tree writes are rolled back.
- `ActionHandler` gets `simulate` (the dry-run behaviour of extending.md §4) and no per-kind
  write: writing is the transaction's job.

## D54 Line endings of written files, refined

Amends D10. For an Overwrite and a ReplaceExact target, in this order:

1. An `eol` attribute (`lf` or `crlf`) decides. `-text` (or `binary`) means the bytes are used
   unchanged: an Overwrite writes the plan's bytes, a ReplaceExact matches raw bytes.
2. Otherwise the file decides: CRLF when it has at least one CRLF and no bare LF, LF when it
   has at least one LF and no CRLF.
3. A file with no line ending at all (empty, or one line): git's checkout convention for that
   path (`core.eol`, `core.autocrlf`, attributes), found by converting a one-line blob with
   `git cat-file --filters --path=<p>`. That is what a fresh checkout would produce.
4. Mixed: an Overwrite uses the checkout convention (the whole file is replaced); a ReplaceExact
   is `eol-mixed`, a preflight error, because a one-line edit must not rewrite every line
   ending in the file.

`before` is matched in LF space (D10). Created files stay LF. Attributes are read once, at the
start of a step; a step that writes `.gitattributes` changes the attributes of later steps
only, and the report says so.

## D55 The dry run

- It parses, checks, and preflights against one virtual tree carried across every task of the
  run, so a task sees the files the tasks before it wrote. Commits are not run; the dry run
  assumes each task's commit happens.
- Real dirt is checked once, at the start, for the paths every task of the run touches: a dirty
  or untracked touched path is `path-dirty` (an error); other dirt is a warning.
- Scripts are not run, and neither are Manual steps (a prose edit changes a file by hand). Any
  of them can touch any path, so the rule is plain: once a script, commit or Manual that did not
  run comes earlier in the run, a failing file action is a warning, "depends on a step that did
  not run", not a failure, and its path is unknown in the virtual tree from then on; later
  actions on it get the same label. Only failures of the tree's state are downgraded (a missing
  or existing target, a blob or patch mismatch, `before` not unique, `eol-mixed`); a bad path,
  `path-ambiguous` or `write-mode-unknown` stays an error. Every ok after that point assumes
  those steps change no files (`cargo fmt` does). The report says so in its header, and its
  summary counts these warnings. A failure before any of them is a failure. Exit 0 when only
  warnings remain.
- `Generated` is "not checked" (its script did not run), a `Manual` "waits", an unscoped file
  action "would ask" (D50).

## D56 No in-process blob ids in planrun-exec

Amends D9; corrects architecture.md §6.2. planrun-exec has no SHA-1 fast path: knowing that no
filter applies costs about as much as one `git hash-object`, and D25 rules out speculative speed
work. `sha1_smol` stays for planrun-parse's `blob-chain` check only.

## D57 Pre-image objects can be pruned

The pre-images D52 stores are unreachable objects: `git gc` may prune them once they are older
than `gc.pruneExpire` (two weeks by default). P5 decides whether a resume past that window is
detected (the object is gone: the user decides, D14) or whether the objects are pinned (for
example by a ref under `refs/planrun/`). Recorded now, not solved in P3.

Settled by D77: detection, no pin.

## D58 A write without a mode is an error

A `WriteFile` whose mode is still `FromManifest` at a path no manifest entry declares (a task
without a manifest, or an undeclared path where `manifest-undeclared` is only a warning) is
`write-mode-unknown`, a check error in every format. No built-in format produces one: assay
requires a manifest and keeps `manifest-undeclared` an error, and the other formats never use
the `write` op. Where `manifest-undeclared` is already an error on the action, it is reported
once. planrun-exec refuses a `FromManifest` write too, as an error that never prompts.

## D59 An edit series' leading word names its file

Amends D49. A `before-after` lead without a path may capture the word before "edit" as `stem`
(`README edit 2 (old → new):`). The path the lead continues (D49) or infers (D32) must then have
that file-name stem, the file name without its last extension (`README` of `README.md`),
compared exactly; otherwise the series does not continue, and with no other agreeing path the
edit is `Manual(ProseEdit)`. The spec load refuses `stem` on a lead that captures `path`.

Decisions D60 onwards were agreed on 2026-11-25 at the start of P4, from the review of the
shell, expectation and policy design against the IR and the six local plans.

## D60 Shell sessions and their protocol

Amends D24; corrects architecture.md §6.3.

- **One process per session**, started at the repository root with `-NoProfile`
  (`--noprofile --norc`), detached from planrun's terminal (D64). Each block is written to
  `b<n>.tmp` with `create_new` in a run directory and renamed to `b<n>.ps1` or `b<n>.sh`, so
  nothing reads half a block. The run directory is `planrun-shell-<random>` in the OS temp
  directory, created with create-dir semantics (it must not exist), mode 0700 on Unix, and
  removed when the session is dropped. Its path reaches the session in the environment
  variable `PLANRUN_SESSION_DIR`, which the prologue copies and removes: no path ever travels
  over a pipe, so a non-ASCII temp directory works. Block bodies are written unchanged (D48).
- **Blocks get no stdin.** A native command started by pwsh inherits pwsh's own stdin: with
  the protocol on stdin, `git hash-object --stdin` in a block read the protocol and hung. So
  pwsh gets a null stdin, and its `-Command` script is the prologue and a loop at the top level
  that waits for the next block file (a `FileSystemWatcher`, re-checked every 250 ms) and
  dot-sources it inside `do { try { … } catch { … } } while ($false)`; the `do` keeps a block's
  `break` or `continue` inside it. bash keeps its blocks on stdin, one top-level line each:
  `source "<dir>/b<n>.sh" </dev/null`, so a `cat` in a block reads nothing. No function wraps
  `source`: inside a function a block's `declare` would make locals, `$1` would be the temp
  path, and `local` would succeed where the terminal refuses it.
- **The sentinel.** A 128-bit secret per session plus the block's number:
  `__planrun_<secret>_<n>__`, printed on stdout with four fields (`ok`|`threw`|`exit`, the
  status, `errored` as 0 or 1, the working directory as hex of its UTF-8 bytes) and alone on
  stderr. A block ends when both have arrived, so late stderr never leaks into the next block.
  Text before the sentinel on its line is the block's last output line, marked as having no
  final newline. A sentinel for another block, or anything after the defined fields, is
  `Broken`: the session is dead. Block 0 is the prologue's own sentinel; a prologue that prints
  anything or ends otherwise fails the start.
- **Wrapper names** are `$global:__planrun_*` in pwsh, reset before every block, and
  `__planrun_*` in bash; a plan's `$t`, `$s` or `n` is never touched.
- **Output** is kept per line with its stream and a final-newline flag. Order within a stream
  is exact; order across the two streams is arrival order, best effort.
- **The working directory** after each block comes with the sentinel (pwsh
  `$PWD.ProviderPath`; bash `$PWD`, on Windows `pwd -W`, because there `$PWD` is an MSYS path
  and `/tmp` is a mount). P5 can warn when it leaves the repository; the deferred candidate
  (D70) needs it too.
- **pwsh prologue:** `$PSStyle.OutputRendering = 'PlainText'`, `$ProgressPreference =
  'SilentlyContinue'`, `$ErrorActionPreference = 'Continue'`,
  `$PSNativeCommandUseErrorActionPreference = $false`, UTF-8 without BOM for
  `[Console]::OutputEncoding` and `$OutputEncoding`; on Windows `-ExecutionPolicy Bypass` for
  the session process, because a dot-sourced file is a script to the execution policy where a
  line typed in the terminal is not. A block that changes any of these changes later blocks,
  as in the terminal.

Stated differences from Rens' terminal: `$LASTEXITCODE` is reset to 0 before each block (in
the terminal it carries over between commands); a terminating error ends the block (`try`); in
pwsh `$PSScriptRoot` and `$MyInvocation` name the block's temp file; pwsh `exit n` ends only the
block (D61); `GIT_TERMINAL_PROMPT=0` (D62).

Amended by D71 (`builtin` for the wrapper's commands, RemoteSigned).

## D61 How a block ends

`RunStatus` is `Exited(code)`, `Threw` (pwsh), `SessionEnded(Option<code>)`, `TimedOut` or
`Broken(reason)`.

- **pwsh:** `Threw` when a terminating error reached the wrapper's `catch` (a parse error of the
  block included); otherwise `$LASTEXITCODE`, which is 0 when no native command ran. `exit n`
  in a dot-sourced file ends only the block: `Exited(n)`, and the session's variables survive.
- **bash:** `$?` of the `source`. A syntax error in a block ends the block with `Exited(2)`; the
  session survives. `exit n` ends the session: the EXIT trap reports `SessionEnded(Some(n))`, and
  so does `set -e` followed by a failing command. EOF on both streams without a sentinel (a
  block replaced the trap, or `exec`ed) is `SessionEnded(None)`. Nothing restarts a session
  silently; a dead session refuses the next block, and P5 stops.
- **`errored`** (pwsh only; always false in bash): `$Error[0]` is not the same object before
  and after the block (`[object]::ReferenceEquals`). A `$Error.Count` delta stays at 256 once
  `$Error` is full. It never changes the status. Measured in pwsh 7.6:

  | Construct | `errored` |
  |---|---|
  | `-ErrorAction SilentlyContinue` | true |
  | `Write-Error`, a cmdlet error | true |
  | `-ErrorAction Ignore` | false |
  | native `2>$null`, native `2>&1` | false |
  | native stderr, not redirected | false |

  In the six local plans at most 6 of 222 pwsh fences use a silencing probe, all
  `SilentlyContinue`: accepted as noise.

Amended by D71 (the shell gone while its pipes are held) and D81 (a dead session in a run).

## D62 The session environment

A session gets planrun's own process environment minus `BASH_ENV` and `ENV` (bash reads
`BASH_ENV` even with `--norc`) and minus `GIT_LITERAL_PATHSPECS`, `GIT_INDEX_FILE`,
`GIT_OBJECT_DIRECTORY` and `GIT_ALTERNATE_OBJECT_DIRECTORIES`: the git wrapper's and the virtual
tree's variables never reach a plan's commands (a literal pathspec would change what `git add
*.rs` means). It gets `GIT_TERMINAL_PROMPT=0`, so git fails instead of prompting: a stated
difference from the terminal. The tests add the fixture's git isolation (`Fixture::env()`), and
a block's `git config --show-origin --list` shows only the copy's own `.git/config`.

## D63 Which shells run

- **pwsh** is `pwsh` from `PATH`, accepted when a probe reports
  `$PSVersionTable.PSVersion.Major` of 7 or more. Windows PowerShell 5.1 (`powershell.exe`) is
  never used.
- **bash on Windows** is Git for Windows' own: `<root>\usr\bin\bash.exe`, where `<root>` is the
  first of `git --exec-path` and its parents, at most four levels up, that has one (no layout
  below the root is assumed: `mingw64`, `clangarm64`). A probe runs `PATH=/usr/bin:$PATH
  uname -s`, which must report `MINGW…` or `MSYS…`. bash is never taken from `PATH`, where
  WSL's `System32\bash.exe` can come first, and a failed probe never falls back to it.
  `bin\bash.exe` (the launcher) is not used: it costs a process and sets its own environment.
- **`/usr/bin` is prepended** to the session's `PATH` on Windows, as `/etc/profile` would: a
  `--noprofile` Git Bash without Git's `usr\bin` on the Windows `PATH` (the default install)
  finds no `uname`, `cat`, `ls` or `grep`. Only `/usr/bin`, not `/mingw64/bin`: that directory
  depends on the install's layout, and without it `git` in a bash block resolves through the
  Windows `PATH`, the same git planrun itself uses.
- **bash elsewhere** is `bash` from `PATH`, checked with `$BASH_VERSION`.
- **Tests** need both shells when `PLANRUN_REQUIRE_SHELLS` is set; otherwise a missing shell
  skips its tests with a message on stderr (a skipped test counts as passed).

## D64 The process tree, and planrun's only unsafe code

Amends D9 (no crate).

- **Windows:** a job object with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, read back with
  `QueryInformationJobObject` and refused when the flag did not stick. The session is assigned
  right after its spawn and before planrun writes anything to it; a shell starts no child before
  it has a block, so no descendant escapes between the two. When assignment fails (planrun runs
  inside a job that refuses nesting), the session fails to start: there is no session without
  the tree kill. `TerminateJobObject` kills the tree on timeout, and closing the job on drop
  kills what is left, also when planrun crashes. The session is spawned with
  `CREATE_NO_WINDOW`, so it has a console of its own and its `OutputEncoding` cannot change
  the code page of Rens' terminal (tested with `chcp`). Not `taskkill`: it misses descendants
  whose parent has exited, does nothing when planrun crashes, and is found through `PATH`.
- **Unix:** `setsid` in `pre_exec`, so a block that reads `/dev/tty` fails instead of stopping
  a background process group forever; `kill(-pgid, SIGKILL)`, and only while the session
  process has not been waited on, so the group id cannot have been reused.
- **Drop** kills the tree and never waits for the reader threads: a build server (MSBuild
  nodes, VBCSCompiler) inherits the pipes and keeps them open.
- **`unsafe`.** The workspace lint is `unsafe_code = "deny"`; planrun-model, planrun-parse and
  planrun-cli say `#![forbid(unsafe_code)]` at their roots, so the relaxation reaches
  planrun-exec only, and there only `crates/planrun-exec/src/shell/kill.rs` says
  `#![allow(unsafe_code)]`. That module declares the five kernel32 functions and `setsid`/`kill`
  by hand, owns every `unsafe` call, and exposes safe operations (`Tree::spawn`, `Tree::kill`,
  `Tree::wait`, `detach`). `clippy::undocumented_unsafe_blocks` is denied: every unsafe block
  has a SAFETY comment. The hand-written `JOBOBJECT_EXTENDED_LIMIT_INFORMATION` is tested to be
  144 bytes on 64-bit targets, and the read-back flag is tested, so a wrong layout fails a test.
  `windows-sys` would bring hundreds of generated declarations for five functions.

Amended by D71 (PDEATHSIG, `waitid`) and D73 (the interrupt handlers).

## D65 No default timeout yet

A block may run as long as it runs: cargo, dotnet and npm runs are long, and Rens' terminal has
no timeout. `SessionConfig::timeout` exists; the tests use 60 seconds (5 for the timeout test,
which checks that a grandchild dies with the tree, on both platforms). Whether the runner has a
default is a P5 decision.

Amended by D73: still no default timeout.

## D66 Matching a run against its expectation

Amends D11; corrects architecture.md §6.4.

- **Exit:** `Success` is `Exited(0)`; `Failure` is a non-zero `Exited` or `Threw`; `Code(n)` is
  exactly `Exited(n)`; `Unknown` is not checked. `SessionEnded`, `TimedOut` and `Broken` are a
  mismatch whatever was expected, also for a script with no expectation.
- **Summary lines:** each non-blank expected line must match an output line (either stream)
  after the one the line before it matched; the earliest match is taken, which finds a
  subsequence whenever one exists. Only `…` is a wildcard (ASCII `...` is three dots; none of
  the 26 expected text fences of the local plans has one): it matches any run of characters,
  the empty one included; the first literal segment is anchored at the start of the line and
  the last at its end. Normalization, and nothing else: output is split on LF; trailing
  whitespace is stripped from expected and output lines (which removes a CR); ANSI CSI and OSC
  sequences are stripped from output lines. Leading whitespace counts.
- **What asks:** prose (D11) and comment expectations (D35, D48) always ask, labelled apart; an
  exit the plan does not state (no expectation, or `Unknown`) asks when it is not 0 or the block
  threw; `errored` asks when nothing but an exit `Success` or `Unknown` was expected (a
  `Copy-Item` that failed without terminating exits 0). Every confirmation shows `errored`.
  Otherwise the run passes.
- The verdict is `Pass`, `Mismatch` (the exit, and each unmatched line with its line number) or
  `Confirm` (the reasons and `errored`). Skipping is not a verdict: it is decided before the run
  (D67).

## D67 Only Verify scripts are skipped as expected failures

Amends D12. A `RunScript` whose intent is Verify and whose exit expectation is `Failure` is
skipped unless `--run-expected-failures` is given. A Gate, Preview or Apply that expects failure
runs (a skipped Gate would leave `$gate` unset for the commit); a Commit is never skipped;
`Code(n)` is never an expected failure. A skip counts as "skipped by policy" for D22.

## D68 The command classifier is a built-in allowlist

Amended by D123 (one pure static method, `[Convert]::FromBase64String`).

Amends D13; corrects architecture.md §6.5. In the spirit of D31: the classes are built in, no
format spec, `[checks]` entry or flag changes a class, and a runner has one classifier, not one
per format. The tables are Rust constants in `crates/planrun-exec/src/policy/heads.rs`; no
`toml` in planrun-exec.

- **The splitter** (one per shell) walks a script once: statements (newline, `;`, `&&`, `||`),
  pipeline elements (`|`), comments (`#`, pwsh `<# #>`), line continuations; it recurses into
  `( … )`, `$( … )`, `@( … )`, `@{ … }` (hashtable values), script blocks, `$( … )` inside
  double quotes and `@" … "@`, bash backticks, `<( … )`/`>( … )` and unquoted heredoc bodies.
  Single quotes, `@' … '@` and quoted heredoc bodies are data; the heredoc's own command is
  still classified. Keywords are not commands (pwsh `if`, `foreach`, `function`, … at the start
  of a statement; bash `if`, `then`, `do`, `!`, `{`, … before a command); an expression
  statement (`"…"`, `$x`, a number) is Read; an assignment classifies its right side; a function
  body is classified where it is defined, and calling the function by name is unknown.
- **What it cannot take apart with confidence makes the whole script Destructive:** an
  unterminated quote, here-string or heredoc, an unmatched bracket, pwsh `<`, bash `case` and
  `;;`, a command inside `${…}`.
- **pwsh lexing:** `–`, `—` and `―` are parameter dashes; `‘ ’ ‚ ‛` single and `“ ” „` double
  quotes; names, aliases and parameters are case-insensitive, aliases (`rm`, `ri`, `del`, `cp`,
  `mv`, `cat`, `ls`, `cd`, `iex`, `saps`, `iwr`, `irm`, `%`, `?`, …) map to their cmdlet first;
  a `.exe` or `.cmd` suffix is dropped; a path- or module-qualified command is Destructive.
  Parameters match by prefix as pwsh does (`-r`, `-Rec`, `-Recurse:$true`), and splatting
  (`@args`) on a command with a dangerous switch is Destructive. `& name` is classified as
  `name` when `name` is a literal bare command name; `&` with anything else, and dot-sourcing a
  file, are Destructive. A static .NET call is Destructive except on `[IO.Path]`, `[Math]`,
  `[string]` and `[regex]`; an instance call except `Trim`, `Split`, `Replace`, `Substring`,
  `ToString`, `Contains`, `StartsWith`, `EndsWith`, `ToLower`, `ToUpper`. `Add-Type` and
  `New-Object` are unknown.
- **Redirections:** `$null`, `/dev/null` and `NUL` are nothing; a literal relative path without
  `..` is Modify; anything else (absolute, `~`, a variable, a subexpression) is Destructive.
  Operators: pwsh `> >> 2> *> n>` (and the merges `n>&1`), bash `> >> >| &> <> >&file`;
  `Tee-Object -FilePath` is Modify.
- **Nested shells:** `pwsh -File`, `pwsh -c`, `bash <file>`, `bash -c`, `cmd /c`, `source`,
  `eval`, `exec` are unknown, so Destructive; a nested shell's string is never parsed. An
  environment prefix on a bash command (`FOO=1 git status`) is Destructive.
- **git:** options before the subcommand are parsed: `-C <dir>` keeps the subcommand's class;
  `--git-dir`, `--work-tree`, `--exec-path` and any other unknown option are Destructive; `-c
  k=v` is allowed only for `color.*`, `core.quotepath`, `user.name`, `user.email` and
  `advice.*` (aliases, `core.pager`, `core.fsmonitor`, `diff.external`, `core.sshCommand` run
  programs). Unknown subcommands, aliases included, are Destructive. `checkout -b/-B/--orphan`
  and `switch` without `-f`/`--discard-changes` are Modify; `checkout <name>` without `-b` is
  Destructive (the name can be a path), and so are `checkout --`, `-f`, `switch -f`,
  `--discard-changes`, `restore`, `reset --hard/--merge/--keep`, `clean`, `push`, `fetch`,
  `pull`, `stash drop/clear`, `branch -D/-f`, `config --global/--system/--file`. `diff`, `log`
  and `show` with `--output` are Modify, with `--ext-diff` Destructive.
- **cargo, npm, dotnet, go:** options before the subcommand are parsed (`cargo +nightly`,
  `--manifest-path x`); `cargo --config` is Destructive. Build may fetch dependencies into
  caches and ignored directories, so `npm ci` and `dotnet restore` are Build; Modify changes
  tracked files, manifests or lockfiles (`cargo fmt` without `--check`, `fix`, `clippy --fix`,
  `add`, `update`, `remove`, `npm install`/`uninstall`/`update`, `dotnet add`, `dotnet format`
  without `--verify-no-changes`, `go mod tidy`, `go get`); `cargo install`/`publish`/`run`, `go
  install`/`run`, `dotnet run` and `npx` are Destructive. A cargo alias (`cargo xtask`) is an
  unknown subcommand.
- **DevReady** (pwsh table only; the list is from DevReady 1.19.1, `DEVREADY_VERSION`):
  functions whose agent mode is `safe` are Read; `brief { … }` is classified by its block;
  `replace -DryRun` is Read, `replace -All` Modify, `replace` with neither Destructive (it stops
  to ask); `test` and `testfailed` are Build (they run the tests); `killport` is Destructive
  although DevReady calls it safe (it kills a process); `dry-run-only` and `interactive`
  functions are Destructive.
- The local plans' scripts are classified by an ignored test in planrun-cli
  (`local_classes`), whose output stays in the terminal (D16).

Amended by D72 (sed; xtask and repository scripts stay Destructive), D100 (DevReady
classes from the installed module), D101 (repo-file classes for exact repo-script commands) and
D102 (`Import-Module DevReady` is Read).

## D69 `--auto`, and what P4 decides for P5

Amends D13. `--auto` takes `read`, `build` and `modify`; `destructive` is a usage error. Without
`--auto` every script asks, Read ones included. A Destructive script always needs a typed `yes`,
a Manual always waits, a file action outside the manifest's scope always asks (D50), and an
Apply script always asks (it follows its preview), whatever `--auto` says; file actions within
scope run automatically. P4 computes the decision (`Policy::decide`: `Auto`, `Ask(class)`,
`AskUnscoped`, `TypedYes`, `Wait`, `Show`, `Skip`); P5's runner prompts. The dry run shows each
script's class and decision under the default policy ("would ask (Build)", "typed yes
(Destructive)", "skipped: expected failure").

## D70 A script working directory from a run lead is deferred

The P2b candidate (``(run from `$REPO`):`` gives a script its directory) is not built in P4.
The name in the lead is a session value that planrun cannot resolve statically; evaluating it
would run prose as code; and the directory can be outside the repository. (A
`Push-Location`/`Pop-Location` around the block would keep D24 intact, so D24 is no reason.)
Such fences stay `Manual(HumanCheck)` (`manual-prose#run-from`). What it would take later:
`Script.workdir` with `skip_serializing_if`, so no IR snapshot changes; the run-from lead
becoming a script lead; and the directory resolved from the session (D60 reports the working
directory after every block) and checked against the repository root before the block runs.

## D71 Sessions that cannot hang or drift

Amends D60, D61 and D64.

- **The shell gone, its pipes held.** `Session::collect` waits for events in slices of 100 ms.
  Between slices it asks whether the shell itself has exited, without reaping it: on Linux
  `waitid(P_PID, pid, WEXITED | WNOHANG | WNOWAIT)` (std's `try_wait` would reap the shell, and
  D64 allows `kill(-pgid)` only before the reap, when the group id cannot have been reused); on
  Windows a zero-timeout `WaitForSingleObject` on the process handle the tree keeps open. When
  it has, the tree is killed so that a descendant holding stdout or stderr (a build server, a
  background job) lets go, and the block ends as `SessionEnded(None)`. Other Unix systems answer
  "not exited" and keep the P4 behaviour (D19).
- **A block that cannot be written ends the session.** Any I/O error while `ShellSession::run`
  writes or renames `b<n>` kills the session: the shell would wait for that file forever, and
  the next block would be numbered past it.
- **Every command the bash wrapper runs goes through `builtin`:** `source`, `local`, `printf`,
  `pwd`. A plan function of any of those names changes nothing. The prologue's own `unset` and
  `trap` run before any plan code. Not defended: a plan function named `builtin`, or one named
  like the wrapper's `__planrun_*` functions.
- **The shell dies with planrun on Linux.** The `pre_exec` of every session sets
  `PR_SET_PDEATHSIG` to SIGKILL after `setsid`, then compares `getppid()` with planrun's process
  id read before the fork and refuses to start when they differ (the parent died in between).
  The signal follows the thread that spawned the child, so sessions are spawned from planrun's
  main thread. It reaches the shell only, not its descendants (D73). Other Unix systems are out
  of scope (D19). `prctl`, `getppid` and `waitid` are declared by hand in `shell/kill.rs`, with
  SAFETY comments; `siginfo_t` is read only for its first field and its size is tested.
- **`-ExecutionPolicy RemoteSigned`** replaces `Bypass` for the pwsh session on Windows: the
  block files are local and run; a downloaded script a block calls keeps the Mark-of-the-Web
  check of Rens' terminal. A `-ExecutionPolicy` argument sets the Process scope, which outranks
  the user's CurrentUser and LocalMachine settings: a terminal set to Bypass or Unrestricted is
  less strict than the session. A group policy (MachinePolicy, UserPolicy) still wins over both.

## D72 sed is read; xtask and repository scripts stay Destructive

Amends D68.

- **sed** without `-i` is Read only when its script neither writes nor runs anything. The
  script (`-e`, `--expression`, or the first operand) is read command by command with GNU's
  syntax: addresses, `!`, `{ }`, `s` with any delimiter and its flags, `y`, the text of `a`,
  `i`, `c` (continued lines included), labels, `r`/`R`. `w`, `W` and the `s///w` flag are
  Modify; `e` and the `s///e` flag are Destructive; so is `-f`/`--file` (a script the
  classifier never sees), a script with an expansion, an unknown option, and anything the
  reader does not recognise with confidence. `-i` stays Modify.
- **`cargo xtask …` and `pwsh -File <relative path>`** stay Destructive. `cargo test` is Build
  because a test runner is what it is; `xtask` is a general task runner, and a repository script
  can do anything, deploys and releases included. Under `--auto modify` either would run
  unasked. D13 holds: a command whose effect the tables do not know is Destructive. In the six
  local plans these two account for 49 of the Destructive reasons; the question goes to the P6
  handover with the dogfooding data. Amended by D101: Rens' repo file may class an exact
  `pwsh -NoProfile -File <relative path>` line of one repository.

## D73 Interrupts and timeouts

Amends D64 and D65; D9 rejects `ctrlc`.

- **No default timeout** (D65 holds). A hung block is ended by the user: Ctrl-C ends planrun,
  and `resume` goes on from the journal.
- **Windows:** no handler on the normal path. Ctrl-C ends planrun and the job objects
  (`KILL_ON_JOB_CLOSE`) kill every session's tree.
- **Unix:** `setsid` keeps SIGINT and SIGHUP from the sessions, and PDEATHSIG (D71) kills only
  the shell, so a running build would keep writing after planrun died. planrun installs a
  handler for SIGINT, SIGTERM and SIGHUP that does only async-signal-safe things: `kill(-pgid,
  SIGKILL)` for every registered session group (a static array of atomics; a slot is cleared
  before its leader is reaped, as D64 requires), then restores the default action and raises
  the signal again. It is installed with `signal`, not `sigaction`: `struct sigaction` differs
  between architectures and C libraries, and a hand-declared layout would be the riskiest
  declaration in `kill.rs`; glibc's `signal` keeps the handler installed and restarts
  interrupted calls.
- **While the `[o]` shell runs** planrun ignores Ctrl-C, so it reaches the shell and not
  planrun. Windows: a console control handler routine that returns TRUE for Ctrl-C and
  Ctrl-Break while a flag is set. Not `SetConsoleCtrlHandler(NULL, TRUE)`: that attribute is
  inherited by child processes, so the shell and every command started in it would ignore
  Ctrl-C too. Unix: the same flag makes the handler ignore SIGINT.
- **What an interrupt leaves.** It can land anywhere, inside a step's commit too. Resume
  recognises every state it can leave (D77): a step as before, as planned, or mixed (Unknown);
  a journal whose last line is torn (dropped, D76); a writer's temp file (removed by name,
  D77). A SIGKILL of planrun on Unix leaves a session's descendants running: stated, not
  solved.
- `ctrlc` is rejected (D9): it brings `nix` and `windows-sys`, which D64 already rejected.

Amended by D91 (`shell::end_now`, for a UI that reads Ctrl-C as a key).

## D74 Line prompts on std

Amends D15; D9 drops `dialoguer`.

- **std only.** `dialoguer` refuses a stdin that is not a terminal, and its prompts redraw lines.
  The prompts are plain lines on stdout and a line read from stdin, so cargo's output stays in
  the scrollback. planrun-cli implements `Ui`; planrun-exec's runner decides what is asked.
- **Only a terminal answers.** When stdin is not a terminal (`IsTerminal`), the first question
  stops the run with an explanation, journaled as `run-end` with the reason; there is never a
  default answer. planrun-cli's `e2e` feature lifts this for its own tests (D82).
- **A typed `yes`** is the line with only its trailing `\n` or `\r\n` removed, equal to `yes`
  exactly: case-sensitive, nothing trimmed. `skip` skips a Destructive script and `quit`
  stops; anything else does not run and asks again.
- **The prompt per decision** (D69): `Auto` shows one line and runs; `Ask` shows the script's
  head and offers `[enter] run [s] skip [v] view [d] diff [o] shell [q] quit`; `AskUnscoped`
  shows op, path, PathOrigin and plan line with the same keys; `TypedYes` shows the whole
  script and the classifier's reasons; `Wait` (a Manual) shows its text and waits for
  `[enter]`; `Show` prints a Note; `Skip` prints why. `[v]` shows the step in full, `[d]` runs
  `git --no-optional-locks diff HEAD` and lists untracked files, `[o]` starts an interactive
  shell at the root that is not the plan's session (it says so). An answer the question did
  not offer asks again. Every answer is journaled.
- **Questions of their own**, asked whatever `--auto` says: the session notice (D81), a working
  directory outside the repository (D81), dirt before a commit (D80), a closed commit gate
  (D75), a step changed between prepare and commit (D78), and resume's Unknown step,
  interrupted script and dirt a remaining file action writes over (D77). Each answer is journaled with the question's name.

Amended by D86 (`QuestionKind`).

## D75 The commit gate

Amends D22. The commit script still runs as written, and may gate itself on `$gate`.

- **A question of its own**, before the Commit: when the gate is closed, the user sees every
  reason and opens it only with a typed `yes`, whatever `--auto` says, journaled as
  `gate-override` with the reasons. The Commit's own decision then applies unchanged: P4
  decides, P5 prompts, and P5 never turns a decision into another one.
- **Its inputs** are the last attempt of every script of the task (a passing retry replaces
  the mismatch), not only Verify and Gate, the file actions the user skipped, and the
  `Generated` checks. It is closed by an unresolved mismatch, a confirmation answered no, a user
  skip of any script or file action, an accepted mismatch, a missing `Generated` path, and a
  Gate that ran only in a session that has ended. A skip by policy (D67) keeps it open.
- **A Gate from an ended session runs again** before the commit, under its decision: its
  `$gate` is gone with the session, so its verdict no longer counts.
- **Accept** is offered only for an `Exited` or `Threw` mismatch. For `SessionEnded`, `TimedOut`
  and `Broken` the answers are retry (a new session, D81), shell and abort: accepting a dead
  session would send the commit block into a session without its variables.
- A Gate's confirmation always asks (D11); "no" counts as failed.

Amended by D104 (the blob ids a generated plan records are an input of the gate).

## D76 The journal

Amends D18; corrects architecture.md §6.6.

- **One file per plan:** `<git-dir>/planrun/<plan file stem>.jsonl` (`rev-parse
  --absolute-git-dir`, so a linked worktree has its own). Every `run` record stores the plan's
  path (repository-relative, or canonical when the plan is outside the repository) and its
  fingerprint. A journal of that stem whose records name another path is a hard stop that names
  both: two plans never share a file, and planrun never picks another name on its own. The
  fingerprint is not the name: a changed plan must find its journal to be told it changed.
- **Runs are appended.** A `run` record starts a chain; each `resume` appends its own `run`
  record (`resume: true`) to the chain. `run` refuses a plan whose last chain did not complete
  and points to `resume`; `run --restart` gives the unfinished run up by renaming its journal to
  `<stem>.<milliseconds>.jsonl`. Nothing deletes a journal.
- **Records**, each with the schema version and the time: `run`, `task-start`,
  `step-prepared` (the write-ahead record: per path the pre-image id or absent, the post-image's
  exact and filtered ids, the modes, the directories it creates and the writer's temp name),
  `step-written`, `step-failed`, `step-verified`, `step-restored`, `step-accepted`,
  `action-start` (with the decision, `Auto` included, HEAD before it, and for a Commit the
  task's paths as they are on disk), `action-end` (outcome, status, `errored`, the working
  directory, the last 20 output lines, HEAD after it), `answer`, `gate-override`, `head-seen`,
  `session`, `task-end`, `run-end`. No output digest: nothing reads one.
- **Writes:** one `write_all` per record (the JSON and its `\n`), no buffer across records.
  `step-prepared`, every `action-start` and `run-end` are followed by `sync_data`; the rest
  reach the OS only. A killed process loses nothing the OS has; `sync_data` matters only after a
  power cut, and those three are the records whose loss would change what resume does. The
  plan's own file writes are not synced: after a power cut a step is neither as before nor as
  planned, and resume asks (Unknown, D77).
- **Reads:** a line counts only when it ends in `\n`. A last line without one is dropped even
  when it parses, and before the first append the file is cut back to its last `\n`, so the next
  record never joins a fragment. A bad line that is not the last one is an error, never
  skipped. `status` reads the same way and takes no lock.
- **An observer** sees every appended record and every path a step's commit wrote; planrun-cli
  uses it for its fault seam (D82).

Amended by D90 (a journal takes any number of observers), D103 (`unverified` in the `run`
record) and D104 (the `blob-override` record).

## D77 Resume, and one planrun per repository

Amends D14 and D57.

- **What is read:** the journal's last chain. It stops, with an explanation, when the plan's
  fingerprint differs from the chain's (both are shown), when `.git/index.lock` exists (planrun
  never removes it), and when HEAD or the ref it points to is not what the journal last recorded
  (HEAD is recorded after every script, Manual, `[o]` and Commit, D80). The one exception is
  the action that was running: when HEAD moved by one commit on the recorded one, a Commit
  whose new tree holds what it was to hold is done (D79); for any other action the user
  decides (keep it as done, or run it again; the question offers no `[o]`, whose `head-seen`
  would pass the check unanswered).
- **The recorded HEAD** is set by the chain's first `run`, `task-start`, `action-end`,
  `head-seen` and `task-end`, never by a resume's own `run` record: that one is written before
  the checks, so a resume that stops leaves the next one the same check. Where resume accepts a
  moved HEAD it journals that at once: an `action-end` for the running action (`passed` for a
  Commit found made, `kept` for the user's keep), or `head-seen` for a retry. A crash after it
  resumes from there; `head-seen` alone would leave a made Commit "running" at an equal HEAD,
  and run it again.
- **The interrupted task runs again from its start**, in a new session, under the journaled
  policy and range unless the flags say otherwise. Before its first script a notice is shown
  that must be acknowledged even with `--auto` (D81).
- **File steps** the journal prepared are checked against the disk, never trusted from it: every
  path as planned (bytes, mode under `core.filemode`, and for a git delete the index entry
  gone) is Done, and the step is not written again (`step-verified`); every path as before is
  NotDone, and the step is prepared and written again; anything else is Unknown: `[r]` restores
  it from its pre-images and writes it again, offered only when every pre-image object is still
  there (`cat-file --batch-check`; `git gc` may have pruned them, D57) and no git delete of the
  step has left the index yet; `[a]` accepts it as done, which overrides the disk check and so
  needs a typed `yes`. The writer's temp files the step named are removed by name, never found
  by pattern.
- **D57 is settled by detection.** Done and NotDone compare hashes and need no object; only
  `[r]` needs the pre-images. No ref pins them. Rollback inside a run is unaffected: its objects
  are minutes old.
- **Scripts:** one that ended runs again under its decision; a Read or Build one is only
  announced (without `--auto` it asks as always), a Modify or Destructive one first asks "ran
  before the interruption: run again or keep". One journaled as running asks the same, whatever
  its class and `--auto`, shown as "was running when interrupted". A kept script keeps its
  result; a kept Gate still runs again before the commit (D75). A Manual acknowledged before is
  not asked again. A Commit that was running when HEAD did not move runs again under its
  decision.
- **Preflight of the resumed task** leaves out the file steps found done, and every path of the
  task may have been changed by the interrupted run (by a step or by a script): dirt in those
  paths is a warning, and their manifest checks are left out. The remaining file actions are
  simulated exactly. Dirt in a path that no step found done or accepted wrote, and that a
  remaining file action writes over, may be the user's (an edit between the crash and the
  resume): it is `resume-dirt`, listed and asked about once before the task's first action,
  whatever `--auto` says. A path that only a script writes is not asked about; a script that
  ran before the interruption asks on its own (above).
- **One planrun per repository:** `<git-dir>/planrun/lock`, held with `File::try_lock` (stable
  since Rust 1.89; the workspace sets no `rust-version`) for the whole of `run` and `resume`,
  prompts included, for every plan of the repository. The operating system releases it when the
  process ends, however it ends: there is no stale lock. The holder's process id goes into
  `lock.pid` for the message only (on Windows another process cannot read a locked file).
  `status` and `--dry-run` take no lock. Its limit: on Unix, after a SIGKILL of planrun, a
  session's descendants can outlive the lock (D73).

Amended by D90 (`lock.live`: a live run is seen without trying the lock).

## D78 Step transactions in a real run

Amends D53. Settles the P3 open items on the gap between prepare and commit, file modes, a git
delete of an untracked file, and the writer's temp files.

- **The order inside commit:** check the disk again, then the write-ahead record (synced,
  D76), then the writes. Each path is stat'ed first (`hash-object --stdin-paths` fails the whole
  batch on a missing file), then the present ones are hashed in one call and compared with the
  pre-images; the directories the step will create must still be absent. On any difference
  nothing is recorded or written, the paths are shown, and the user chooses `[p]` prepare again
  or `[q]` quit. planrun never prepares again silently: something else is writing the tree, and
  an Overwrite prepared again would clobber it. Nothing that prompts lies between the check and
  the writes.
- **Modes:** the post-image's mode is the virtual tree's index entry after prepare (a patch's
  mode lines included), journaled in `step-prepared`, and set on the temp file before the
  rename when `core.filemode` is true (unset: true on Unix). Windows has no executable bit.
  Rollback and restore put the pre-image's mode back; Done compares the mode too.
- **Ids for resume:** `step-prepared` holds each post-image's exact-bytes id (`--no-filters`,
  not stored) beside its filtered blob id, so Done and NotDone compare like with like.
- **Temp names** are chosen at prepare and journaled per path; resume removes exactly those
  (D77).
- **A git delete of an untracked file** (`Delete` with `via_git`) is `delete-untracked`, an
  error of a real run's preflight: the plan's own `git rm` would refuse it. The dry run keeps
  simulating it (P3's stated decision 16).

## D79 When a commit counts as made

Amended by D117 (the disk after the commit script, not at its start).

A Commit is made only when HEAD moved by exactly one commit on the HEAD before it and that
commit's tree holds the task's paths as they were on disk when the Commit started: its file
actions, `Generated` paths and manifest file entries, journaled in the Commit's `action-start`
as git's blob ids (absent paths absent). This is not the journaled post-images of the task's
steps: a script between a step and the commit may change a written file (`cargo fmt`, D55),
and a `Generated` path has no post-image at all. A commit script that exits 0 without making
that commit (a gated script with `$gate` unset) is a mismatch, not done; resume applies the
same test to a Commit that was running (D77).

## D80 The repository around a commit

- **HEAD and the ref it points to** are recorded after every script, every Manual, every `[o]`
  and every Commit, not only at a task's end: any of them can move HEAD (a commit by hand, D33,
  or a Modify script with `git commit`).
- **Before every Commit**, one `status` over the tree: dirt outside the task's paths (its file
  actions, manifest entries, patterns included, and `Generated` paths) is listed and asked about,
  whatever `--auto` says. A commit script that stages everything would take it.
- **After the Commit**, `git diff-tree -r --name-only` between the HEAD before and after: a
  path outside the task's paths is reported loudly.
- **After a Manual** that moved HEAD (a commit by hand), the task's paths that still have
  changes are reported.

## D81 Sessions within a run

Amends D61.

- **A dead session** (`SessionEnded`, `TimedOut`, `Broken`) is a mismatch whose answers are
  retry, shell and abort (D75). Retry starts a new session; nothing restarts one silently.
- **The session notice:** before the first block of a new session that is not the run's first
  (a restart), of a resume, and of a run with `--from`, planrun says that the session is new and
  that variables, functions and the working directory of earlier blocks are gone, and lists the
  earlier tasks whose scripts ran in another session. It must be acknowledged even with
  `--auto`.
- **A working directory outside the repository** (compared canonically; a pwsh provider path
  that is no file-system path counts as outside) asks before each next block of that session,
  whatever `--auto` says: D68 classes a relative redirection as Modify on the assumption that
  the directory is inside the repository. The block's decision is unchanged.

## D82 The end-to-end tests drive the binary

planrun-cli has a test-only feature, `e2e`. Its end-to-end test target (`tests/run.rs`) has
`required-features = ["e2e"]`, and every plan's gate runs `cargo clippy -p planrun-cli
--all-targets --features e2e -- -D warnings` and `cargo test -p planrun-cli --features e2e
--test run` (with `PLANRUN_REQUIRE_SHELLS=1`). No release build compiles it. Under the feature
only, prompts read answers from a stdin that is not a terminal, and `PLANRUN_E2E_ABORT=<seam>@<task>`
ends the process right after a seam: `step-prepared` (no write yet), `write<k>` (after a step's
k-th write), `commit-start` (after a Commit's `action-start`). It ends with `exit(134)`, not
`abort()`: no destructor runs, as in a kill, and on Windows no Windows Error Reporting is raised
for the test machine to answer. A kill of `git commit` itself (HEAD moved, `action-end` missing)
is tested in planrun-exec, where the observer can make the commit before it crashes.

Amended by D93 (the TUI is tested in-process).

## D83 Releases, install scripts and `planrun update`

planrun is installed and kept current from GitHub releases; `Renseck/planrun` is public, so no
step needs a token.

- **CI.** `.github/workflows/ci.yml` runs the gate of every task (fmt on Linux; clippy, test, and
  both with the `e2e` feature, D82) on `windows-latest` and `ubuntu-latest`, with
  `PLANRUN_REQUIRE_SHELLS=1`, on pushes to `main`, pull requests, and when the release calls it.
  The private local corpus (D16) is not there, so its ignored tests do not run.
- **Releases.** A pushed tag `v<major>.<minor>.<patch>` whose version equals
  `[workspace.package]`'s runs `.github/workflows/release.yml`: the CI gate, the tag check, a
  `--release --locked` build per target, and a GitHub release with generated notes and one
  archive per target: `planrun-<tag>-x86_64-pc-windows-msvc.zip` and
  `planrun-<tag>-x86_64-unknown-linux-gnu.tar.gz`, the executable at the archive's root. The
  Linux build runs on the oldest supported Ubuntu runner, so the binary needs an older glibc.
  Other targets are built from source. No checksum file: TLS carries the download, and the
  `--version` check below catches a wrong or broken binary.
- **Install scripts.** `scripts/install.ps1` and `scripts/install.sh` download the latest
  release's archive into `%LOCALAPPDATA%\Programs\planrun\bin` or `~/.local/bin`, or build the
  clone they are in with `cargo install --locked --root` into the same directory
  (`-FromSource`, `--from-source`). The PowerShell script adds the directory to the user `PATH`
  (`-NoPath`: not); the shell script only warns.
- **`planrun update [--check]`** (planrun-cli, `update.rs`). It asks
  `api.github.com/repos/Renseck/planrun/releases/latest` with curl, compares the tag with the
  build's `CARGO_PKG_VERSION` (`major.minor.patch`, numerically; a tag that is no version is an
  error), and when the release is newer downloads the build's own target's archive into
  `planrun-update-<pid>` under the OS temp directory, unpacks it with tar, runs the unpacked
  `planrun --version`, which must print the release's version, and only then swaps it in.
  `--check` reports and changes nothing. Exit 0 up to date, reported or updated; 1 otherwise,
  with a code: `update-tools`, `update-fetch`, `update-unsupported`, `update-no-asset`,
  `update-download`, `update-verify`, `update-swap`.
- **curl and tar are external tools**, like git: no HTTP, TLS or archive crate (D9). On Windows
  they are `%SystemRoot%\System32\curl.exe` and `tar.exe` by absolute path (Windows 10 1803 and
  later), so Git for Windows' curl or GNU tar earlier on `PATH` never runs; GNU tar does not read
  zip.
- **What it writes.** D7's rule is about plan execution. `update` is not one: it writes its
  directory under the OS temp directory, and in the directory of `current_exe()` only
  `planrun.new[.exe]`, `planrun.old[.exe]` and the executable itself. The new binary is copied
  in as `.new` (mode 755 on Unix) and renamed over the executable: on Unix one atomic rename; on
  Windows, where a running executable can be renamed but not replaced or deleted, the executable
  goes aside as `.old` first, and comes back when the second rename fails.
- **Cleanup.** Every planrun start removes `planrun.old[.exe]` and `planrun.new[.exe]` beside its
  executable, best effort and silently: one or two file removals, no process. On Windows the
  `.old` of the update just made stays until the next start, because it is still running.

Amended by D108 (`planrun update` has the new executable rewrite the capability file beside it).

## D84 The TUI: one plan view, two modes

Amends D15. The design is docs/tui-design.md; D84–D92 are its decisions.

- **`planrun tui`** is a second `Ui` over the same crates, in a crate of its own, `planrun-tui`
  (ratatui and crossterm), composed by planrun-cli. It shows the domain model and adds no model
  of its own. Resume, policy and preflight stay authoritative: the TUI explains and asks; it never
  decides and never turns one decision into another (D74). The line prompts stay (D74).
- **One plan view, two modes.** Inspect is filled from a dry run (D55); Run from the live runner.
  Same layout, same tree. Inspect states the policy it assumes (`--auto`,
  `--run-expected-failures`, what `Policy::new` takes), and `R` runs with exactly that policy.
  The dry run is advisory: the real preflight decides at run time, so a stale Inspect never
  authorises anything.
- **What Inspect reads.** The dry run's report is typed: `Outcome::Ok` and `Outcome::WouldAsk`
  carry an `Effect` (create, overwrite, a patch with its blob ids, replace, delete), whose
  `Display` is the text `planrun run --dry-run` prints, so the CLI's output does not change. The
  class and policy column come from `DefaultClassifier::explain` and `Policy::decide`, both pure,
  called by the TUI.

Amended by D98 (surfaces, the navigator's hierarchy, the console and the dry run grouped).

## D85 Questions open in a dock; the resume preview only shows

Amends D15.

- A question opens in a dock over the console's region and leaves the plan tree and the change
  inspector visible. There are no centred modals.
- **The resume preview** is a read-only full view, built from `analyse` and
  `runner::preview::preview`: whether a run is live (D90), the plan's fingerprint against the
  journal's, `.git/index.lock`, resume's own verdict on HEAD (unchanged, moved by the action that
  was running, or moved so that resume stops; computed by the function resume uses), each
  prepared step of the interrupted task as it is on disk (Done, NotDone or Unknown, whether it
  could be restored, the writer's temp files), the scripts that will ask "run again or keep",
  and the paths resume will ask about as `resume-dirt` (never an Unknown step's: restoring puts
  them back, accepting verifies them).
  It takes no lock and writes nothing, and it shows when it was read. Every question in it is labelled "asked when resume reaches it":
  `Runner::resume` takes the lock, checks everything again against the disk as it is then, and
  asks in the dock, each answer journaled when asked (D74, D77). Answering in the preview would
  be a decision of its own, with the runner checking that the state still matches: not now.

## D86 `QuestionKind`

Amends D74.

- `Question.kind` is an enum, `QuestionKind`, one variant per question the runner asks, with what
  the run knows about it that the plan does not say as its payload: the decision (`run`), the
  classifier's reasons (`typed-yes`), the matcher's reasons and `errored` (`confirm`), the status,
  the mismatches, the block's output lines, the expected lines aligned to them, the commit
  problem and whether the session is dead (`mismatch`), the dirty paths (`dirt`,
  `resume-dirt`), the shell and directory (`outside`), why a session is new and the earlier
  tasks (`session`), the gate's reasons (`gate`), the changed paths (`changed`), whether the
  script was running (`again`), the step's journal place with each path's state and whether it
  can be restored (`unknown`, and the place for `accept-done`), and the running action's place
  with both HEADs (`head-moved`). What the plan says is reached through `Question.at`; resume's
  questions name their step or action by its journal place, since they have no `at`.
- **Typed answers are explicit.** `Question.typed` is the list of words a typed question
  accepts (`yes`, `skip`, `quit` for a Destructive script; `yes`, `quit` for the commit gate and
  for accepting a step as done), and `None` for a question of choices. The runner reads it back
  to decide what a word does, so the list and the behaviour cannot drift.
- `QuestionKind::name()` is the journal name (`run`, `typed-yes`, …): the journal format does not
  change.
- A UI matches on it exhaustively, so the compiler finds a question it does not show. Its keys
  and typed input come from `Question.choices` and `Question.typed`; it shows every answer the
  runner offers and no other.
- **The matcher's alignment:** `expect::align` returns each non-blank expected line with the
  output line it matched (or none), the way `expect::check` matches them (D66); `check` is
  unchanged.

## D87 Phases are not a navigator level

Amends D15. One plan file is one phase (D5): the TUI's Plans view is a table of plan files, and
the plan view's tree is Task → Step → Action.

## D88 No workspaces yet

Amends D15. `planrun tui [<plans-dir>]` runs from the target repository, like `run`. A list of
repositories is a later decision.

## D89 Colour and glyphs

Amends D15.

- 24-bit colour, chosen when `COLORTERM` is `truecolor` or `24bit` or `WT_SESSION` is set. The
  256-colour fallback and `NO_COLOR` (bold for focus, reverse for selection) come after the first
  version; the colour tokens keep their 256-colour indices for it.
- Green only after verification, amber only when planrun waits for you (or for a warning), red
  for failure and the Destructive class, blue for focus and the running action, purple for
  identifiers. Bold and reverse only.
- The glyphs are single-width in `unicode-width` (a unit test) and checked by hand in Windows
  Terminal with Cascadia Mono; each has an ASCII fallback, and `PLANRUN_ASCII=1` switches to them
  all. No Nerd Font, no wide or emoji glyphs.

Amended by D94 (v1 renders 24-bit colour without detecting it) and D98 (surfaces, five more
tokens).

## D90 The runner stays synchronous, on a worker thread

Amends D15, D76 and D77.

- The runner runs on a worker thread; the render thread owns the terminal and never waits on git,
  a shell or the network. The runner reaches the terminal only through blocking round trips:
  `ask`, `shell`, `view` and `diff`. For `shell` the render thread leaves the alternate screen,
  turns raw mode off, sets D73's "shell running" flag, runs the shell, restores the terminal and
  replies; `view` and `diff` are answered in the TUI with the dock left open.
- **The journal drives the live view.** The TUI's tree, its outcome tags, its change states and
  its history come from the journal's records (D76), which a journal observer forwards over a
  channel; there is no event stream beside it. A journal takes any number of observers, called
  in the order they were added, so the TUI's and the `e2e` seam's (D82) coexist. `Ui::status` is
  shown as prose and never parsed; `Ui::output` carries each output line with its stream.
- **Background work** (plan checks, `update --check`, `git status --porcelain
  --no-optional-locks`, journal scans, the liveness probe) runs on threads; each result carries
  the fingerprint of its input. Background checks never replace preflight.
- **A live run is seen through a second lock, `<git-dir>/planrun/lock.live`.** A run takes
  `lock` as before (a try: held means "another planrun is running", D77), then `lock.live` with a
  blocking lock, and holds both until it ends; the operating system releases them however it
  ends. `lock::live` probes with a try on `lock.live` only and lets go at once: a run starting
  while a probe holds it waits a moment, never fails. A successful try means no run is live;
  `lock.pid` is then only shown, never trusted (it stays when its run ends). The one gap: a probe
  in the instant between a starting run's two locks sees no live run. Never probe `lock` itself:
  a try there would make a starting run fail.

## D91 Ctrl-C in the TUI ends planrun, as it does on the line prompts

Amends D73.

- Raw mode makes Ctrl-C a key. The TUI confirms in the dock, restores the terminal, and calls
  `shell::end_now(code)`, which ends planrun the way an interrupt does: every session's process
  tree is killed, no destructor runs and no `run-end` is written, so `resume` goes on from the
  journal (D73, D77). On Windows it is `process::exit`: exiting closes every job handle, and
  `KILL_ON_JOB_CLOSE` kills each tree (D64). On Unix it first kills every registered process
  group with the loop the signal handler uses, now one function that both call; no `unsafe` is
  added.
- Cancelling the run while planrun stays up would kill a running block from inside (D64): not
  offered. Nor is a pause: asking under `--auto` would turn Auto into Ask, a decision change the
  UI may not make. If it is wanted, it is a decision of its own with runner support.

## D92 The TUI's dependencies

Amends D9. `ratatui`, `crossterm` and `unicode-width`, in planrun-tui only. crossterm
brings `windows-sys`, `mio` and `signal-hook`, which D64 and D73 keep out of planrun-exec; they
stay out of it: planrun-exec's dependencies and its `unsafe` surface (`shell/kill.rs`) do not
change.

## D93 The TUI is tested in-process

Amends D82 for the TUI.

- The TUI cannot be driven through pipes: crossterm reads keys from the console (on Windows
  `ReadConsoleInput`), so driving the binary would need a pseudo-console, which means a new
  dependency or `unsafe` code outside `shell/kill.rs`. Instead, planrun-tui's loop is one core
  (`driver::Core`) over any ratatui backend, fed keys, ticks and the messages of its threads.
  The binary gives it crossterm's terminal and events; the tests a `TestBackend` and scripted
  keys.
- **Its acceptance** runs the real runner on a copy of the greeter fixture
  (`tests/support/fixture.rs`) through that core: the synthetic assay plan is inspected, run,
  answered in the dock and committed, and the journal and the tree are checked as P5's binary
  test checks them. A crash is a panic from a journal observer, as in planrun-exec's resume
  tests, and the resume preview and resume are driven from the journal it leaves.
- **Snapshots are cell grids.** `grid::grid` prints each row's characters and then its style runs
  by token name (`act/bg2 b`), so a snapshot reads against the design's artboards cell for
  cell. Times come from a fixed clock, and the footer's target and plans labels are fixed.
- What only a real terminal shows (the glyphs in Cascadia Mono, the keys, the `[o]` shell, Ctrl-C,
  a resize, the terminal restored after a panic) is a manual check list in the crate's README.

## D94 How `planrun tui` starts and reads keys

Amends D89.

- **A terminal on stdin and stdout**, or it stops before raw mode with exit code 2 and says
  that `planrun run` is the line version.
- **The repository is the current directory's** (D88). The plans directory is the argument,
  relative to the current directory, or `docs/plans` under the repository's root; a missing
  directory is shown in the Plans view, not refused. Its `*.md` files are listed, not
  recursively; a file no format detects is listed as "not a plan".
- **Keys:** only presses count (Windows reports releases too), and a held key's repeats only for
  movement. One loop polls crossterm's events and drains the app's channel between polls: no
  input thread, which would read the keys meant for the `[o]` shell. Ctrl-C is a key in raw mode
  (D91). VS Code's terminal keeps `ctrl+k` and `ctrl+p` for itself unless
  `terminal.integrated.sendKeybindingsToShell` is set; Windows Terminal passes them.
- **Colour:** v1 renders 24-bit colour without looking at `COLORTERM` or `WT_SESSION`; the
  detection comes with the 256-colour fallback.
- **Times are UTC**, marked so where a date is shown: std has no time zone, and a time-zone crate
  for one label is not worth a D9 line. The console shows the time since the run started.
- **The plan files are checked in the background** on start, every two seconds when a file's
  length or modification time changed, and on `c`.
- **Interrupts** (D73) are installed once, before the terminal is set up, not at each run: the
  `[o]` shell's `InterruptsIgnored` relies on them.
- **A panic** on the render thread restores the terminal, then reports as Rust does. On any
  other thread (the runner's, a background job's) it leaves the terminal alone and prints
  nothing: the thread catches it, and its message comes back to the app as that work's failure
  (a run that ended with an error, a job in its failed state).

## D95 Format layers

Supersedes "a duplicate id is an error" for discovered formats (architecture.md §5, extending.md
§2). Decided in the P7 brainstorm (docs/superpowers/specs/2026-11-28-discovery-design.md).

- **Three layers:** the built-in formats, then the user's (`<user>/formats/`), then the
  repository's (`.planrun/formats/`), as D96 finds them. A spec whose id a lower layer has
  already replaces that format whole: its detection, outline and recognizers; nothing is merged.
  In one layer two specs cannot share an id, since the file name is the id.
- **The source is shown.** `check` ends with `ok (<id> (<file>, overrides <what>), <n> tasks)`
  and `show` prints the same after `format`, the file relative to the repository root when it is
  under it; a built-in format that replaces nothing is its id alone, so their output does not
  change for it.
- **A hand-written `Format`** (`Registry::add_format`) is built in, and a second one with an id
  stays `DuplicateFormat`.
- `FormatSource` (built in, user file, repository file) is in planrun-model, which both
  planrun-parse (the registry's `Origin`) and planrun-exec (discovery) use (D2).

Amended by D103 (a generated plan is read with the built-in format its marker names, whatever
the layers).

## D96 Discovery: format specs and plan files

Amends D41 and D9. Decided in the P7 brainstorm (docs/superpowers/specs/2026-11-28-discovery-design.md).

- **One `Discovery` value in planrun-exec** (`discover`): it reads the user's and the
  repository's format specs and the repository's `.planrun/config.toml` when it opens, starts no
  process, and returns spec texts, never a `Format` (D2). Callers hand the texts to the registry.
- **The root** is the nearest directory upwards from the current directory with a `.git` (a
  directory, or a file for a worktree or submodule), as for `run` and the TUI (D88, D94).
  Outside a repository there is no repository layer and no config file; that is not an error.
- **Format directories:** `<root>/.planrun/formats/` and `<user>/formats/`, where `<user>` is
  `PLANRUN_CONFIG_DIR` when set, else `%APPDATA%\planrun` on Windows and
  `$XDG_CONFIG_HOME/planrun` or `$HOME/.config/planrun` elsewhere; no `dirs` crate. A missing
  directory is empty. Only `*.toml` files are read, sorted by name; a stem that is not letters,
  digits, `-` and `_` is `format-file-name`, a file that is not UTF-8 is `format-io`. A spec that
  cannot be used stops the command (exit code 2) and names its file: never skipped, also not a
  user-level one that every repository sees (D3).
- **`.planrun/config.toml`** v1 has one key, `[plans] globs`, which replaces the default globs
  `docs/plans/*.md`, `**/superpowers/**/plans/*.md` and `**/plans/*.md`. Unknown keys are
  `config-parse`, a refused glob `config-glob`, `globs = []` `config-globs-empty`. A default
  format for `--format` was left out: detection picks it, and `--format` covers the rest.
- **Discovery globs** are D41 globs plus `**`, a whole path segment that matches zero or more
  segments (`PathPattern::discovery_glob`). `**` inside a segment is refused. Manifest globs keep
  refusing `**`, so no plan changes meaning.
- **`toml` in planrun-exec**, for the config file: a crate the workspace has already (D9).

## D97 Plans by name

Amends D94. Decided in the P7 brainstorm (docs/superpowers/specs/2026-11-28-discovery-design.md).

- **`check`, `show`, `run`, `resume` and `status` take a path or a name.** An argument with a
  directory part, one that ends in `.md`, or one that names an existing file is a path, used as
  given; a missing file is the usual I/O error, never a name lookup.
- **Otherwise it is a name:** the discovered plans (D96) whose file stem contains it, compared
  without case. One is the plan, and planrun says which on stderr (`` planrun: `p6a` is
  docs/plans/…md ``) before anything else; none is `plan-not-found`, several are
  `plan-ambiguous`, which lists them. Both exit with code 2. A file no format detects counts as
  a candidate too: it can make a name ambiguous, never make it find the wrong plan.
- **Messages name the plan** by its repository-relative path when a name found it.
- **`planrun tui` without a directory lists the discovered plans** (`planrun tui <dir>` keeps
  D94's listing): the footer says `default globs` or `.planrun/config.toml`. A plan that a
  journal in `<git-dir>/planrun/` names and that still exists is listed too when no glob matches
  it, and its detail says so. The list is made again at every two-second check with one
  `git ls-files`, so a new untracked plan appears without `c`: a process every two seconds is
  cheap next to a missed plan, and simpler than watching directories (D1).

## D98 Surfaces instead of hairlines, a lighter chrome

Amends D84 and D89. Decided on the design canvas ("Proposal: less wall-of-text") and in the P8
review (docs/superpowers/specs/2026-11-28-p8-less-wall-of-text-design.md).

- **Regions are surfaces.** Each fills its own background: the navigator `side`, the inspector
  and the Plans and History panels `bg0`, the console, the dry run and the dock `well`. Their
  title bands are `sideband`, `bg1` and `wellband`. The gaps between regions are one column or
  one row of `gut`, where the hairlines were. Every panel keeps one padding column on each side
  and a blank row under its band; focus stays `▎` and the title in act. The 256-colour indices
  are pinned so that adjacent regions never share one: gut 232, well 233, bg0 234, side 235,
  sideband 236, wellband 234, bg1 235. D89's colour rules are unchanged.
- **The navigator's hierarchy** is weight and colour: a task's id in meta and its title in fg,
  both bold; a step in fg2; an action in fg3, except the selected one (fg, bold) and the running
  one (fg). A blank row separates tasks; it is drawn, never selected.
- **Tags only where they add something.** No `auto`, `applied`, open `gate` or duration of a
  finished action. Shown: Inspect's other policy tags (`ask`, `type yes`, `skip`, `waits`), the
  running action's elapsed time, outcome words other than passed, a folded task's commit hash, a
  task's Manual count (`⚑ n`), and `gate shut` (warn) on a pending commit once the journal shows
  an outcome of its task that closes the gate (D75: failed, unconfirmed, skipped by you,
  accepted, a missing `Generated` path). A Gate that ran in an ended session also closes it; the
  tag does not show that, and the runner's question still asks.
- **The console** groups by task: a separator `── P2-T2 <title> ───` replaces the TASK lines,
  with `✓` and the hash, or `✕ stopped`, once the task ended. An event is a glyph and fg2 text
  (`·` prose and preflight, `±` a step's files, `✓` a step found done, `⊙` a commit, a verdict's
  `✓ ✕ ! ⊘`); a command is `$ …` in act; output sits under a `│` gutter, stderr under `▌` in
  warn. The filters select the same kinds as before. Prose from `Ui::status` is still never
  parsed, so it gets a fixed glyph.
- **Times** are hidden; `t` shows and hides them (mm:ss since the run started, D94) for the
  session. There is no configuration file to keep the choice in.
- **The dry run** lists ERRORS, then NEEDS YOU (would ask, typed yes, waits), then WARNINGS
  (depends, dirt and manifest warnings), then one line for what simulates cleanly, what is
  skipped and what is not simulated. The band counts `✕ n · ✓ n · ! n`, zeros left out.
- **Chrome.** The header holds the view tabs (Plans, Plan, History; F2–F4 still switch). The
  footer is one row at every size: the contextual keys as `key label`, `? all keys` last and
  always shown, the update indicator bottom-right. The plans directory moves to the Plans band
  (`5 in ./plans`); the target is the header's first crumb.

## D99 A shell is probed once per process

Amends D63.

- **`shell::locate` probes each shell once per planrun process** and keeps the answer, the
  program or why it is unavailable, for every later session. Before, every session start ran
  the probe again: one extra process per session (D25), and on Linux a dozen concurrent pwsh
  probes in the tests, which share pwsh's startup profile in `~/.cache/powershell` and
  corrupted it, after which every pwsh crashed at startup (`FileLoadException: The given
  assembly name was invalid`). A shell installed while planrun runs is not seen until the next
  start.
- **Tests keep their state in the fixture.** Besides the git configuration, `Fixture::env`
  sets `XDG_CACHE_HOME` to a directory of the copy, so each test's sessions have their own
  pwsh cache. The Linux CI failures of the run lock (a forked child sharing an `flock`), the
  snapshots (background `git maintenance`) and pwsh were all state shared outside a fixture.

## D100 DevReady classes come from the installed module

Amends D68 (the DevReady bullet) and spec §10 of DevReady's effects contract. planrun keeps no
DevReady table: it reads `devready-effects.json` from the DevReady module the plan's calls load,
so a DevReady release needs no step in planrun.

- **Lookup, once per process, only when the plan has a pwsh script.** `PLANRUN_DEVREADY_EFFECTS`
  set: empty means none, a path is that file. Otherwise one block in a pwsh session (the program
  `shell::locate` found, `-NoProfile`, a 10 s timeout with the D64 tree kill) prints the
  `ModuleBase` of `Get-Module -ListAvailable DevReady | Select-Object -First 1`. pwsh resolves a
  module name by the first `PSModulePath` folder that holds it, not by the highest version
  (tested in pwsh 7 and 5.1), so this is the module that autoload and `Import-Module DevReady`
  load. pwsh adds the user's module folder itself, redirected Documents included, so planrun
  needs no known-folder call (D64 stays the only unsafe code). That module's file is used, or
  nothing is: another copy's file would describe a module that does not run.
- **None found** (no pwsh, the probe timed out, no module, no file, unknown `schema`, invalid
  file): no DevReady entries, so every DevReady call is an unknown command, Destructive. The
  reason, an invalid file's path and error included, is the source line's `none (…)`. No
  embedded fallback: without the module the calls cannot run.
- **Resolution:** DevReady's six rules (its docs/design/effects.md). Switches match only as a bare
  literal token equal to the full name, ignoring case; unlike pwsh parameters elsewhere (D68),
  a prefix, `:value`, variable or splat does not match, so every mismatch errs towards
  Destructive. Unknown fields in a schema-1 file are ignored.
- **The built-in tables come first.** The file is consulted after the cmdlet, alias and tool
  tables and after `PWSH_DESTRUCTIVE`, which names the pwsh commands that are Destructive on
  purpose (`Invoke-Expression`, `Start-Process`, `Invoke-WebRequest`, `Invoke-RestMethod`,
  `Invoke-Command`, `Add-Type`, `New-Object`, `Import-Module`, `curl`, `wget`, `npx`, `pwsh`,
  `powershell`, `bash`, `cmd`, `wsl`). So it cannot loosen any command planrun names; it can only
  class names planrun does not know. Names in the file are unique, an exact duplicate included.
- **Visible:** the dry run, `run` and `resume` print `DevReady classes: <version> from <path>` or
  `DevReady classes: none (<why>)`; the TUI shows the version in DRY RUN and the run's console.
  `check` only parses, so it neither looks the classes up nor shows them. The journal's `run`
  record keeps the source (`devready`, absent before P10 and for plans without a pwsh script);
  a resume whose source differs says `DevReady classes changed since the run started`.
- **Known limit:** a plan that imports the repository's own module (DevReady's plans run
  `Import-Module ./module/DevReady/DevReady.psd1`) runs that copy while planrun classifies with
  the installed contract; during a release they can differ by one version: a new function is
  unknown (Destructive), but a contract tightened in the repository is still classed by the
  installed, looser one until `devready update`.
- **Tests never read the machine's module:** unit tests build the table from
  `tests/fixtures/devready-effects.json` (synthetic); `Fixture::env` sets
  `PLANRUN_DEVREADY_EFFECTS` for the binary, the sessions and the TUI; the probe's shell test
  prepends a fake module folder to `PSModulePath`. An ignored local test parses DevReady's
  generated file from the sibling clone, to catch drift between the two repositories.
- Gone: `DEVREADY_SAFE`, `DEVREADY_DESTRUCTIVE`, `DEVREADY_VERSION`, the `replace` and
  `test`/`testfailed` special cases. `brief { … }` needs none: its block is classified like any
  script block.
- Behaviour change against the 1.19.1 table: `depsclean -DryRun`, `dprune -DryRun`,
  `gprune -DryRun`, `jqpath` and `sha256` are Read.

Amended by D101: Rens' repo file classes the exact `pwsh -NoProfile -File` form of a named head,
and unknown commands after this file. Amended by D102: the exact `Import-Module DevReady` is Read.

## D101 Repo-file classes for exact repo-script commands

Amends D68 (nested shells), D72 (repository scripts stay Destructive) and D100 (the built-in
tables come first). Design: DevReady's `docs/superpowers/specs/2026-12-05-repo-classes-design.md`;
the file's contract: DevReady's `docs/design/repo.md`. In the 19 journals of DevReady, the
marketplace and planrun (2026-11-26 to 2026-12-04), all 160 typed-yes actions were Destructive,
206 times for `pwsh` and 88 for `powershell`: a repository's own suites and generator.

- **The file.** Rens' DevReady repo file, `~/.devready/repos/<name>.json`, local and never part
  of a clone. Its optional `classes` maps an exact command (an *entry*) to `read`, `build`,
  `modify` or `destructive`. A loosening is Rens' explicit choice for one repository.
- **Two slots, nothing else** (`heads::pwsh`). An entry in the pwsh form, `pwsh`/`powershell
  -NoProfile -File <relative path> [literal args]`, is checked just before the
  `PWSH_DESTRUCTIVE` arm; an entry in the command form, only where the verdict would be
  `unknown command`, after DevReady's file. Every other named head keeps its class: no entry
  reaches git, cargo, `Remove-Item`, `Import-Module`, `Invoke-Expression`, a DevReady function the
  effects file lists, or any other command the tables name. Such an entry is inert: it loads,
  never matches, and the dry run, `run`, `resume` and the TUI note it.
- **Exact match.** Every word literal (no variable, subexpression or splat), as many words; a
  word is a parameter when it is bare and starts with `-`, and the kinds agree word by word;
  parameters compare ignoring case and in full (no prefix, no `:value`); the pwsh form's path
  with `\` and `/` as one; every other value exactly (`'03-*'` and `03-*` are one value). A path-
  qualified head never gets here (D68). Bash scripts never use repo classes.
- **Location.** An entry's path is relative to the root, so the repo classes are off for a
  script that holds `Set-Location`, `Push-Location`, `Pop-Location` or an alias of them
  (reason `repo classes off: the script changes location`), and for a block whose session's
  working directory is not the root (the runner checks the last sentinel's directory; reason
  `repo classes off: the session is not at the repository root`). The dry run assumes the root,
  as it assumes scripts change no files.
- **Finding the file** (`repo_file`), each time a plan with a pwsh script is looked at, without
  pwsh: the key from `git config --get remote.origin.url` normalised as DevReady's repo.md says,
  or `path:` and the main work tree's root (`rev-parse --git-common-dir`); the name from the key
  (`path:` keys: `path_` and 16 hex of the SHA-256, so planrun-exec takes the workspace's `sha2`,
  D9); the folder `DEVREADY_REPOS_DIR`, else `~/.devready/repos`. What planrun reads is strict
  (`schema` 1, `key` equal to the computed key, every entry valid by the grammar, no entry twice
  ignoring case); other fields are DevReady's and are ignored. Any error: no repo classes, and
  the reason is the source line's `none (…)`. No file: behaviour as before.
- **One key, two implementations.** DevReady owns `docs/design/repo-vectors.json` (URLs to keys,
  keys to names, valid and invalid entries); planrun vendors it as
  `tests/fixtures/devready-repo-vectors.json` with its SHA-256 in `repo_file_tests.rs`, runs
  every vector, and compares the copy with the sibling clone (`PLANRUN_DEVREADY_CLONE`, else
  `../DevReady`). Without the clone or its file the test writes a `SKIPPED:` line straight to
  stderr, past libtest's capture, so it never passes silently.
- **Visible.** The dry run, `run` and `resume` print `Repo classes: <key> from <path> (<n>
  entries)` or `Repo classes: none (<why>)` after the DevReady line, and a note per inert entry;
  the dry run marks a step an entry lowered, `would ask (Build; repo file)`. The TUI shows the
  key in DRY RUN and the run's console, and ACTION names the entries. The journal's `run` record
  keeps the source (`repo`, absent before P11 and for plans without a pwsh script); an
  `action-start` keeps the entries that lowered its class; a resume whose source differs says
  `Repo classes changed since the run started`.
- **Tests never read Rens' files:** `Fixture::env` sets `DEVREADY_REPOS_DIR` to a folder of the
  fixture's own, missing until a test writes it.

## D102 `Import-Module DevReady` is Read

Amends D68 and D100. Design: `docs/superpowers/specs/2026-12-05-generate-design.md`.

- The pwsh statement `Import-Module DevReady` is Read when its arguments are exactly one bare
  word equal to `DevReady`, ignoring case. A parameter (`-Force`, `-Name`, `-Global`, …), a path,
  a second word, a variable or a quoted word keeps it Destructive.
- The arm sits in `heads::pwsh` before the `PWSH_DESTRUCTIVE` arm; `import-module` stays in that
  list, so DevReady's effects file still cannot class any other form (D100).
- **The loosening.** A step that imported DevReady was Destructive and asked for a typed yes; it
  now runs under its other statements' classes, unattended under `--auto read,build,modify`. The
  import loads the module pwsh resolves first on `PSModulePath`, whose effects file planrun
  already trusts. DevReady 1.27.0's `DevReady.psm1` only dot-sources its own files, and
  re-attaches hooks only when `$global:DevReadyHooksReattach` is set, which a `-NoProfile`
  session never sets. DevReady makes "importing writes nothing" a guarded property (its backlog
  M5-6).
- **Not settled:** a step that calls `replace` without the import runs `replace.exe` while planrun
  classes DevReady's `replace`. Steps `planrun generate` writes always carry the import (D105).

## D103 Generated plans: the marker

The first line of a plan `planrun generate` wrote:
`<!-- planrun-generate v1 format=<id> planrun=<x.y.z> base=<id> head=<id> prose=<sha256>
tasks=<fp>[,<fp>…] verified=<yes|no> reused=<n> sha256=<sha256> -->` on one line, these fields
in this order. Ids are 40 lowercase hex (planrun's git layer reads SHA-1 repositories only);
`prose` and `sha256` are 64; each `<fp>` is 12; `reused` is at most the number of tasks.

- `sha256` covers the text after the marker line, LF line endings; `prose` is the prose file's
  bytes. planrun-parse reads the marker before format selection (`PlanMeta::generated`). A first
  line that starts like a marker and breaks the grammar is `bad-marker`.
- A marked plan is parsed with the built-in format the marker names; the user's and the
  repository's layers (D95) do not apply to it.
- Check rules: `edited-after-generate` (a warning: the hash does not match), `unverified-plan`
  (an error for `verified=no`, unless `check --draft`), `blob-missing` (an error: a verified plan
  without a blob id on a Create, Modify or Generated file entry); `check --prose <file>` warns
  `prose-changed`.
- `run` and `resume` refuse a draft unless `--unverified`; the `run` record then says
  `unverified: true`. `status` reads drafts.

## D104 The assay grammar for generated plans, and the blob check

- A Files item may end in ``(blob `<40 hex>`)``: the blob the item's one file must hold at the
  commit. `ManifestEntry::blob`; a spec's `item` regex may capture `blob`. Only on one file of a
  Create, Modify or Generated item: otherwise `bad-blob`, at parse time.
- The assay phase is a capital letter and a number (`P12`, `M8`, `P3c-1`); `Generated` is an
  assay change (D27: it needs no file action).
- **The gate.** Before the Commit, every task path with a recorded blob must hold it on disk
  (git's filtered id, what staging stores), and when any entry records one, a Delete entry's
  path must be absent. A difference closes the gate (D75) and names the paths. Only the task's
  paths are compared, so a base that moved since does not matter, and the executing repository
  needs no scratch object. Opened with a typed `yes`, it is journaled as `blob-override` with
  the paths, after `gate-override`: the executed tree is not the verified one.

## D105 `planrun generate`

Amended by D120 (content: every refusal at once, every control character), D122 (reuse
from the scratch's ledger) and D123 (planrun derives what plan text cannot carry).

Design: `docs/superpowers/specs/2026-12-05-generate-design.md`; the proposal it implements:
`docs/superpowers/specs/2026-12-05-pack-proposal.md`.

- **One run.** The commits of `<base>..<head>` and the prose file build a draft `WritePlan`; the
  assay writer writes it; its parse is checked (`from_ir(Plan) == WritePlan`); that parsed plan
  runs once in a worktree at the base; the run's summary lines and the commits' blob ids go into
  it; `from_ir` writes the final plan, and its parse must `normalize` to what ran. The plan is
  written only then (D3).
- **Crates.** The writer, `from_ir` and `normalize` are planrun-parse's (`write/`): pure, the
  reader's inverse. A crate `planrun-generate` (model, parse, exec) holds the rest.
- **The run** uses `--auto read,build,modify`, repo classes included, never wider. A question
  ends it, except: a step the prose file skips is answered "skip" (and its task's gate opened),
  a Manual is acknowledged, resume's "run again" is answered run. It keeps planrun's own journal
  in the worktree's git directory; `--resume` continues it (D77).
- **Content.** Added files and modified files up to 220 lines (planbuild's `FULL_LIMIT`) are full
  contents, longer ones `git diff`; `full`/`diff` override per path; no final newline or a mode
  line means a diff. CR bytes, non-UTF-8 or more than 1 MiB is refused unless derived. A derived
  change is a command and the paths it produces (`Generated` entries); it gets `Import-Module
  DevReady` when it calls a DevReady function. The commit step prints `committed <id>`.
- **Refusals.** A merge, a `fixup!`/`squash!` commit, a subject without `<phase>-T<n>: `; tasks
  ordered by ordinal, unique, one phase, commit tasks rising with the commits (`commit = false`
  tasks exist only in the prose file; `<base>..<base>` is legal); an empty goal or intro; a task
  without a command unless `verify = "none: <reason>"`; a last command that does not set `$gate`.
- **`--since <plan>`** reuses the leading tasks whose fingerprint (parent and commit trees, prose
  entry, commands with their classes and skips, summary prefixes) equals the previous plan's, and
  runs from the first changed task in a new session, as resume does. **`--no-replay`** writes a
  `verified=no` draft and runs nothing.
- The run is the scratch build's own verification, before any plan exists: it is not autonomous
  execution of a plan Rens approved.

## D106 Writing outside the repository

Amends D7 and CLAUDE.md hard rule 6. Paths in actions are `RepoPath`. Outside the repository
planrun writes only `.git/planrun/`, the OS temp directory, and the scratch area (D107), which
only `planrun generate` and `planrun scratch new` write. The working tree gets only what the plan
writes, and the plan file `planrun generate -o` writes, after its round trip passed.

## D107 The scratch area and `planrun scratch`

Amended by D113 (`generate`'s run beside the clone, Windows' path limit), D121 (`--scratch`
from any folder) and D125 (the TUI's prune prompt).

- `%LOCALAPPDATA%\planrun\scratch\` on Windows, `$XDG_DATA_HOME/planrun/scratch/` or
  `~/.local/share/planrun/scratch/` elsewhere; `PLANRUN_SCRATCH_DIR` overrides it (tests).
- One folder per plan, `<repo>-<plan stem>`: `scratch.toml` (origin, origin URL, base, plan,
  created), `prose.toml`, `clone/` (with `generate`'s run under `clone/.git/planrun/generate/`).
- A clone, not a worktree of Rens' repository: no hooks run there, and it gets no refs, no
  worktree entry and no config change. A local clone hardlinks its objects on one volume.
  `core.autocrlf=false`, a branch `scratch/<stem>`, and the origin's own `remote.origin.url`, so
  the repo-file key (D101) is the same in the scratch.
- `planrun scratch new <stem> [--base <rev>]`, `list` (plan, state new/generated/executed,
  size), `prune [--plan] [--executed] [--older-than <days>] [--apply]`: a preview unless
  `--apply`; nothing without a filter; only folders with `scratch.toml`. Executed: the origin's
  journal for the stem ends in a completed run.

## D108 The capability file

Amends D83. `planrun-capabilities.json` beside the executable:
`{"schema":1,"version":"<x.y.z>","capabilities":["generate"]}`. The binary writes it
(`planrun capabilities --write`); both install scripts and `planrun update` (through the new
executable) run that. The integration-kit's plan-gate resolves `planrun` on `PATH` and reads the
file beside it, without starting planrun: no file, or no `generate`, means no planrun, and the
guard does nothing. Starting planrun from pwsh measured 17–35 ms against about 80 ms left in the
pre-edit budget.

## D109 The planrun plugin: kit runtime B

Supersedes the pack proposal 6.2's "kit runtime A" and the generate design's release step 2 (the
kit's plan-gate guard). Amends D83 and D106. Design:
`docs/superpowers/specs/2026-12-06-planrun-claude-integration-design.md`.

- **planrun answers its own hooks** (integration-kit 1.4.0, `contract/runtime-b.md`):
  `planrun claude hook <hook> [arg]`, in the crate `planrun-claude` (model and parse, never exec:
  D2 holds). Rules come from `claude-plugin/rules.json`, compiled in; `planrun claude plugin`
  writes plugin.json, hooks.json and the `planrun` skill's command list from the binary.
- **Registered hooks:** SessionStart (one line: the plan rule), pre-edit's plan-gate (D111) and
  two command rules in context mode, `scratch-clone` and `hand-replay`. claude-integration.json
  declares `conformance: session-start, pre-edit:plan-gate, command-rules:context`; the kit's
  cases for them run in `cargo test -p planrun-cli --features conformance`.
- **Never a blocking exit.** Claude Code blocks a PreToolUse call on exit 2 (probed on 2.1.322).
  `main` hands `claude hook` its raw arguments before clap, skipping leading flags; unknown
  arguments are ignored and logged once per session as `unknown-args`. Errors and panics end in
  one stderr line, decision `error`, exit 0.
- **The capability file gates the hooks** (D108): without `generate` in
  `planrun-capabilities.json` beside the executable, every hook does nothing. The `conformance`
  build, test only, takes it as present and reads `PLANRUN_HOOK_RULES` and
  `PLANRUN_HOOK_VERSION`; a release build ignores both (tested).
- **The plugin follows the binary.** The installers register it after the binary: a release
  install pins the marketplace to its tag (`Renseck/planrun#v<version>`), a from-source install
  registers a staged copy (`%LOCALAPPDATA%\planrun\claude-marketplace`, a folder marketplace is
  read live), and both warn about another `planrun` first on `PATH`. **Amends D83:** `planrun
  update` re-pins a GitHub marketplace to the new tag (remove, add, install).
- **Amends D106:** planrun also writes its hook log, `~/.planrun/claude-hooks.log` and its
  rotation `.log.1`, and per-session hook state under the OS temp directory. DevReady's timeline
  does not read the log.
- The command rules ship from labelled evidence (R2.2): `tests/claude/command-rules/labels.json`,
  the 40 lowest hash ids of each rule's transcript hits, precision 0.95 and 0.905 against the
  0.80 bar. Their raw commands stay in `tests/corpus/local/` (hard rule 10).
- D9: no new dependency (`regex`, `serde`, `serde_json` in planrun-claude; `regex` in
  planrun-cli's tests).

## D110 Plans are not executed under Claude Code

`planrun run` without `--dry-run`, and `planrun resume`, refuse with exit 1 when `CLAUDECODE`
is set and not empty, naming the allowed form (`planrun run --dry-run <plan>`, `planrun status
<plan>`). The check is planrun-cli's only: `generate` runs its plan through planrun-exec and is
not affected (tested with `CLAUDECODE` set). `Fixture::env` blanks `CLAUDECODE` and
`CLAUDE_CODE_ENTRYPOINT`, so the suites pass when Claude Code runs them.

## D111 The plan guard

pre-edit's plan-gate with planrun's verdict `GeneratedPlan`, on Write, Edit and MultiEdit:

- **M:** the target exists and its first line starts like a `planrun generate` marker, wherever
  it is: "change the commits or prose.toml, then generate again with `--since`".
- **N:** the target does not exist, matches a plan glob (D96's defaults with a leading `**/`:
  `**/docs/plans/*.md`, `**/superpowers/**/plans/*.md`, `**/plans/*.md`), is not a `README.md`,
  and the text to be written has no marker: "implement in a scratch clone, then generate".
- An existing hand-written plan is not denied. Deny once per file per session (the key is the
  lower-cased path), then allow (`retry`). Without a session id, or without the capability, the
  call is allowed. Only the target's first 256 bytes are read.

## D112 Agent modes live in clap

Each visible leaf command carries `after_help = "Agent: <mode>. <note>"` (safe, dry-run-only or
interactive): the mode shows in `--help`, and `planrun claude plugin` writes the `planrun`
skill's command list from clap's tree. Modes: safe for `list`, `check`, `show`, `status`,
`generate`, `scratch new`, `scratch list`; dry-run-only for `run`, `scratch prune`,
`capabilities`; interactive for `resume`, `update`, `tui`. A unit test pins them.

## D113 `generate`'s run beside the clone, and Windows' path limit

Amended by D114 (the run folder goes when the run ends).

Amends D105 and D107. P13 was the first generated plan. Under the default scratch root, its run's
worktree (`<scratch>/clone/.git/planrun/generate/<stem>/wt`, 141 characters) plus planrun's
longest tracked path (125) came to 267 characters, past Windows' 260, and `git worktree add`
failed (`Filename too long`).

- **The run folder** is `<scratch>/r/<8 hex>`, beside `clone/`: the first four bytes of the plan
  stem's SHA-256, stable, so `--resume` finds it. `<scratch>` is the per-repository-and-stem
  folder (`<area>/<repo>-<stem>`), so two scratches never share a run folder, and
  `planrun scratch prune` removes it with the scratch. For P13 the worktree is 95 characters,
  221 with the longest path. The run folder stays after the run, as before: `--resume` needs
  it, and the next run of the same stem replaces it. `scratch list` counts a scratch with `r/` (or the older
  `clone/.git/planrun/generate/`) as generated.
- **`core.longpaths=true`** on the clone, set by `scratch new` and again by every run (scratches
  made before this decision).
- **The refusal.** On Windows, before the worktree is made, `generate` measures the worktree's
  path plus a separator plus the longest path tracked at the run's start commit or the head. Past
  240 characters (260 less room for git's lock files and the temporary names build tools add)
  it refuses with one error, code `path-too-long`, that names the length and
  `PLANRUN_SCRATCH_DIR`. It never fails later in git or a build tool. Elsewhere there is no
  budget.
- **No `CARGO_TARGET_DIR`.** planrun's own target directory in the run reaches about 225
  characters under the default root (the worktree plus `target\debug\incremental\…`, about 130).
  planrun sets no tool-specific variable in the run; the 240 budget leaves the room.
- **Tests:** a unit test of the run path under the default root (a 47-character stem fits with
  a 125-character path, 48 is refused); two scratches with one stem get two run folders; on
  Windows, an `e2e` generate under a `LOCALAPPDATA` of the fixture's own runs a tracked path that
  puts a file 236 characters deep in the worktree (262 in the old layout), and refuses one at
  241 before any run folder exists.

## D114 The run folder goes when the run ends

Amended by D122 (the kept header says fresh or resumed; `--resume` keeps build output).

Amends D113. D113 kept `<scratch>/r/<8 hex>` after the run until the next run of the stem or
`planrun scratch prune`. Every plan has a new stem, so each one left its worktree and build
output behind: 7.1 GB for P14.

- **`generate` removes the run folder when the run ends, whatever the verdict.** The worktree
  goes through git (`worktree remove --force`, then `worktree prune`), then the folder. Nothing in
  it is needed afterwards: the verdict, the blob ids and the summary lines are in the plan or the
  JSON verdict. `r/` itself stays, empty, so `scratch list` still counts the scratch as generated.
- **`--keep-run`** keeps a failed run's folder, for `--resume`. Never by default: failed runs are
  where disk use piles up. Without it, a failed run's folder goes too and its path is printed with
  the error; `--resume` then refuses and names `--keep-run`. A run killed before it ends (a
  crash) leaves its folder, and `--resume` goes on from it as before.
- **A folder that cannot be removed** (a file held open, for example by a daemon a build step
  started) is a warning with its path; `generate` exits with the run's own code.
  `planrun scratch prune` removes it with the scratch.
- **Tests (e2e):** after a passing `generate`, `r/` is empty and the clone has no other worktree;
  a failed run without `--keep-run` leaves no folder and `--resume` names the flag; with
  `--keep-run` the folder stays, and `--resume` passes and then removes it.

## D115 A task without files in a generated plan

Amends D27 for formats whose manifest is required (assay). The assay writer puts `**Files**`
in every task, also a `commit = false` task that has no files, and the parser refused a marker
without items (`manifest-item`), so a zero-commit `planrun generate` (`<head>..<head>`, D105)
always failed its round trip.

- **Where the manifest is required, a marker without items declares no files.** The manifest
  checks still run on the task, so any file change in it is `manifest-undeclared`. Leaving the
  marker out is still `manifest-missing`: a task says that it has no files.
- **Where the manifest is optional, a marker without items stays `manifest-item`**: such a task
  leaves the marker out.
- **A `skip` reason that reads as a manual step** ("by hand", "manual step", "Rens runs") is
  refused by `generate` with its command, as a note is. The reason goes into the verification
  note, which holds no manual marker (it would read back as a Manual block and fail the round
  trip).

## D116 A mismatch records its reasons

The journal's `answer` record gets `why: [string]`: the lines the mismatch question showed under
`MISMATCH (...)`, each missed expectation (`exit: expected …`, `expected line <n> not found: …`),
then the commit problem (D79), if any. The text is the question's own
(`QuestionKind::why`, `ui::mismatch_line`).

- **Only for `question: "mismatch"`**, and left out when empty. An older journal without it
  reads (`#[serde(default)]`). The journal's `v` stays 1: the field is additive and optional,
  as `repo` on `action-start` was (D101).
- **On `answer`, not `action-end`:** a mismatch is a question, and a retry asks again with new
  reasons. `action-end` records an attempt's outcome for every action kind, most of which have
  no mismatch. The gate's reasons are already journaled (`gate-override`).
- **Where it shows:** the journal is the record. The TUI run view's event log puts the `why`
  lines under "answered mismatch: …". `planrun status` and History show no answers, and still
  show none.
- **Why:** a mismatch in DevReady's effects-contract plan left a journal that said `outcome:
  failed`, `status: Exited(0)` and nothing else; the cause had to be reconstructed from the
  `action-start` snapshot (P16 spec §2.2).

## D117 The commit check reads the disk after the commit script

Amends D79. A Commit counts as made when HEAD moved by exactly one commit on the HEAD before it
and that commit's tree holds the task's paths **as they are on disk when the commit script
ended** (absent paths absent). D79 compared it with the disk when the Commit started.

- **Why:** a commit script that writes a task path itself (a generator, `cargo fmt`) commits the
  new blob, which is what it should commit; the start snapshot called that a mismatch. DevReady's
  effects-contract plan hit it: its commit block generated `devready-effects.json` and committed
  it, and planrun reported a mismatch (P16 spec §2.2). Hand-written superpowers plans put
  generators in the commit step; generated plans (D105) never do, and are unaffected: their blob
  gate (D104) runs before the commit, and their commit scripts only stage.
- **The `action-start` snapshot stays** as it is: journaled, and what resume uses to tell
  whether the Commit started.
- **What still fails:** a commit script that leaves a task path changed but uncommitted (it
  staged too little), a script that changes a task path after its `git commit`, HEAD that did
  not move, and HEAD that moved by other than one commit.
- **The reason names both sides:** "the commit does not hold the task's files as they are on
  disk: `<path>` is `<commit blob>` in the commit and `<disk blob>` on disk", each blob as 10
  hex digits or `absent`. The old wording named only the path.
- **Resume (D77)** applies the same rule to a Commit that was running: the journaled paths as
  they are on disk now. Before, it used the `action-start` snapshot, the same defect; the P16
  spec said resume already read the disk, which the code did not. `head_verdict` now returns a
  `WorkspaceError`, since it reads the disk.

## D118 `generate` keeps a failing script's output

`generate` keeps only each script's summary lines, and D114 removes the run folder when the run
ends, so a failure's output was lost; after a failure and a passing `--resume`, nobody could name
the failing case (DevReady 1.28.0's daemon suite, P16 spec §5).

- **What is kept:** the full output of the script that ends the replay as a failure: the one a
  `mismatch` question is about (an exit, a missing summary line, a commit that does not hold the
  task's files, a session that died), or the script whose output is current when the run stops
  at any other question about it (a confirmation). Passing scripts keep only their summary lines.
- **Where:** `<scratch>/kept/`, beside `clone/` and `r/`; it outlives the run folder. Nothing
  goes into the repository (hard rule 6: the scratch area is planrun's own).
- **The file:** `<yyyyMMdd-HHmmss>-<task id>-s<step>-a<action>.log` (UTC, step and action from
  1), UTF-8, LF: a header (planrun's version, the range, the scratch, the run's key; the task,
  step and action with the command's first line; `status:`; a `why:` line per reason, the text
  of D116), `---`, then every output line, stderr lines prefixed `! `.
- **Bounds:** at most 1 MiB of output per file: past it, the first 64 KiB, a line
  `… <n> lines left out …`, then the last 960 KiB, cut at line boundaries (the tail is where a
  test summary is). At most 20 files per scratch: a new file past that removes the oldest by name
  first.
- **Retention:** kept output lives as long as its scratch, until `planrun scratch prune`
  removes the scratch. A later `generate` never removes it, a passing `--resume` included. Only
  the 20-file cap removes files.
- **Summary:** for each file written, `planrun: kept <path>` after the error line (on stdout,
  after the error, so the two stay in order), and the JSON verdict's `kept: [path, …]`, left out
  when empty. The verdict's schema stays 1: the field is additive. `run::generate` returns the
  kept paths beside its result (`Generated`).
- **Not kept:** log files the plan names. A suite that prints its failing case to stdout is in
  the kept file; copying logs needs a prose field and a size rule of its own. Revisit if a kept
  file ever lacks the answer.

## D119 `generate` refuses a run that would stop, before it starts

P17 spec §3. A Destructive derived step in ordo's P1b was found only when the replay reached
it, after the tasks before it had built and tested.

- **Before the run folder is made**, `generate` decides every action of the draft with the
  run's own policy (`--auto read,build,modify`) and classifier (DevReady's and the repo file's
  classes, as `run` builds them, from the clone). An action that gets a typed `yes` (a
  Destructive script, D69) and that the prose file does not skip would stop the run: they are
  all refused in one error, code `needs-question`, one line each with the task, step, action and
  the classifier's reasons. `--no-replay` runs nothing and checks nothing.
- **Only the typed `yes`.** The run's `Ui` answers every question without a typed answer with
  "run" (an `Ask`, a file outside the task's files) and acknowledges Manuals, so a typed `yes` is
  the one decision that stops it. The preflight lists exactly what would stop the run; the run's
  own check stays.

## D120 Every file plan text cannot carry, at once

Amends D105's content rule. P17 spec §4.

- **Which content.** A file of a task's commit cannot be plan text when it is over 1 MiB, not
  UTF-8, or holds a control character: a C0 control other than TAB and LF, DEL, or a C1 control
  (Unicode's `Cc`). D105 refused only CR. The parser turns CR into LF; the others went into the
  plan as they were, and `planrun show` and the TUI printed them, escape sequences included.
- **One error for the whole range.** `build` collects every such file of every task and refuses
  once, code `unwritable-content`, one line per file in task and path order, naming the control
  characters (`CR`, `ESC`, `NUL`, else `U+XXXX`, in the order they first occur). Other refusals
  (the prose file, the range) still end the build at once. A file a prose `derived` entry
  produces is not checked: the command writes it.

## D121 `--scratch` from any folder

Amends D107. P17 spec §5. `generate --scratch <stem>` took the repository's name from the
current work tree's folder, so in the scratch clone it looked for `clone-<stem>`, and its error
told the caller to make the scratch that existed.

- **The scratch is (origin, stem)**, and `scratch.toml` records both. `scratch::resolve` finds
  it in this order: the scratch whose clone the current work tree is (a folder `clone` in a
  scratch folder of the area), refused by name when its plan is another stem; the origin's,
  `<area>/<folder>-<stem>`; else the one scratch of the area whose `scratch.toml` names the
  stem: none is "no scratch for `<stem>`; make it in the origin repository with
  `planrun scratch new <stem>`", several are refused with their folders and origins.
- **Never a guess:** the match is on `scratch.toml`'s `plan`, not on folder names, and two
  scratches of one stem for two origins are refused outside both origins.
- `-o` is unchanged: a relative path is relative to the current folder.

## D122 The ledger: tasks that passed in an earlier run are reused

Amends D105 (`--since`) and D114. P17 spec §6. `--since` needs a verified plan, and a failed run
writes none, so a fail-fix-run loop replayed every task each time: ordo's P1b replayed P1-T21
to P1-T29 four times though they never changed.

- **`<scratch>/ledger.json`** (schema 1, the base, records) holds, per task id and fingerprint,
  the tasks that passed in any run of the scratch: planrun's version, DevReady's version (when
  one classed the plan), the time (UTC) and each script's summary lines by `<step>.<action>`.
  It is written whole and renamed into place after every run, passed or failed, before the run
  folder goes. Another base replaces it; at most 500 records, the oldest go. A ledger that
  cannot be written is a warning: the next run reuses less.
- **Passed:** a task with a commit whose run commit holds the source commit's blob for every
  file of its manifest; a task without a commit when a later task started or the run completed.
  A task whose scripts did not all start in this process (a resume) passed but is not recorded.
  **Failed:** the task the run stopped in, if it started, loses its record: a fingerprint that
  failed once is not reused.
- **Reuse:** without `--since` and `--fresh`, the longest leading run of tasks the ledger holds
  with the same id, fingerprint, planrun version and DevReady version. A prefix, never a gap:
  the run starts in a fresh worktree at the last reused commit, in a new session, as `--since`
  does. `--since` wins when given. `--fresh` reuses nothing and still records. `--resume` reuses
  what its interrupted run reused (the count is in the run folder) and refuses when the ledger
  no longer holds those tasks.
- **The plan says so:** the marker's `reused`, the intro's "unchanged since an earlier run of
  this scratch (<date>)" (or `--since`'s plan), the verdict's `reused_from: ledger | since`
  (additive, schema 1).
- **What reuse rests on:** the same parent and commit trees, prose entry, commands, classes,
  summary prefixes, planrun and DevReady. Tools outside the tree are not in it, as with
  `--since`. The plan's verification then rests partly on an earlier run of identical inputs,
  by default (Rens, P17 Q2).
- **The kept header (amends D114, D118)** ends with `(fresh)` or `(resumed, folder made <UTC>)`,
  and `, from <task>` when the run starts after reused tasks. Build output is never reused
  across runs except by `--resume`, which continues the same run: after a corrupt build cache,
  generate without `--resume`.

## D123 planrun derives what plan text cannot carry

Amends D105 (content), D120 and D68. P17 spec §7. ordo's PTY captures (CR and ESC) needed
hand-written derived steps, and the first form, `[IO.File]::WriteAllBytes` with a base64 decode,
classed Destructive and stopped the run.

- **When.** A file of a task's commit that holds control characters or is not UTF-8, and that
  no prose `derived` entry produces, gets a derived step `build` writes itself, in the task's
  "derived changes" step after the prose's, as a `Generated` entry. No new action kind. A prose
  entry for the path still wins. A file over 1 MiB stays refused (D120).
- **The text form** (UTF-8 with control characters): the content in a single-quoted here-string,
  each control character as a marker, `<CR>`, `<ESC>`, `<NUL>`, else `<U+XXXX>`; then
  `($t -replace "`r", '')` (a plan checked out with CRLF puts CR into the here-string), one
  `.Replace` per marker, `+ "`n"` when the file ends in LF, `Set-Content -NoNewline -Encoding
  utf8NoBOM`.
- **The bytes form** (not UTF-8, or content that holds a marker's text, or a line starting with
  `'@`): base64 lines of 76 in a here-string, `-replace '\s', ''`, `Set-Content -AsByteStream
  -Value ([Convert]::FromBase64String($b))`.
- **Both** make the file's folder (`New-Item -ItemType Directory -Force -Path (Split-Path
  -Parent $p)`; not `mkdir`, which is the system's on Linux and macOS) when it is not the
  root, and end in a SHA-256 check of the written file against the blob that `throw`s with the
  path. The task's commit gate checks the blob afterwards, as for any file. A file with CR in a
  repository with `core.autocrlf=true` needs `-text` in `.gitattributes`, as the commit itself
  did; the blob check refuses it otherwise.
- **The classifier (amends D68):** `PURE_STATIC` holds exact (type, method) pairs, lowercase:
  `convert::frombase64string` and `system.convert::frombase64string`. Such a call adds no class;
  its arguments are still walked. No other `[Convert]` method and no other type changes. Both
  forms class as Modify, part by part, with no template match.
- **No dependency:** the base64 encoder is a few lines of std (D9).

## D124 The console renders escape sequences in command output

P18 spec §3. Tools that force colour (npm/npx test runners, `cargo --color always`) wrote ESC
and `[32m` into the TUI's console as text, and the width count was wrong.

- **Where:** only the TUI's console. `planrun-tui/src/ansi.rs` splits each output line into
  styled spans; it is pure and knows no theme. The journal, `planrun run`'s line output (the
  terminal interprets the bytes) and generate's kept output (D118) keep the raw bytes.
- **SGR** (`ESC [ … m`) sets the style: reset, bold, dim, italic, underline, inverse and their
  clears, the 16 named colours, `38;5;n` / `48;5;n` and `38;2;r;g;b` / `48;2;r;g;b`. An
  unknown parameter is ignored; a 38 or 48 without its parameters ends the sequence.
- **Dropped, never shown:** every other CSI (cursor moves, erase line), OSC (ended by BEL or
  `ESC \`; a hyperlink's text stays), `ESC` and the byte after it, other control characters, and
  an unterminated sequence at the end of the line.
- **A CR inside the line** discards the text before it (a progress bar shows its last frame); a
  tab becomes spaces to the next multiple of 8 cells.
- **Each line starts at reset:** stdout and stderr interleave, and a block can stop in the middle
  of a sequence.
- **Colours on the theme:** red is `err`, green `ok`, yellow `warn`, blue and cyan `act`,
  magenta `meta`, black `fg3`, white `fg2`, bright white `fg`. Indexed and RGB colours pass
  through. Without a foreground, stdout stays `fg` and stderr `warn`. Inverse is ratatui's
  `REVERSED`.
- **No dependency** (D9): `ansi-to-tui` is tied to a ratatui version and knows no theme; the
  parser is a page of std.

## D125 The TUI offers to prune the plan's scratch clones after a completed run

Amends D107. P18 spec §5. A generated plan's scratch clone is only useful until the plan has run,
and `planrun scratch prune --plan <stem> --executed` was seldom run: the clones held GB of build
caches.

- **When.** A run the TUI started or resumed ends `completed`: a background job looks for the
  scratch clones of the plan's stem whose `scratch.toml` origin is this repository (as given,
  then canonicalized) and whose state is executed (`scratch::executed_of`). Only those are read
  for their state and sized. A run that stopped or failed looks for nothing.
- **The prompt** opens in the console's region when the job finds any: the count, the stem, the
  size in MB as `planrun scratch list` prints it, each folder. `y` prunes, `n` or `esc` keeps.
  The Ctrl-C end confirm (D91) comes first when both are open. `p` opens it again while clones
  are left and none is being removed; the footer shows `p prune <n> clones`.
- **The removal** is a background job: `scratch::remove` for each clone in turn (it still refuses
  a folder without `scratch.toml`), one console line per clone, then a summary. A clone that
  could not be removed stays offered.
- **Scope:** this plan's clones from this repository only; never another plan's, another
  repository's, or one in state new or generated.
- **The area** is `PLANRUN_SCRATCH_DIR` and the rest of D107's variables, from the TUI's context
  first (the tests' fixture), then the process's.
- **Amends D107:** besides `planrun scratch prune --apply`, the TUI removes scratch folders,
  after this confirm. What writes the scratch area (D106) does not change.
