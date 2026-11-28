# P8 — Less wall-of-text (design)

**Status:** reviewed by Rens on 2026-11-28 (rulings at the end, folded into the text). Source: the design canvas, row "Proposal: less
wall-of-text", artboards *P-B · Run* and *P-B · Inspect*. Where this text and the canvas
disagree, this text wins once reviewed (handover P7→P8, item 10). The plan follows in
`docs/plans/2026-11-28-p8-less-wall-of-text.md` (assay format) after review.

## Goal

The plan view reads as regions, not as one grid of text: surfaces instead of hairlines, a
navigator with a visible hierarchy, a console grouped by task with glyphs instead of labels, a
dry run grouped by what needs attention, and a lighter chrome. The only new behaviour is the
console's `t` (timestamps). Everything else is drawing: no model, runner, journal or key change.

## Decision to record

**D98 — Surfaces, hierarchy and a lighter chrome (amends D84, D89).** Regions are told apart by
their background, not by hairlines; the gaps between regions are a darker `gut`. Text weight
and colour carry the hierarchy (task › step › action); tags appear only where they add
something. The console groups by task and shows status as glyphs; timestamps are off by default
and `t` toggles them for the session. The dry run lists what needs you first. The header holds
the view tabs; the footer is one row of contextual keys at every size. D89's colour rules are
unchanged; the token table grows by six background tokens, each with its 256 index.

docs/tui-design.md changes: §3 (shell), §4 (tokens), §5's last paragraph (tags), §6.B/C
(navigator, console, dry run), §7 (`t`, F-keys), §2's "console `EVENT` lines" wording.

## 1. Surfaces

### Tokens (theme.rs, §4)

| token | hex | 256 | use |
|---|---|---|---|
| side | #16202A | 235 | navigator surface |
| sideband | #1E2935 | 236 | title band on `side` |
| well | #0C1117 | 233 | console, dry-run and dock surface |
| wellband | #151D26 | 234 | title band on `well` |
| gut | #080C10 | 232 | the gaps between regions |

bg0's title bands are `bg1` itself (#19232E), as are the header and the footer. The 256 indices
are pinned so that adjacent regions never share one: gut 232, well 233, bg0 234, side 235,
sideband 236, wellband 234 (it sits under a gut row), bg1 235 (it meets `side` only through
`sideband`). theme::Token's test pins them now; the fallback itself comes in P9. `rule` stays
for section rules (`TITLE ───`), the console's task separators and its output gutter; it is no
longer drawn between regions. `Token::ALL` grows to 20.

### Layout

- Each region fills its own surface: navigator `side`, ACTION / CHANGES `bg0`, CONSOLE / DRY RUN
  `well`. Plans and History: list and detail panels on `bg0`, bands on `bg1`.
- `draw::vrule` between regions becomes a one-column gap filled `gut`; the boundary between the
  upper and lower right regions becomes a one-row gap in `gut`. `tree::WIDTH` stays 37: 36
  navigator columns plus the gut column (it "includes its hairline" today).
- Every panel: one padding column on each side inside its surface, and one blank row (its
  surface colour) under its title band. Content starts at row 2 of the panel, not row 1.
- Focus: unchanged — `▎` plus the title in act bold — on the surface's band colour.
- **Dock:** it takes the console's region, so it sits on `well` with its band on `wellband`; the
  amber `▐` and title are unchanged. The Ctrl-C confirm (`draw_end`) likewise.
- Overlays (help, palette) keep `bg2` with `border`; they float, they are not regions.

Rows lost at 100 × 30: the horizontal gap and the blank row under each band cost three rows on
the right side; the lower region keeps at least 6 content rows at 30 rows.

## 2. Navigator hierarchy (tree.rs)

| row | style |
|---|---|
| task | id in `meta` bold, title in `fg` bold; fold glyph fg3 |
| step | number and title in `fg2` |
| action | kind glyph and label in `fg3`; the selected and the running action in `fg` (selected also bold). A Manual's `⚑` stays warn |
| all | the status glyph keeps its colour |

- A blank row (surface colour) between tasks. It is drawn only: it is not a `Node`, `Tree::rows`
  is unchanged, and the keys never land on it. Scrolling counts it.
- **Tags**, by mode:

| tag | Inspect | Run |
|---|---|---|
| `auto` | dropped | dropped (pending rows use Inspect's tags) |
| `gate` | dropped | dropped while the gate is open; `gate shut` (warn) on a pending commit once the task holds an outcome that closes it |
| `ask`, `type yes`, `skip`, `waits` | shown | shown on pending rows |
| `applied` | — | dropped |
| an action's duration (`0.1s`) | — | dropped |
| the running action | — | its elapsed time (`text::duration`), replacing `running` |
| `waiting`, `yes?` | — | shown |
| outcome words (`failed`, `accepted`, `skipped by you`, `kept`, …) | — | shown |
| a folded task's commit hash | — | shown (meta) |
| a task's manual count `⚑ n` | added (today Run only) | shown on pending tasks |

The running action's time needs the current clock in `RunView::mark`; the render loop already
redraws on the spinner's tick, so it advances without a new timer.

## 3. Console (run.rs)

The `Label` enum and the filters (1 all, 2 events, 3 output, 4 verify, 5 warnings) stay as they
are; only the drawing changes.

- **Timestamps:** hidden by default. `t` toggles them (mm:ss since the run started, `clock`,
  D94). Session only, no persistence. The band shows `t times` next to the follow state; help
  (§7 table) and the palette registry get the entry. `t` is the run view's key like `f` and
  `1–5`: inside a dock with a typed input the character goes to the input.
- **Task separators** replace `TASK` lines:
  `── P2-T2 <title> ─────────── ✓ 3f2a9c1` — rule `──`, id meta bold, title fg bold, rule to
  the end; after the title, once the task ended: `✓` ok and the hash in meta; if the run stopped
  inside the task, `✕ stopped` in err. The line is drawn from the run state (`tasks_done`,
  `current`, the phase), so it updates when the task ends.
- **Events:** one glyph column, then the text in fg2 (warn when `warning`).

| label | glyph |
|---|---|
| Pre (preflight prose) | `·` fg3 |
| File: step prepared, step written | `±` fg2 |
| File: found done (verified, accepted) | `✓` ok |
| File: step failed, rolled back | `✕` err |
| Run | none: `$ <first line>` in act |
| Verify | `✓` ok passed or confirmed; `✕` err failed, refused, missing; `!` warn accepted; `⊘` fg3 skipped |
| Commit | `⊙` ok, then the hash in meta and the outcome word |
| Event (answers, status prose) | `·` fg3; gate override `!` warn |
| run ended | `✓` ok completed; `✕` err stopped or failed |

  The glyph moves out of the Verify text (today `"✓ passed …"`). Prose from `Ui::status` is
  never parsed (§2): Pre and Event get a fixed glyph.
- **Output:** stdout lines under a `│` gutter in `rule`, text fg; stderr under `▌` in warn, text
  warn. Indented under the `$` line.
- Column layout: `[mm:ss ]` when times are on, glyph or gutter column, one space, text.

## 4. Dry run (inspect.rs)

Grouped, each group under a `section` title, an empty group left out:

1. **ERRORS** (`✕`, err): `Failed` outcomes and error findings.
2. **NEEDS YOU:** decisions `Ask`, `AskUnscoped`, `TypedYes`, `Wait` (would ask, typed yes,
   waits), and `Outcome::WouldAsk`.
3. **WARNINGS:** `Depends`, dirt and manifest findings with severity Warning.
4. **One summary line:** `✓ n simulate cleanly · ⊘ m skipped · k not simulated` (not checked,
   shown, not run under Auto), counts left out when zero; "no dirt in the plan's paths" when
   there is no start finding.

Row: status glyph, task id (meta, empty for start findings), what (fg: kind glyph and label, or
the finding's code), why (fg2; err for a Destructive `type yes` and for errors). The band keeps
"advisory · preflight decides at run time"; its right side counts `✕ n · ✓ n · ! n`
(errors, clean simulations, warnings), zeros left out. `dry_top` scrolls the
grouped lines.

## 5. Chrome (chrome.rs, app.rs)

- **Header:** `PLANRUN`, then the view tabs `Plans  Plan  History` (the active one act bold on
  bg2, the others fg3), then the crumbs, then the state on the right. Help (F1) is not a tab.
- **Footer:** one row at every size: the contextual keys as `key label` (key fg bold, label
  fg3, three cells apart), no chips, `? all keys` last, the update indicator bottom-right as
  before. `chrome::keys` and `chrome::nav` merge; the `footer_rows` switch at 30 rows goes.
- F2–F4 keep working; they are listed in help, no longer on screen.
- The footer's `target` and `plans` labels go: the target is the first crumb already; the plans
  directory is in the Plans view's band detail (`5 in ./plans`).
- Chips stay where they are answers: the dock and the Ctrl-C confirm.

## 6. Tests

- All five cell-grid snapshots change; each change is explained in its task's commit.
- `theme` tests: the 256-index list grows to 21 entries.
- New unit tests: the navigator's blank row is skipped by `Tree::key`; the console's `t` toggles
  the time column; separator text for running, done and stopped tasks; dry-run grouping (errors,
  needs you, warnings, summary counts) on a hand-built `DryRun`.
- The crate README's manual check list gains: surfaces distinguishable in Windows Terminal, the
  gut visible, `t`.

## 7. Plan shape

1. **P8-T1** split inspect.rs, run.rs, dock.rs into state and drawing (handover item 3): a move
   only, no snapshot change, so the later diffs show the look alone.
2. **P8-T2** tokens and surfaces (theme, draw, every view's regions).
3. **P8-T3** navigator hierarchy and tags.
4. **P8-T4** console: glyphs, separators, gutters, `t`.
5. **P8-T5** dry-run grouping.
6. **P8-T6** chrome: header tabs, one-row footer.
7. **P8-T7** docs: tui-design §2–§7, D98, the crate README's check list, the roadmap (P8, and P9:
   256 colour with `NO_COLOR` first, then the compact layout, adjustable proportions and local
   time in History).

## Review rulings (2026-11-28)

1. No `band` token: bg0's bands are bg1 (#19232E); #1A2430 was a rounding.
2. 256 indices as in §1, pinned in theme's test.
3. `gate` dropped while open; `gate shut` (warn) on the commit row when closed.
4. ERRORS first; the band counts `✕ n · ✓ n · ! n`, zeros omitted.
5. The plans directory in the Plans band (`5 in ./plans`).
6. P8 is the P-B work only; 256 colour and `NO_COLOR`, the compact layout, the proportions and
   local time in History are P9, 256 colour first.
