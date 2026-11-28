//! DRY RUN's groups and the band's counts (D98).

use planrun_exec::handler::Effect;
use planrun_exec::policy::Skip;

use super::*;

fn err() -> Finding {
    Finding::error("patch-context", None, None, "the context does not match")
}

fn dep() -> Finding {
    Finding::warning("depends", None, None, "a script writes it first")
}

#[rustfmt::skip]
#[test]
fn each_outcome_and_decision_has_its_group() {
    let rows: [(Outcome, Decision, Group); 12] = [
        (Outcome::Failed(err()),         Decision::Auto,                        Group::Errors),
        (Outcome::Failed(err()),         Decision::Ask(PolicyClass::Modify),    Group::Errors),
        (Outcome::Depends(dep()),        Decision::Auto,                        Group::Warnings),
        (Outcome::Ok(Effect::Create),    Decision::Auto,                        Group::Clean),
        (Outcome::Ok(Effect::Create),    Decision::AskUnscoped,                 Group::NeedsYou),
        (Outcome::WouldAsk(Effect::Create), Decision::AskUnscoped,              Group::NeedsYou),
        (Outcome::NotRun,                Decision::Ask(PolicyClass::Build),     Group::NeedsYou),
        (Outcome::NotRun,                Decision::TypedYes,                    Group::NeedsYou),
        (Outcome::Waits,                 Decision::Wait,                        Group::NeedsYou),
        (Outcome::NotRun,                Decision::Skip(Skip::ExpectedFailure), Group::Skipped),
        (Outcome::NotRun,                Decision::Auto,                        Group::Other),
        (Outcome::NotChecked,            Decision::Auto,                        Group::Other),
    ];
    for (outcome, decision, want) in rows {
        assert_eq!(group(&outcome, decision), want, "{outcome:?} under {decision:?}");
    }
}

#[test]
fn the_band_counts_errors_clean_and_warnings_without_zeros() {
    let g = Glyphs::unicode();
    let row = DryRow {
        glyph: Glyph::Failed,
        color: Token::Err,
        task: String::new(),
        what: String::new(),
        why: String::new(),
        why_color: Token::Err,
    };
    let lines = vec![
        DryLine::Section("ERRORS"),
        DryLine::Row(row.clone()),
        DryLine::Section("NEEDS YOU"),
        DryLine::Row(row.clone()),
        DryLine::Section("WARNINGS"),
        DryLine::Row(row.clone()),
        DryLine::Row(row),
        DryLine::Summary(Summary {
            clean: 7,
            skipped: 1,
            other: 0,
            no_dirt: true,
        }),
    ];
    let text: String = band_counts(&lines, g).into_iter().map(|(s, _)| s).collect();
    assert_eq!(text, "✕ 1 · ✓ 7 · ! 2");
    let quiet = Summary {
        clean: 0,
        skipped: 0,
        other: 2,
        no_dirt: false,
    };
    let parts: Vec<String> = quiet.parts(g).into_iter().map(|(s, _)| s).collect();
    assert_eq!(parts, ["2 not simulated"]);
    assert!(band_counts(&[DryLine::Summary(quiet)], g).is_empty());
}
