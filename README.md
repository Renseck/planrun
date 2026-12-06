# planrun

Executes structured Markdown implementation plans against a git repository, task by task and step
by step, the way you would by hand: write the files the plan gives, apply its exact diffs, run its
commands, check their expected output, commit when the gate passes. Anything it cannot do
mechanically it shows and waits for. It is not an agent.

```
planrun list                   the plans of this repository, their formats and journals
planrun check  plan.md         parse, check, coverage report; changes nothing
planrun show   plan.md P1-T2   the typed form of a task
planrun run    plan.md         execute interactively (--dry-run: change nothing)
planrun resume plan.md         continue after an interruption, re-checking the disk
planrun status plan.md         what the plan's journal says
planrun update                 install the latest release (--check: only report)
planrun scratch new p13        a clone of this repository to build a phase in (list, prune)
planrun generate A..B --scratch p13 -o docs/plans/p13.md
                               write the plan from the scratch's commits, run it once, prove it
```

A plan can be named instead of given by path: `planrun run p7` runs the one plan whose file name
contains `p7`. Plans are found with the globs of `.planrun/config.toml`, or in `docs/plans/`,
`**/superpowers/**/plans/` and `**/plans/` by default; formats of your own go in
`.planrun/formats/` ([docs/extending.md](docs/extending.md) §2).

Status: P0–P5 are done; P6 is planrun running its own plans. See
[docs/roadmap.md](docs/roadmap.md).

## Install

Windows (PowerShell 7 or Windows PowerShell 5.1), the latest release into
`%LOCALAPPDATA%\Programs\planrun\bin`, added to the user `PATH`:

```powershell
irm https://raw.githubusercontent.com/Renseck/planrun/main/scripts/install.ps1 | iex
```

Linux x86_64, the latest release into `~/.local/bin`:

```sh
curl -fsSL https://raw.githubusercontent.com/Renseck/planrun/main/scripts/install.sh | sh
```

From a clone, built with cargo into the same directory:

```powershell
.\scripts\install.ps1 -FromSource      # Windows
sh scripts/install.sh --from-source    # Linux
```

`-InstallDir` / `--install-dir` choose another directory. Then keep it current:

```
planrun update --check   is a newer release out?
planrun update           install it over this executable
```

`planrun update` uses curl and tar (Windows 10 1803 and later ship both) and replaces only its
own executable (decision D83).

## Claude Code

When `claude` is on `PATH`, the installers also register planrun's Claude Code plugin (D109),
after the binary: pinned to the installed release, or from a staged copy of a source clone.
It tells each session that plans are generated (skill `planrun-generate`), lists planrun's
commands with their agent modes (skill `planrun`), and stops a hand-written plan once per file.
Under Claude Code, `planrun run` (without `--dry-run`) and `planrun resume` refuse: Rens executes
plans (D110). `-NoClaude` / `--no-claude` skip the plugin; `planrun update` keeps it pinned.

## Documents

| | |
|---|---|
| [CLAUDE.md](CLAUDE.md) | rules for working on this code |
| [docs/architecture.md](docs/architecture.md) | how it works |
| [docs/plan-grammar.md](docs/plan-grammar.md) | the plan formats it reads |
| [docs/extending.md](docs/extending.md) | adding a plan format |
| [docs/decisions.md](docs/decisions.md) | decisions D1–D112 |
| [docs/roadmap.md](docs/roadmap.md) | phases P0–P13 |
| [docs/plans/](docs/plans/) | phase plans (assay format) |
| [docs/handovers/](docs/handovers/) | the state at the end of each phase |

## Build

```powershell
cargo build
cargo test
```

Rust 2024 edition, stable toolchain. Windows with PowerShell 7 is the primary platform; Linux
works. CI runs the full gate on both (`.github/workflows/ci.yml`); a pushed `v*.*.*` tag
releases (`.github/workflows/release.yml`).

## License

MIT; see [LICENSE](LICENSE).
