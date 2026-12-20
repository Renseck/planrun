# P17: generate fails once, early, and retries cheaply — design

Status: approved 2026-12-20 (Rens: "generate the plan"), with the recommended answers to Q1–Q4.
Date: 2026-12-20. Base: `main` at `e9d40ae` (0.4.3, P16).

## 1. Scope

Getting a plan out of `planrun generate` took several attempts in each of ordo's phases (P0,
P1a, P1b). Each attempt replays 19 or more tasks with Rust builds. P1b took five runs. This
phase removes the causes that are planrun's, and makes the retry that remains cheap.

| Task | What | Decision |
|---|---|---|
| P17-T1 | Class preflight: a command the run would stop on is refused before the run | D119 |
| P17-T2 | Content preflight: every file plan text cannot carry, in one error; every control byte counts | D120 (amends D105) |
| P17-T3 | `--scratch <stem>` resolves from any folder | D121 (amends D107) |
| P17-T4 | The ledger: tasks that passed in an earlier run of the scratch are reused | D122 (amends D105, D114) |
| P17-T5 | planrun writes the derived step for a file plan text cannot carry | D123 (amends D105, D68) |
| P17-T6 | Version 0.5.0 (Q1) | — |

**Why this order:** time saved per unit of risk. T1 and T2 are pure checks before the run. T3
is a lookup that refuses whenever it would guess. T4 saves the most time but changes what
"verified" rests on. T5 adds the most new surface: two generated script forms and one
classifier entry. T5 builds on T2's list of refusals. Every task leaves the gate green.

## 2. Findings

Evidence: the code at `e9d40ae`, the scratch `ordo-p1b-pipelines` (its `kept/` logs and
`prose.toml`), and the ordo session's transcript of 2026-12-20. Nothing in ordo or its scratch
was changed.

The five P1b runs:

| Run | Range | Flags | Ended |
|---|---|---|---|
| 1 | `6bcc334..HEAD`, cwd the scratch clone | — | refused before the run: CR bytes in P1-T22 |
| 2 | `6bcc334..fd14439`, cwd the origin | — | stopped at P1-T22: a derived step classed Destructive |
| 3 | `6bcc334..fd14439` | `--keep-run` | failed at P1-T33: a test failure (`echeck`, a busy executor lock) |
| 4 | `6bcc334..f08824c` (a fixup of T30 and later) | `--keep-run` | failed at P1-T21: `LNK1103: debugging information corrupt` |
| 5 | `6bcc334..f08824c` | `--keep-run` | passed |

Before run 1, a run from the scratch clone had failed to find the scratch (§2.3). No run used
`--since`.

### 2.1 CR bytes (run 1)

`file_block` (`crates/planrun-generate/src/build.rs:409-436`) refuses a file with CR bytes,
non-UTF-8 content, or more than 1 MiB, unless the prose file derives it. The parser turns
every CR into LF (`crates/planrun-parse/src/source.rs:40-46`), so the refusal is right, and the
caller used planrun as documented (D105). Two gaps are planrun's:

- **One refusal at a time.** `build` returns on the first one (`build.rs:115`, the `?` after
  `build_task`). The refusal comes before the run, so each costs seconds, but two files mean
  two rounds.
- **Only CR is checked.** ESC, NUL and the other control bytes pass (`build.rs:433`). A file
  with raw ESC and no CR goes into the plan text as it is, and `planrun show` and the TUI print
  it to the terminal: escape sequences from a plan reach the terminal. This is a latent bug.

ordo then wrote two derived steps by hand: a single-quoted here-string with `<CR>` and `<ESC>`
markers, `.Replace(...)`, `Set-Content -NoNewline -Encoding utf8NoBOM` and a SHA-256 check.
That form is sound. It should be planrun's, not each caller's.

### 2.2 The Destructive class (run 2)

The first form was `[IO.File]::WriteAllBytes((Join-Path (Get-Location) $p),
[Convert]::FromBase64String('…'))`. The pwsh splitter classes a static call Destructive unless
its type is in `PURE_TYPES` (`crates/planrun-exec/src/policy/pwsh.rs:21`, `:419-461`).

**The class was right for the script.** `WriteAllBytes` writes to a path computed at run time,
which no classifier can bound. Adding `[Convert]` to the pure types would not have passed this
script. The decode itself is pure; §7 lets exactly that one call through.

**A gap in planrun cost run 2 a replay of P1-T21.** `generate` knows every command's class
before the run: `fingerprints` classifies them (`crates/planrun-generate/src/run.rs:1007`),
and `Policy::decide` is a pure function (`crates/planrun-exec/src/policy/decide.rs:88-125`).
The Destructive step was found only when the run reached it.

### 2.3 `--scratch` and the current folder

`find` (`crates/planrun-cli/src/generate.rs:99-118`) takes the repository's name from the
folder name of `git rev-parse --show-toplevel`. In the scratch clone that is `clone`, so it
looks for `clone-p1b-pipelines`. D105 says to run from the origin, so the caller deviated. But
the error is planrun's fault: "make it with `planrun scratch new p1b-pipelines`" sends the
caller to make a scratch that exists.

### 2.4 The kept run folder (run 4)

The ordo session concluded that run 4's corrupt object "came from the build cache in the run
folder I kept from run 3", and deleted the folder by hand. **The code says otherwise.** Run 4
was a fresh run: another head, no `--resume`. `prepare`
(`crates/planrun-generate/src/run.rs:432-469`) removes the worktree through git and then the
whole run folder before the worktree is made again. A `--resume` with another draft is refused
(`run.rs:441-451`). So run 4 built from an empty `target/`, and the jiff object was corrupted
in run 4's own build: a transient linker or file-access failure (for example a scanner holding
the file). Run 5 passed because it was a second clean build. The folder deleted at 13:38 was
run 4's own, kept by `--keep-run`; deleting it changed nothing.

There is no planrun bug, but there is a diagnosis gap: the kept log's header
(`crates/planrun-generate/src/kept.rs`, D118) names the run by its key, `a4c5fafb`, the same
for every run of the stem. Nothing says whether the run was fresh or resumed.

### 2.5 Nothing was reused

`reused` is 0 whenever `--since` is absent (`run.rs:220-222`). It could not have been given:
`--since` needs a verified plan (`crates/planrun-generate/src/since.rs:23-48`), and a failed
run writes none. So reuse is unreachable in the loop where it matters: fail, fix, run again.

The fingerprint is not wider than the task (`run.rs:986-1020`): the parent and commit trees,
the task's prose entry, its commands with their class and skip flag, and the summary prefixes.
Only the summary prefixes are shared by all tasks, and a change to them must invalidate every
task, since the recorded lines depend on them. The fixup of T30 and later left the trees of T21
to T29 alone, so their fingerprints would have matched.

## 3. D119: class preflight (P17-T1)

**Rule.** Before the run folder is made, `generate` decides every action of the draft plan
with the policy and classifier the run uses (`Policy::decide`, `--auto read,build,modify`).
It refuses, before any replay, when an action would get a decision that `GenerateUi` does not
answer:

- `TypedYes` (Destructive) or `Ask(class)`, for a script the prose file does not skip;
- `AskUnscoped` (a file outside the task's manifest; a generated plan should never have one,
  so this is a guard).

A command the prose file skips is answered "skip" by the run, and a Manual is acknowledged:
neither is listed.

**The classifier is the run's.** `generate_once` builds it as `run` does: `devready::for_plan`
and `repo_file::for_plan` over the draft. The only difference is the session root, the clone
instead of the worktree. Both give the same DevReady module and the same origin URL, so the
same repo file. The run's own check stays: the preflight finds problems earlier, it does not
replace the check.

**The error.** One error, code `needs-question`, that lists every action:

```
planrun: error[needs-question]: 2 commands would stop the run (--auto read,build,modify):
  P1-T22, step 3, action 2 (derived): Destructive: a static call [io.file]::writeallbytes(
  P1-T24, step 4, action 1 (Gate): Destructive: unknown command `foo`
```

The reasons are `Classification::reasons` (`policy/mod.rs:46-56`, `explain`). An `Ask` line
names the class. `GenerateError` gets a variant `NeedsQuestion(Vec<String>)`.

**Where.** A function `preflight::questions(plan, policy, classifier, skips) -> Vec<String>`
in planrun-generate, called in `generate_once` after the draft check and before `--since` and
`prepare`. `--no-replay` skips it: nothing runs.

**Tests.**

- e2e (`crates/planrun-cli/tests/generate.rs`): a prose command `Remove-Item -Recurse x` in T2
  and a derived step with `[IO.File]::WriteAllBytes(…)` in T3 give exit 1, code
  `needs-question`, both lines, no run folder under `r/` and nothing in `kept/`.
- Unit: a skipped command is not listed; a Manual is not listed; an `Ask(Modify)` cannot
  happen under the run's auto list, but an Apply-intent script would be listed.
- Parity: for every action of the synthetic plans, `questions` lists exactly the actions whose
  `Policy::decide` is not `Auto`, `Show`, `Wait` or a prose skip.

## 4. D120: content preflight (P17-T2)

Amends D105's content rule.

**Every file at once.** `build` collects every content refusal over all tasks and returns one
`GenerateError::Content(Vec<ContentRefusal>)` (task, path, why). The code stays
`unwritable-content`. The message lists one line per file:

```
planrun: error[unwritable-content]: 3 files cannot be written as plan text:
  P1-T22 tests/fixtures/parsers/x/12-run-tty.txt: control bytes (CR, ESC)
  P1-T22 tests/fixtures/parsers/x/13-rerun-tty.txt: control bytes (CR, ESC)
  P1-T23 assets/logo.bin: not UTF-8
```

Other refusals (`Refused`, `Range`) still end the build at once: they are about the prose file
or the range, not about content, and the order of checks stays as it is.

**Which bytes plan text cannot carry.** Not only CR: every C0 control character except TAB
and LF, DEL, and the C1 controls (U+0080 to U+009F). Also non-UTF-8 content, and files over
1 MiB (unchanged). The message names the control characters found (CR, ESC, NUL, or `U+00XX`).

**After T5** these refusals are rare: T5 writes the derived step itself for control bytes and
non-UTF-8 content. What stays refused is a file over 1 MiB that no prose `derived` entry
produces. T2 ships first and on its own because it fixes the latent ESC bug (§2.1) without new
script forms.

**Tests.** Unit tests of `build` on a fixture repository: a CR file and an ESC-only file in one
task and a non-UTF-8 file in another give one error with three entries, in task and path
order; a file with TAB and LF only is written as text; a file that a prose `derived` entry
produces is not listed. `tests/corpus/invalid/` gets no file: this is a generate refusal, not a
check rule.

## 5. D121: `--scratch` from any folder (P17-T3)

Amends D107. The scratch is (origin, stem); `scratch.toml` records both. `find` resolves it in
this order:

1. **In a scratch clone.** If the top level is `<area>/<dir>/clone` and `<dir>/scratch.toml`
   exists, that is the scratch. If its `plan` is not the stem given, refuse:
   "this is the scratch clone of `<plan>`, not `<stem>`".
2. **In the origin.** As now: `<area>/<origin folder name>-<stem>`.
3. **Anywhere else, or nothing found in step 2.** Every folder of the area whose
   `scratch.toml` has `plan = <stem>`. One: that scratch. Several: refuse and list them with
   their origins. None: "no scratch for `<stem>`; make it in the origin with
   `planrun scratch new <stem>`".

Step 3 after a miss in step 2 matters when the origin's folder was renamed after the scratch
was made. The match is on `scratch.toml`'s `plan`, never on the folder name.

**`-o` is unchanged:** a relative path is relative to the current folder. The skill tells the
agent to run from the origin and give `-o` relative to it, as now.

**Why resolve, and not only a better error:** the scratch knows its origin, so the answer is
never a guess. Whenever it would be one (two repositories, one stem), the lookup refuses.

**Tests (cli, under the fixture's `PLANRUN_SCRATCH_DIR`).** From the origin; from the clone;
from a subfolder of the clone; from a folder outside any repository with one matching scratch:
all find it. Two origins with one stem, from outside: refused, both listed. From the clone of
another stem: refused, both stems named. No scratch: the new message.

## 6. D122: the ledger (P17-T4)

Amends D105 (`--since`) and D114.

### 6.1 What it is

`<scratch>/ledger.json`, beside `clone/`, `r/` and `kept/`. It records the tasks that passed in
any run of this scratch, by fingerprint. The next `generate` reuses the leading tasks whose
fingerprints it holds, as `--since` does, without needing a previous plan.

```json
{"schema":1,"base":"<full id>","records":[
  {"task":"P1-T21","fingerprint":"3f9a…","planrun":"0.5.0","devready":"1.28.0",
   "at":"2026-12-20T13:27:37Z","lines":{"3.2":"gate exit code: 0", "4.1":"committed P1-T21"}}
]}
```

`lines` holds each script's recorded summary lines by `<step>.<action>`, as the final plan
would record them (`summary` over the prose's prefixes). Blob ids are not stored: a reused
task's blobs are its commit's, as with `--since` (`record_blobs`, `run.rs:817-831`).

### 6.2 When a task is recorded

After the run returns, passed or failed, and before the run folder is removed (the worktree is
still there):

- **A task with a commit** passed when the run's commit for it exists after the start commit
  and the blob of every file in its manifest equals the source commit's: the same comparison
  `record_blobs` makes. On a failed run, the commits up to the failing task are checked one by
  one; the task that failed has no commit, or a commit whose blobs differ.
- **A task without a commit** (`commit = false`) passed when the journal shows the next task
  started, or the run completed.
- **A task that failed** (a mismatch on one of its scripts, or its commit check) removes its
  record for that fingerprint, if there is one. A fingerprint that has both passed and failed
  is flaky, and a flaky task is not reused.

The ledger is written whole to a temporary file in the scratch and renamed over the old one. A
different `base` replaces the ledger. At most 500 records; past that, the oldest by `at` go.

`run` today returns its outputs only on success. It changes to return what it captured, and
the run's error separately, so a failed run's lines reach the ledger.

### 6.3 When a task is reused

Without `--since` and without `--fresh`, the reused tasks are the longest leading run of tasks
for which the ledger has a record with:

- the same task id and fingerprint;
- the same planrun version (the recorded lines come from planrun's own summary code);
- the same DevReady version, or none in both (a DevReady function's behaviour is not in the
  fingerprint, only its class).

A prefix, never a gap: a task's run state carries forward (the session, build caches), and the
run starts in a fresh worktree at the last reused task's commit, in a new session, as `--since`
and resume do (D77). Records from different runs may make up the prefix: each passed on
identical trees, commands and classes.

`--since <plan>` stays and wins when given. `--fresh` ignores the ledger for reuse; the run
still writes it. `--resume` goes on from its own run as now; its tasks are recorded at the end.

### 6.4 What the plan says

The marker's `reused` is the count, as now. The intro's reuse sentence names the source:
"Tasks P1-T21 to P1-T29 are unchanged since an earlier run of this scratch (2026-12-20)
(same commits, prose and classes): their results come from that run." With records from
several runs, the dates are listed. The JSON verdict gets `reused_from: "ledger" | "since"`,
left out when nothing is reused; the schema stays 1 (the field is additive).

### 6.5 The kept header (item 4)

The kept log's first line gets the run's kind: `…, run a4c5fafb (fresh)` or
`…, run a4c5fafb (resumed, folder made 2026-12-20T13:27:37Z)`, and `(from P1-T30)` when the
run starts after reused tasks. `--keep-run`'s status line says the same. D114 gets one sentence:
`--resume` keeps the run's build output, so a corrupt build cache needs a run without
`--resume`. The rule stays: build output is never reused across runs except by `--resume`,
which continues the same run.

### 6.6 Correctness

A reused task ran green on the same parent tree, commit tree, prose entry, commands, classes,
summary prefixes, planrun and DevReady. What the fingerprint does not see is what `--since`
already accepts: tools outside the tree (a toolchain not pinned by the repository), and a task
that passes only sometimes (a flaky task that failed once is excluded, §6.2). **This changes
what the plan's verification rests on by default** (Q2).

### 6.7 What it saves

For P1b: run 3 starts at P1-T22 (T21 passed in run 2), runs 4 and 5 start at P1-T30 (T21 to
T29 passed in run 3). About 28 task replays with Rust builds fewer.

### 6.8 Tests

E2e (`crates/planrun-cli/tests/generate.rs`, the greeter fixture):

- T2's gate fails; the ledger holds T1. A rebased fix of T2 and a new `generate` report
  `reused 1`, start at T2, pass the round trip; the plan's T1 blobs are the commit's, its lines
  the ledger's.
- No reuse when T1's tree changed, when the summary prefixes changed, with another base, with
  another planrun version in the record (edited ledger), or with `--fresh`.
- `--since` given: the ledger is not used.
- A task that passed in one run and failed in the next (same fingerprint, a gate that reads a
  file outside the tree) is not reused after the failure.
- A crash in T1's commit step (the journal observer, as in `runner.rs`) leaves no record for T1.
- The kept header says `(fresh)` for a new run and `(resumed, …)` after `--keep-run` and
  `--resume`.

Unit: the ledger's read, write (rename), base replacement and 500-record cap.

## 7. D123: planrun's derived step (P17-T5)

Amends D105 (content) and D68 (the classifier).

### 7.1 When

A file of a task's commit that T2 would refuse for control bytes or non-UTF-8 content, and
that no prose `derived` entry produces, gets a derived step that planrun writes. The path
becomes a `Generated` manifest entry, and the script goes into the task's "derived changes"
step after the written files, as a prose derived step does. No new `ActionKind` (hard rule 4).
A prose `derived` entry for the path still wins. A file over 1 MiB stays refused (T2).

### 7.2 The text form

For UTF-8 content with control characters. Each control character becomes a marker: CR `<CR>`,
ESC `<ESC>`, any other `<U+XXXX>` (four hex digits, upper case). The file's LF stays a line
break, TAB stays TAB.

```powershell
$p = 'tests/fixtures/parsers/x/12-run-tty.txt'
$t = @'
PLAY [ordo fixture play] ***<CR>
<ESC>[0;32mok: [alpha]<ESC>[0m<CR>
'@
$t = ($t -replace "`r", '').Replace('<CR>', "`r").Replace('<ESC>', "`e") + "`n"
$null = mkdir -Force (Split-Path -Parent $p)
Set-Content -LiteralPath $p -Value $t -NoNewline -Encoding utf8NoBOM
$h = (Get-FileHash -Algorithm SHA256 -LiteralPath $p).Hash
if ($h -ne '<sha256 of the blob>') { throw "${p}: sha256 $h" }
"wrote $p"
```

- `-replace "`r", ''` comes first: a plan file checked out with CRLF puts CR into the
  here-string. After it, the result does not depend on the plan file's line endings.
- One `.Replace` per marker the file uses, `"`u{XXXX}"` for a `<U+XXXX>` marker.
- `+ "`n"` only when the file ends in LF; the here-string drops the last line break.
- `mkdir -Force` for a file in a folder the task adds.
- **The bytes form instead** when the content contains the text of any marker it would use, or a
  line that starts with `'@` (it would end the here-string).

### 7.3 The bytes form

For non-UTF-8 content and the cases above. A Note says "binary, <n> bytes, sha256 <hex>"
before the script:

```powershell
$p = 'assets/logo.bin'
$b = @'
iVBORw0KGgoAAAANSUhEUgAA…
'@
$b = $b -replace '\s', ''
$null = mkdir -Force (Split-Path -Parent $p)
Set-Content -LiteralPath $p -AsByteStream -Value ([Convert]::FromBase64String($b))
$h = (Get-FileHash -Algorithm SHA256 -LiteralPath $p).Hash
if ($h -ne '<sha256 of the blob>') { throw "${p}: sha256 $h" }
"wrote $p"
```

Base64 in lines of 76 characters.

### 7.4 Why it is safe

The SHA-256 is the blob's. A wrong decode, a marker collision or a line-ending change fails at
the step, with the path; the task's commit gate checks the blob afterwards as before. The run
proves the form on the replay, and the round trip proves the plan text carries it.

### 7.5 The classifier (D68)

Both forms use only `Set-Content` and `mkdir` (Modify), `Split-Path` and `Get-FileHash` (Read),
`throw`, `if`, the `-replace` operator and `.Replace` (a pure method). The bytes form also calls
`[Convert]::FromBase64String`, which is Destructive today (`convert` is not a pure type).

A new list beside `PURE_TYPES`, `PURE_STATIC`, holds exact (type, method) pairs:
`convert::frombase64string` and `system.convert::frombase64string`, lower case. A static call
whose pair is on it adds no class. Its arguments are still walked as statements, so
`[Convert]::FromBase64String((Remove-Item x))` stays Destructive. No other `[Convert]` method
changes, and `PURE_TYPES` does not grow. There is no template match and no marker comment: the
form is Modify because each of its parts is.

### 7.6 Tests

- Classifier table rows (`policy/tests.rs`): `[Convert]::FromBase64String('QQ==')` Read;
  `[System.Convert]::FromBase64String('QQ==')` Read; `[Convert]::ToInt32('1')` Destructive;
  `[Convert]::FromBase64CharArray($a, 0, 1)` Destructive;
  `[Convert]::FromBase64String((Remove-Item x))` Destructive. Both full forms: Modify.
- Unit (the form picker): CR and ESC give the text form; a file containing `<CR>` as text, a
  line starting with `'@`, and non-UTF-8 content give the bytes form; a file without a final
  LF; a `U+0007` marker.
- Shell (`crates/planrun-exec/tests/shell.rs`, `PLANRUN_REQUIRE_SHELLS=1`): each form, written
  into a script file with LF and with CRLF line endings, run in pwsh, writes bytes whose
  SHA-256 is the expected one.
- E2e: the greeter fixture with a `-text` file of CRLF and ESC lines and a binary file
  generates a verified plan with no prose `derived` entries, and `planrun run` of that plan
  reproduces both blobs (blob check passes).

## 8. Not in P17

- **Retrying a transient failure inside one run.** Run 4's linker failure needed a clean
  rebuild. An automatic retry would hide a flaky task behind "verified by one run". With the
  ledger, a fresh run after such a failure costs only the tasks from the failing one on.
- **A tool-specific cache cleanup on `--resume`** (`git clean -X` in the worktree). planrun sets
  nothing tool-specific (D113), and ignored files are not only build output.
- **Reuse with a gap** (a changed task in the middle, unchanged tasks after it). The later tasks
  ran on other trees.

## 9. Docs and backlog

- `docs/decisions.md`: D119 to D123. D105, D107, D114 and D68 get "Amended by" lines.
- `docs/roadmap.md`: a P17 section.
- `docs/architecture.md`: `ledger.json` in the scratch layout; the preflights in generate's
  flow.
- `CLAUDE.md` layout: the new modules of planrun-generate (`preflight`, `ledger`, `encode`).
- The `planrun-generate` skill: run from the origin or anywhere; derived steps for control
  bytes and binary files are planrun's; the ledger and `--fresh`; a failure before the run lists
  everything to fix at once; read the kept header's fresh/resumed before blaming a build cache.
- `planrun claude plugin` after the `--fresh` flag (the command list).
- A handover `docs/handovers/2026-12-xx-p17-to-p18.md` at the end.

## 10. How the plan is made

As for P13 to P16: one commit per task in a planrun scratch, each with the gate green (fmt,
clippy, test, also with `e2e` and `conformance`). Then `prose.toml`,
`planrun generate <base>..HEAD --scratch <stem> -o docs/plans/<stem>.md`, `planrun check` and a
dry run. The binary that generates is built from the scratch head and run from outside
`target`.

## 11. Open questions for Rens

- **Q1. Release at the end of P17?** Recommendation: yes, as T6, version 0.5.0. The default
  behaviour changes (the ledger reuses without a flag) and there is a new flag (`--fresh`);
  that is a minor version, not a patch.
- **Q2. The ledger reuses by default.** A generated plan's tasks may then rest on an earlier
  run of the same scratch, as `--since` allows today, but without being asked. Recommendation:
  by default, with `--fresh` to opt out and the intro naming the reuse. The alternative is
  opt-in (`--reuse`), which an agent in a retry loop would have to remember.
- **Q3. The bytes form's size limit.** A 1 MiB file is about 1.4 MB of base64 in the plan.
  Recommendation: keep 1 MiB for both forms. The alternative is 256 KiB for the bytes form,
  which keeps plans readable but refuses more.
- **Q4. Markers.** `<CR>`, `<ESC>`, `<U+XXXX>`, as ordo's hand-written form used. The
  alternative is `<U+XXXX>` for every control character, which is uniform but less readable for
  the two common ones. Recommendation: the named two.
