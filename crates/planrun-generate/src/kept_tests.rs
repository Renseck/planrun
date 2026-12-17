//! The kept file (D118): its name, its header, the 1 MiB cut and the 20-file cap.

use super::*;

fn failure() -> Failure {
    Failure {
        run: "planrun 0.4.3 generate 0123456789..abcdef0123, scratch p1, run 1a2b3c4d".to_owned(),
        task: "P1-T2".to_owned(),
        step: 2,
        action: 1,
        command: "cargo test; $gate = $LASTEXITCODE".to_owned(),
        status: "Exited(1)".to_owned(),
        why: vec!["exit: expected Success, got Exited(1)".to_owned()],
    }
}

fn line(stream: Stream, text: &str) -> OutLine {
    OutLine {
        stream,
        text: text.to_owned(),
        newline: true,
    }
}

#[test]
fn the_name_is_the_utc_time_the_task_the_step_and_the_action() {
    // 2026-12-08T16:35:53Z
    let ms = 1_796_747_753_000;
    assert_eq!(file_name(ms, &failure()), "20261208-163553-P1-T2-s2-a1.log");
    assert_eq!(stamp(0), "19700101-000000");
}

#[test]
fn the_text_is_the_header_then_every_line_stderr_marked() {
    let lines = [
        line(Stream::Stdout, "running 3 tests\r"),
        line(Stream::Stderr, "thread panicked"),
        line(Stream::Stdout, "test result: FAILED"),
    ];
    assert_eq!(
        text(&failure(), &lines),
        "planrun 0.4.3 generate 0123456789..abcdef0123, scratch p1, run 1a2b3c4d\n\
         task P1-T2, step 2, action 1: cargo test; $gate = $LASTEXITCODE\n\
         status: Exited(1)\n\
         why: exit: expected Success, got Exited(1)\n\
         ---\n\
         running 3 tests\n\
         ! thread panicked\n\
         test result: FAILED\n"
    );
}

#[test]
fn output_past_a_mebibyte_keeps_its_start_and_its_end_at_line_boundaries() {
    let small: Vec<String> = (0..10).map(|i| format!("line {i}")).collect();
    assert_eq!(
        cut(&small),
        small.iter().map(|l| format!("{l}\n")).collect::<String>()
    );

    // 2 MiB of 1 KiB lines (1023 characters and the LF), numbered.
    let lines: Vec<String> = (0..2048)
        .map(|i| format!("{i:05}{}", "x".repeat(1018)))
        .collect();
    let text = cut(&lines);
    assert!(text.len() <= MAX_BYTES + 64, "{}", text.len());
    let kept: Vec<&str> = text.lines().collect();
    assert_eq!(kept.first().map(|l| &l[..5]), Some("00000"));
    assert_eq!(kept[63].get(..5), Some("00063"));
    assert_eq!(kept[64], "… 1024 lines left out …");
    assert_eq!(kept[65].get(..5), Some("01088"));
    assert_eq!(kept.last().map(|l| &l[..5]), Some("02047"));
    assert!(kept.iter().all(|l| l.len() == 1023 || l.starts_with('…')));
}

#[test]
fn a_scratch_keeps_at_most_twenty_files_and_the_oldest_go_first() {
    let dir = std::env::temp_dir().join(format!("planrun-kept-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for i in 0..(MAX_FILES + 3) {
        let name = format!("20261208-1600{i:02}-P1-T1-s1-a1.log");
        let path = write(&dir, &name, "x\n").unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(path, dir.join(&name));
    }
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{e}"))
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names.len(), MAX_FILES);
    assert_eq!(names[0], "20261208-160003-P1-T1-s1-a1.log");
    assert_eq!(names[MAX_FILES - 1], "20261208-160022-P1-T1-s1-a1.log");
    let _ = std::fs::remove_dir_all(&dir);
}
