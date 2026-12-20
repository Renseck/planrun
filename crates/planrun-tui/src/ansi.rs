//! ANSI escape sequences in command output (D124): a line split into styled spans. SGR sets the
//! style; every other sequence and control byte is dropped, never shown. The module knows no
//! theme: the console maps an [`AnsiStyle`] onto its tokens.

use unicode_width::UnicodeWidthChar;

/// ESC.
const ESC: char = '\u{1b}';
/// BEL, which ends an OSC sequence.
const BEL: char = '\u{7}';
/// The columns a tab stops at.
const TAB: usize = 8;

/// A colour an SGR sequence names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnsiColor {
    /// One of the 16 named colours: 0–7 normal, 8–15 bright (black, red, green, yellow, blue,
    /// magenta, cyan, white).
    Named(u8),
    /// A colour of the 256-colour table (`38;5;n`).
    Indexed(u8),
    /// A 24-bit colour (`38;2;r;g;b`).
    Rgb(u8, u8, u8),
}

/// The style SGR sequences built up; the default is the reset state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnsiStyle {
    /// The foreground, `None` for the default.
    pub fg: Option<AnsiColor>,
    /// The background, `None` for the default.
    pub bg: Option<AnsiColor>,
    /// SGR 1.
    pub bold: bool,
    /// SGR 2.
    pub dim: bool,
    /// SGR 3.
    pub italic: bool,
    /// SGR 4.
    pub underline: bool,
    /// SGR 7.
    pub inverse: bool,
}

/// One run of text in one style.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    /// The text, without control bytes.
    pub text: String,
    /// Its style.
    pub style: AnsiStyle,
}

/// The text of `spans`, joined.
pub fn plain(spans: &[Span]) -> String {
    spans.iter().map(|s| s.text.as_str()).collect()
}

/// `line` split into styled spans. Escape sequences are interpreted (SGR) or dropped; a CR
/// inside the line drops the text before it; a tab becomes spaces to the next stop. Each line
/// starts from the reset style.
pub fn spans(line: &str) -> Vec<Span> {
    let mut out = Builder::default();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            ESC => escape(&mut chars, &mut out),
            '\r' if chars.peek().is_some() => out.restart(),
            '\t' => out.tab(),
            c if c.is_control() => {}
            c => out.text.push(c),
        }
    }
    out.finish()
}

/// The spans so far, the open text and its style.
#[derive(Default)]
struct Builder {
    done: Vec<Span>,
    text: String,
    style: AnsiStyle,
}

impl Builder {
    fn set(&mut self, style: AnsiStyle) {
        if style == self.style {
            return;
        }
        self.close();
        self.style = style;
    }

    fn close(&mut self) {
        if self.text.is_empty() {
            return;
        }
        self.done.push(Span {
            text: std::mem::take(&mut self.text),
            style: self.style,
        });
    }

    /// A CR: what came before is overwritten.
    fn restart(&mut self) {
        self.done.clear();
        self.text.clear();
    }

    fn tab(&mut self) {
        let column: usize = self
            .done
            .iter()
            .map(|s| s.text.as_str())
            .chain([self.text.as_str()])
            .flat_map(str::chars)
            .map(|c| c.width().unwrap_or(0))
            .sum();
        let n = TAB - column % TAB;
        self.text.extend(std::iter::repeat_n(' ', n));
    }

    fn finish(mut self) -> Vec<Span> {
        self.close();
        self.done
    }
}

/// What follows an ESC: a CSI (SGR applied, the rest dropped), an OSC (dropped), or one byte
/// (dropped). An unterminated sequence drops the rest of the line.
fn escape(chars: &mut std::iter::Peekable<std::str::Chars<'_>>, out: &mut Builder) {
    match chars.next() {
        Some('[') => {
            let mut params = String::new();
            for c in chars.by_ref() {
                if ('\u{40}'..='\u{7e}').contains(&c) {
                    if c == 'm' {
                        out.set(sgr(out.style, &params));
                    }
                    return;
                }
                params.push(c);
            }
        }
        Some(']') => {
            while let Some(c) = chars.next() {
                if c == BEL {
                    return;
                }
                if c == ESC && chars.peek() == Some(&'\\') {
                    chars.next();
                    return;
                }
            }
        }
        _ => {}
    }
}

/// `style` after the SGR parameters `params`; an unknown parameter is ignored.
fn sgr(mut style: AnsiStyle, params: &str) -> AnsiStyle {
    let nums: Vec<u16> = params
        .split([';', ':'])
        .map(|p| p.parse().unwrap_or(0))
        .collect();
    let mut i = 0;
    while let Some(&n) = nums.get(i) {
        i += 1;
        match n {
            0 => style = AnsiStyle::default(),
            1 => style.bold = true,
            2 => style.dim = true,
            3 => style.italic = true,
            4 => style.underline = true,
            7 => style.inverse = true,
            22 => (style.bold, style.dim) = (false, false),
            23 => style.italic = false,
            24 => style.underline = false,
            27 => style.inverse = false,
            30..=37 => style.fg = named(n - 30),
            90..=97 => style.fg = named(n - 90 + 8),
            39 => style.fg = None,
            40..=47 => style.bg = named(n - 40),
            100..=107 => style.bg = named(n - 100 + 8),
            49 => style.bg = None,
            38 | 48 => {
                let Some((color, used)) = extended(&nums[i..]) else {
                    break;
                };
                i += used;
                if n == 38 {
                    style.fg = color;
                } else {
                    style.bg = color;
                }
            }
            _ => {}
        }
    }
    style
}

fn named(n: u16) -> Option<AnsiColor> {
    u8::try_from(n).ok().map(AnsiColor::Named)
}

/// The colour after a 38 or 48 (`5;n` or `2;r;g;b`) and how many parameters it took; `None`
/// when the parameters are missing, which ends the sequence. A value over 255 is no colour.
fn extended(rest: &[u16]) -> Option<(Option<AnsiColor>, usize)> {
    let byte = |i: usize| rest.get(i).map(|&v| u8::try_from(v).ok());
    match rest.first()? {
        5 => Some((byte(1)?.map(AnsiColor::Indexed), 2)),
        2 => {
            let (r, g, b) = (byte(1)?, byte(2)?, byte(3)?);
            let rgb = r.zip(g).zip(b).map(|((r, g), b)| AnsiColor::Rgb(r, g, b));
            Some((rgb, 4))
        }
        _ => None,
    }
}

#[cfg(test)]
#[path = "ansi_tests.rs"]
mod tests;
