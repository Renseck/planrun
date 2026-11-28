//! The shell every view shares (docs/tui-design.md §3, D98): the header band with the view tabs,
//! the crumbs and the state on the right, and the footer: one row of contextual keys at every
//! size, `? all keys` last, with the update indicator pinned bottom-right.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

use crate::draw::{Pen, fill};
use crate::glyph::{Glyph, Glyphs};
use crate::jobs::UpdateState;
use crate::text;
use crate::theme::{Token, bold, fg, on};

/// The smallest terminal v1 lays out (§11): below it the TUI says so.
pub const MIN: (u16, u16) = (100, 30);

/// The views F2–F4 switch between: the header's tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    /// F2.
    Plans,
    /// F3.
    Plan,
    /// F4.
    History,
}

/// The header: ` PLANRUN  Plans  Plan  History  crumb › crumb › current` (the active tab in act
/// on bg2), and `right` ending one cell before the edge.
pub fn header(
    buf: &mut Buffer,
    area: Rect,
    active: Nav,
    crumbs: &[String],
    right: &[(String, Style)],
    g: Glyphs,
) {
    let row = Rect::new(area.x, area.y, area.width, 1);
    fill(buf, row, on(Token::Fg, Token::Bg1));
    let right_w: usize = right.iter().map(|(s, _)| text::width(s)).sum();
    let crumbs_end = area
        .right()
        .saturating_sub(u16::try_from(right_w).unwrap_or(u16::MAX) + 2);
    let mut pen = Pen::new(buf, area.x + 1, area.y, crumbs_end, g);
    pen.text("PLANRUN", bold(Token::Fg)).gap(2);
    for (nav, label) in [
        (Nav::Plans, "Plans"),
        (Nav::Plan, "Plan"),
        (Nav::History, "History"),
    ] {
        let style = if nav == active {
            bold(Token::Act).bg(Token::Bg2.color())
        } else {
            fg(Token::Fg3)
        };
        pen.text(&format!(" {label} "), style);
    }
    pen.gap(2);
    for (i, crumb) in crumbs.iter().enumerate() {
        if i > 0 {
            pen.text(&format!(" {} ", g.get(Glyph::Crumb)), fg(Token::Fg3));
        }
        let style = if i + 1 == crumbs.len() {
            bold(Token::Fg)
        } else {
            fg(Token::Fg2)
        };
        pen.text(crumb, style);
    }
    let start = area
        .right()
        .saturating_sub(u16::try_from(right_w).unwrap_or(0) + 1);
    let mut pen = Pen::new(buf, start, area.y, area.right().saturating_sub(1), g);
    for (s, style) in right {
        pen.text(s, *style);
    }
}

/// The footer on row `y`: the contextual keys as `key label` (the key fg bold, the label fg3,
/// three cells apart), `? all keys` last and always shown (a view's keys that do not fit whole
/// are left out), and
/// the update indicator, never green or red.
pub fn footer(
    buf: &mut Buffer,
    area: Rect,
    y: u16,
    keys: &[(String, String)],
    version: &str,
    update: &UpdateState,
    g: Glyphs,
) {
    let row = Rect::new(area.x, y, area.width, 1);
    fill(buf, row, on(Token::Fg, Token::Bg1));
    let (indicator, style) = indicator(update, version, g);
    let end = area
        .right()
        .saturating_sub(u16::try_from(text::width(&indicator)).unwrap_or(0) + 4);
    let all = ("?".to_owned(), "all keys".to_owned());
    let width = |(key, label): &(String, String)| text::width(key) + 1 + text::width(label);
    let mut room = usize::from(end.saturating_sub(area.x + 1)).saturating_sub(width(&all));
    let mut shown: Vec<&(String, String)> = Vec::new();
    for key in keys {
        let w = width(key) + 3;
        if w > room {
            break;
        }
        room -= w;
        shown.push(key);
    }
    shown.push(&all);
    let mut pen = Pen::new(buf, area.x + 1, y, end, g);
    for (i, (key, label)) in shown.into_iter().enumerate() {
        if i > 0 {
            pen.gap(3);
        }
        pen.text(key, bold(Token::Fg))
            .gap(1)
            .text(label, fg(Token::Fg3));
    }
    let mut pen = Pen::new(buf, end, y, area.right().saturating_sub(1), g);
    pen.right(&indicator, style);
}

fn indicator(update: &UpdateState, version: &str, g: Glyphs) -> (String, Style) {
    match update {
        UpdateState::Unchecked | UpdateState::Current => {
            (format!("planrun {version}"), on(Token::Fg3, Token::Bg1))
        }
        UpdateState::Available(v) => (
            format!("{} {v} available", g.get(Glyph::Up)),
            on(Token::Meta, Token::Bg1),
        ),
        UpdateState::Failed => ("update check failed".to_owned(), on(Token::Fg3, Token::Bg1)),
    }
}

/// The notice below 100 × 30 (§11): the run, if any, goes on underneath.
pub fn too_small(buf: &mut Buffer, area: Rect, g: Glyphs) {
    let lines = [
        "terminal too small".to_owned(),
        format!("needs {} {} {}", MIN.0, "×", MIN.1),
        format!("now {} {} {}", area.width, "×", area.height),
    ];
    let top = area.y + area.height / 2 - 1;
    for (i, line) in lines.iter().enumerate() {
        let w = u16::try_from(text::width(line)).unwrap_or(0);
        let x = area.x + area.width.saturating_sub(w) / 2;
        let style = if i == 0 {
            bold(Token::Fg)
        } else {
            on(Token::Fg3, Token::Bg0)
        };
        let mut pen = Pen::new(buf, x, top + u16::try_from(i).unwrap_or(0), area.right(), g);
        pen.text(line, style);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_footer_leaves_out_keys_that_do_not_fit_and_keeps_all_keys() {
        let area = Rect::new(0, 0, 60, 1);
        let mut buf = Buffer::empty(area);
        let keys: Vec<(String, String)> = [("enter", "inspect"), ("R", "run…"), ("tab", "panel")]
            .iter()
            .map(|(k, l)| ((*k).to_owned(), (*l).to_owned()))
            .collect();
        footer(
            &mut buf,
            area,
            0,
            &keys,
            "0.1.0",
            &UpdateState::Current,
            Glyphs::unicode(),
        );
        let row = crate::grid::grid(&buf);
        assert!(row.contains("enter inspect   R run…   ? all keys"), "{row}");
        assert!(!row.contains("tab"), "{row}");
        assert!(row.contains("planrun 0.1.0"), "{row}");
    }
}
