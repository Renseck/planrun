//! The assay writer is the inverse of the assay reader (D105): every synthetic assay plan,
//! parsed, written back and parsed again, gives the same plan; a marker written by the writer
//! reads back intact.

use std::path::Path;

use planrun_model::{GeneratedMarker, ObjectId};
use planrun_parse::write::{self, Block, WriteExpect, WritePlan};
use planrun_parse::{ParseOptions, Parsed, Registry, parse_plan_with};

fn registry() -> Registry {
    Registry::with_builtins().unwrap_or_else(|e| panic!("{e}"))
}

fn parse(name: &str, text: &str) -> Parsed {
    parse_plan_with(
        &registry(),
        name,
        text.as_bytes(),
        None,
        ParseOptions { draft: true },
    )
    .unwrap_or_else(|e| panic!("{name}: {:?}\n{text}", e.error_codes()))
}

fn synthetic(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/corpus/synthetic")
        .join(name);
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{e}"))
        .replace("\r\n", "\n")
}

fn round_trip(name: &str, text: &str) -> String {
    let first = parse(name, text);
    let plan = write::from_ir(&first.plan, first.plan.meta.generated.as_ref())
        .unwrap_or_else(|e| panic!("{e}"));
    let written = write::assay(&plan);
    let second = parse(name, &written);
    assert_eq!(
        write::normalize(&second.plan),
        write::normalize(&first.plan),
        "{written}"
    );
    let again = write::from_ir(&second.plan, second.plan.meta.generated.as_ref())
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(again, plan, "{written}");
    written
}

#[test]
fn the_synthetic_assay_plan_round_trips() {
    round_trip("assay-style.md", &synthetic("assay-style.md"));
}

fn marker() -> GeneratedMarker {
    let id = ObjectId::parse("0123456789abcdef0123456789abcdef01234567")
        .unwrap_or_else(|e| panic!("{e}"));
    GeneratedMarker {
        format: "assay".into(),
        planrun: "0.4.0".into(),
        base: id.clone(),
        head: id,
        prose: "0".repeat(64).into(),
        tasks: vec!["0123456789ab".into(), "ba9876543210".into()],
        verified: false,
        reused: 0,
        sha256: "".into(),
    }
}

#[test]
fn a_written_marker_reads_back_intact_and_the_plan_round_trips() {
    let first = parse("assay-style.md", &synthetic("assay-style.md"));
    let mut plan = write::from_ir(&first.plan, Some(&marker())).unwrap_or_else(|e| panic!("{e}"));
    if let Some(Block::Script { expect, .. }) = plan.tasks[0].steps[1].blocks.get_mut(1) {
        *expect = WriteExpect::Lines {
            exit: 0,
            lines: String::new(),
        };
    }
    let written = write::assay(&plan);
    assert!(
        written.starts_with("<!-- planrun-generate v1 format=assay "),
        "{written}"
    );
    let read = planrun_parse::marker::read(&written)
        .unwrap_or_else(|e| panic!("{e:?}"))
        .unwrap_or_else(|| panic!("no marker"));
    assert!(read.intact);
    round_trip("generated.md", &written);
}

#[test]
fn a_body_with_backtick_fences_gets_a_longer_fence() {
    let first = parse("assay-style.md", &synthetic("assay-style.md"));
    let mut plan: WritePlan = write::from_ir(&first.plan, None).unwrap_or_else(|e| panic!("{e}"));
    if let Some(Block::Write { body, .. }) = plan.tasks[0].steps[0].blocks.get_mut(0) {
        *body = "//! ```text\n//! ````\n//! ```\n".to_owned();
    }
    let written = round_trip("fences.md", &write::assay(&plan));
    assert!(written.contains("`````rust\n"), "{written}");
}
