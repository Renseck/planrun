//! The escape-sequence table of D124, one row per case.

use super::*;

/// `spans` as text and style pairs.
fn parts(line: &str) -> Vec<(String, AnsiStyle)> {
    spans(line).into_iter().map(|s| (s.text, s.style)).collect()
}

fn fg(color: AnsiColor) -> AnsiStyle {
    AnsiStyle {
        fg: Some(color),
        ..AnsiStyle::default()
    }
}

fn plain_text(line: &str) -> String {
    plain(&spans(line))
}

const RED: AnsiColor = AnsiColor::Named(1);

#[rustfmt::skip]
#[test]
fn escapes_are_interpreted_or_dropped_never_shown() {
    let rows: [(&str, &str, &str); 13] = [
        ("plain text",                         "plain text",      "no escape"),
        ("\x1b[32mok\x1b[0m",                  "ok",              "SGR"),
        ("a\x1b[2Kb",                          "ab",              "erase line (CSI)"),
        ("a\x1b[3;1Hb",                        "ab",              "cursor move (CSI)"),
        ("\x1b[?25lhidden\x1b[?25h",           "hidden",          "private CSI"),
        ("\x1b]0;title\x07text",               "text",            "OSC ended by BEL"),
        ("\x1b]8;;https://x.y\x1b\\link\x1b]8;;\x1b\\", "link",   "hyperlink: its text stays"),
        ("a\x1b=b",                            "ab",              "ESC and one byte"),
        ("downloading 10%\rdownloading 99%",   "downloading 99%", "CR keeps the last frame"),
        ("done\r",                             "done",            "a trailing CR is not a frame"),
        ("a\tb",                               "a       b",       "tab to the next stop"),
        ("a\x07b\x7fc\x00d",                   "abcd",            "BEL, DEL, NUL dropped"),
        ("text\x1b[31",                        "text",            "unterminated CSI dropped"),
    ];
    for (line, want, why) in rows {
        assert_eq!(plain_text(line), want, "{why}: {line:?}");
    }
}

#[test]
fn esc_and_one_byte_drops_both() {
    // `ESC (` takes one byte after ESC: `B` stays, as a terminal would show it.
    assert_eq!(plain_text("a\x1b(Bb"), "aBb");
}

#[rustfmt::skip]
#[test]
fn sgr_parameters_set_the_style() {
    let bold = AnsiStyle { bold: true, ..AnsiStyle::default() };
    let rows: [(&str, AnsiStyle); 14] = [
        ("\x1b[31mx",            fg(RED)),
        ("\x1b[91mx",            fg(AnsiColor::Named(9))),
        ("\x1b[1mx",             bold),
        ("\x1b[1;22mx",          AnsiStyle::default()),
        ("\x1b[2mx",             AnsiStyle { dim: true, ..AnsiStyle::default() }),
        ("\x1b[3mx",             AnsiStyle { italic: true, ..AnsiStyle::default() }),
        ("\x1b[4mx",             AnsiStyle { underline: true, ..AnsiStyle::default() }),
        ("\x1b[7mx",             AnsiStyle { inverse: true, ..AnsiStyle::default() }),
        ("\x1b[42mx",            AnsiStyle { bg: Some(AnsiColor::Named(2)), ..AnsiStyle::default() }),
        ("\x1b[38;5;208mx",      fg(AnsiColor::Indexed(208))),
        ("\x1b[38;2;1;2;3mx",    fg(AnsiColor::Rgb(1, 2, 3))),
        ("\x1b[31;39mx",         AnsiStyle::default()),
        ("\x1b[1;99;31mx",       AnsiStyle { bold: true, fg: Some(RED), ..AnsiStyle::default() }),
        ("\x1b[38;5mx",          AnsiStyle::default()),
    ];
    for (line, want) in rows {
        assert_eq!(parts(line), [("x".to_owned(), want)], "{line:?}");
    }
}

#[test]
fn a_reset_in_the_middle_splits_the_line() {
    assert_eq!(
        parts("\x1b[31mred\x1b[0m plain \x1b[1m\x1b[32mgreen"),
        [
            ("red".to_owned(), fg(RED)),
            (" plain ".to_owned(), AnsiStyle::default()),
            (
                "green".to_owned(),
                AnsiStyle {
                    bold: true,
                    fg: Some(AnsiColor::Named(2)),
                    ..AnsiStyle::default()
                }
            ),
        ]
    );
}

#[test]
fn a_cr_keeps_the_style_it_reached() {
    assert_eq!(parts("\x1b[31m10%\r99%"), [("99%".to_owned(), fg(RED))]);
}

#[test]
fn wide_characters_beside_an_escape_stay_whole() {
    assert_eq!(
        parts("✓ \x1b[32mgeslaagd — 測試\x1b[0m"),
        [
            ("✓ ".to_owned(), AnsiStyle::default()),
            ("geslaagd — 測試".to_owned(), fg(AnsiColor::Named(2))),
        ]
    );
    assert_eq!(
        plain_text("測\ta"),
        "測      a",
        "a wide character takes two columns"
    );
}

#[test]
fn literal_backslash_text_is_text() {
    assert_eq!(plain_text(r"\033[31m"), r"\033[31m");
}
