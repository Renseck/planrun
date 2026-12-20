# P18: TUI fixes — run keys, coloured output, plan names, scratch prune — design

Status: approved 2026-12-20 (Rens: "approved, but make it release 0.5.1"); the prune prompt
opens on its own and `p` reopens it.
Date: 2026-12-20. Base: `main` at `a054eed` (0.5.0, P17).

## 1. Scope

Four problems found by using `planrun tui`. Each is independent and becomes its own task.

| Task | What | Decision |
|---|---|---|
| P18-T1 | `r` runs the plan, `R` runs from the selected task | — (restores docs/tui-design.md §6, §7) |
| P18-T2 | ANSI escape sequences in command output are rendered, not printed | D124 |
| P18-T3 | The Plans table's PLAN column takes the width that is free | — |
| P18-T4 | After a completed run, the TUI offers to prune the plan's executed scratch clones | D125 (amends D107) |
| P18-T5 | Version 0.5.1 | — |

P18 is a release: 0.5.1, a patch, since no command line, plan format or file format changes.

## 2. T1: `r` and `R`

**Finding.** docs/tui-design.md §7 lists `R / shift+R` as "run / run from this task", and §6
says the same for Plans and Inspect. The code binds only `Key::Char('R')`:

- `crates/planrun-tui/src/plans.rs:208`: `R` opens Inspect and runs.
- `crates/planrun-tui/src/inspect.rs:207`: `R` runs from the selected task
  (`Did::Run(from.filter(|t| *t > 0))`).

Lowercase `r` is unbound outside the policy picker. So the plain run key the design names
never worked. `shift+R` did both jobs.

**Change.**

- Plans: `r` and `R` both return `Outcome::Run`. As today, that opens Inspect
  (`app.rs:823`), where the run starts once the dry run is there.
- Inspect: `r` returns `Did::Run(None)`. `R` keeps today's behaviour, `Did::Run(from)` for
  the selected task when it is after the first task. Both still need the dry run
  (`self.dry.value().is_some()`).
- Inspect's policy picker keeps `r` for the Read class. The picker handles keys before the
  run keys (`inspect.rs:175`), so the two do not conflict.
- History's `R` (the resume preview) does not change.
- The footers, the chrome's narrow-screen key row (`chrome.rs:167`), the help table
  (`help.rs`) and docs/tui-design.md §6 and §7 show `r run…` and `R run from task`. The
  §7 row becomes `r / R | run / run from this task, with Inspect's policy`.

**Tests.** Plans: `r` and `R` give `Outcome::Run` for a parsed plan. Inspect: `r` gives
`Did::Run(None)` and `R` gives `Did::Run(Some(n))` with a later task selected. In the
picker, `r` toggles Read and does not run. The chrome test at `chrome.rs:181` is re-pinned.

## 3. T2: escape sequences in the console

**Finding.** `Run::output` (`run.rs:322`) stores the line text with only a trailing CR
removed. `Run::draw_line` (`run/draw.rs:311`) writes it with `Pen::text`. An ESC byte and
its parameters land in the buffer as characters: tools that force colour (npm/npx-based test
runners, cargo with `--color always`, pytest with `--color=yes`) show `[32m` noise, and the
width count is wrong.

`\033`, `\x1b` and `\u001b` are source spellings of the same byte, 0x1B. The stream carries
only the byte, so one parser covers all of them. Literal backslash text in the output (a
program that prints the four characters `\033`) is text, and stays text.

**Change: D124.** A new module `crates/planrun-tui/src/ansi.rs`, pure, no new dependency:

```rust
/// One run of text in one style.
pub struct Span { pub text: String, pub style: AnsiStyle }

/// `line` split into styled spans; escape sequences are interpreted or dropped, never shown.
pub fn spans(line: &str) -> Vec<Span>
```

`AnsiStyle` holds an optional foreground and background (`AnsiColor`: one of the 16 named
colours, `Indexed(u8)`, or `Rgb(u8, u8, u8)`) and the flags bold, dim, italic, underline and
inverse. The module does not know the theme. The draw code maps an `AnsiStyle` onto a ratatui
`Style`.

What `spans` handles:

| Input | Effect |
|---|---|
| `ESC [ params m` (SGR) | `0`/empty reset; `1` bold, `2` dim, `3` italic, `4` underline, `7` inverse; `22 23 24 27` clear them; `30–37`, `90–97` foreground; `40–47`, `100–107` background; `39`/`49` default; `38;5;n`, `48;5;n` indexed; `38;2;r;g;b`, `48;2;r;g;b` RGB. An unknown parameter is ignored; the others in the sequence still apply. |
| Other CSI (`ESC [` … final byte `0x40–0x7E`) | Dropped (cursor moves, erase line). |
| OSC (`ESC ]` … BEL or `ESC \`) | Dropped (hyperlinks, window titles); a hyperlink's visible text stays. |
| Other `ESC x` | Both bytes dropped. |
| A lone CR inside the line | The text before it is discarded: the last frame of a progress bar is what shows. The style state carries over. |
| Tab | Spaces to the next multiple of 8 cells. |
| Other C0 control bytes and DEL | Dropped. |
| An unterminated sequence at the end of the line | Dropped. |

Style state does not carry from one line to the next. Each `OutLine` starts at reset, because
lines from stdout and stderr interleave and a shell block can stop mid-sequence.

**Where it applies.** `Run::output` stores the parsed spans on the `Line` (a new field
`spans: Vec<Span>`, empty for every other label). `text` keeps the plain text (the spans'
text joined) for anything that reads it. `draw_line` for `Label::Out` and `Label::Err` writes
the spans one after another, each cut to the room that is left, with the ellipsis on the
last one cut. Width is measured on the span text, never on the raw line.

**Colours.** The 16 named colours map onto the theme so coloured output fits the palette:

| ANSI | Token |
|---|---|
| red, bright red | `Err` |
| green, bright green | `Ok` |
| yellow, bright yellow | `Warn` |
| blue, cyan, bright blue, bright cyan | `Act` |
| magenta, bright magenta | `Meta` |
| black, bright black | `Fg3` |
| white | `Fg2` |
| bright white | `Fg` |

Indexed and RGB colours pass through as ratatui `Color::Indexed` and `Color::Rgb`. Without
a foreground colour, stdout text stays `Fg` and stderr text stays `Warn`, as today. Inverse
swaps the resolved foreground and the line's background. Backgrounds are drawn as given.

**Not changed.** The journal, `planrun run`'s line output (the terminal interprets the
escapes itself) and generate's kept output (D118) keep the raw bytes.

**Tests.** `ansi.rs` has a table test, one row per line of the table above, plus: a 256-colour
and an RGB sequence, a reset in the middle of a line, two SGR sequences back to back, a
hyperlink's visible text, a CR progress line, and a multi-byte character next to an escape.
A grid snapshot (`grid.rs`) of a console with a coloured stdout line and a coloured stderr
line pins the drawing.

## 4. T3: the PLAN column

**Finding.** The Plans table gives PLAN a fixed 25 cells (`plans.rs:296` for the header,
`plans.rs:354` for the rows). Plan file names written by the planrun-generate skill have a
date prefix and run longer (`2026-12-20-p17-generate-retries.md` is 34 cells), so most are cut.

**Change.** The width of PLAN is computed once per draw from the table area, in one function
both the header and the rows use:

```
plan = max(25, table width − 2 (left margin) − 13 FORMAT − 6 TASKS − 12 CHECK − 14 RUN)
```

14 cells fit the longest RUN cell (glyph, space and `interrupted`). At 120 columns the table
is about 72 cells wide (the screen minus `DETAIL`, 48), so PLAN stays at about 25 cells, as
today. At 160 columns it gets about 40 more. A name longer than its cell is still cut with the
ellipsis.

The detail panel (`DETAIL`, 48 cells) does not change.

**Tests.** A unit test pins the width function at the minimum and above it. A grid snapshot
at 160 × 40 shows a 34-character name uncut.

## 5. T4: pruning the plan's scratch clones after a completed run

**Finding.** A plan generated with `planrun generate` leaves a scratch clone (D107) that is
only useful until the plan has run. `planrun scratch prune --plan <stem> --executed` removes it,
but nobody runs it, and the clones hold build caches of several GB.

`planrun_exec::scratch` has what the TUI needs: `area()`, `list(area, env)` (each `Listed`
with its `State` and `bytes`) and `remove(&scratch)`. `State::Executed` means the origin's
journal for the plan's stem ends in a completed run, which is the case right after the run
the TUI just finished.

**Change: D125.**

1. **When.** When the runner reports `RunMsg::Ended(Ok(f))` with `f.reason == None` (the run
   completed), the app starts a background job, `Job::Scratches { origin, stem }`. `origin` is
   the repository's root (`ctx.root`) and `stem` is the plan file's stem. A run that stopped
   or failed starts no job.
2. **What it finds.** The job calls `scratch::list` and keeps the clones whose
   `info.origin`, canonicalized, equals `origin` canonicalized, whose `info.plan` equals `stem`
   and whose `state` is `Executed`. It returns them with their total `bytes`. No scratch area,
   an area that cannot be read, or no match: the job returns an empty list and nothing is
   shown.
3. **The prompt.** A non-empty result opens a confirm in the dock's region, built like the
   Ctrl-C end confirm (`app.rs:726`, `run/draw.rs` `draw_end`):

   ```
   Prune 2 scratch clones of 2026-12-20-p17-generate-retries (1433.6 MB)?
   y prune · n keep
   ```

   It opens only while no decision dock and no end confirm is open. If one is open, the
   prompt waits until it closes. The size is in MB with one decimal, as `planrun scratch list`
   prints it (`megabytes`, `crates/planrun-cli/src/scratch.rs:96`). The TUI does not depend on
   planrun-cli, so that function moves to `planrun_exec::scratch` and both callers use it.
4. **Keys.** `y` prunes. `n` or `esc` closes the prompt and keeps the clones. In the Run view
   after a completed run, while the list is not empty, **`p`** opens the prompt again. The
   Run footer then shows `p prune 2 clones`. `p` is unused in the Run view (`ctrl+p` is a
   separate key).
5. **Removal.** `y` starts `Job::Prune(Vec<Scratch>)`, which calls `scratch::remove` for each
   clone in turn. The console gets one event line per clone (`✓ pruned <folder>`, or
   `✕ <folder>: <error>` as a warning) and a summary line. Clones that were removed leave the
   list, and clones that failed stay, so `p` offers them again. The removal runs in the
   background because deleting GB of build caches takes seconds.
6. **Scope.** Only the clones of this plan in this repository. Other plans' clones and
   clones in state `New` or `Generated` are never offered. `scratch::remove` keeps its guard
   (it refuses a folder without `scratch.toml`).

D125 records that the TUI may delete scratch folders after a confirm, which D107 reserved to
`planrun scratch prune`. Hard rule 6 is unchanged: the scratch area is still written only by
`planrun generate` and `planrun scratch`, and removing a folder after a confirm is the same
operation `planrun scratch prune` performs. docs/decisions.md gets D124 and D125, and
docs/tui-design.md §6 D and §7 get the prompt and the `p` key.

**Tests.**

- planrun-tui unit tests drive the app with a scripted job result. Ended(Ok) with no reason
  starts `Job::Scratches`. Ended with a reason or an error starts none. A non-empty result
  opens the prompt and an empty one does not. `n` closes the prompt and `p` reopens it. `y`
  starts `Job::Prune` with exactly the listed clones. A prompt that arrives while the dock is
  open waits for the dock to close.
- The job's filter is a pure function, `prunable(listed, origin, stem)`, with a table test:
  wrong origin, wrong stem, state `New`, state `Generated`, and a match.
- An exec-level test makes two scratches in a `PLANRUN_SCRATCH_DIR` of the fixture's own and
  removes one through the job's code path. The other stays.

## 6. Verification

Every task passes the gate: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
`cargo test`, each also with planrun-cli's `e2e` and `conformance` features. Changed
snapshots are explained in the task's commit. crates/planrun-tui/README.md's manual check list
gets one line per task: `r` and `R` from Plans and Inspect, a coloured `npx` test run, a long
plan name at 160 columns, and the prune prompt after a completed run of a generated plan.
