//! The Optimux logo in pixels, for the terminal: one request coming in from the left,
//! a light lane up to a small model and a heavy lane down to a big one (as logo.svg).
//! Each character is two pixels, one over the other (half blocks).
//! install-tui.sh prints the same rows: a test keeps the two the same.

use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};

pub const ROWS: [&str; 7] = [
    "              ▄██▄  ",
    "         ▄▀▀▀▀▀██▀  ",
    "▄▄▄▄▄▄▄▄▀           ",
    "▀▀▀▀▀▀▀▀▄▄          ",
    "         ▀██▄▄████▄ ",
    "           ▀▀██████ ",
    "              ▀▀▀▀  ",
];

/// The logo's width in columns.
pub const WIDTH: u16 = 20;

/// The brand blue (#3b82f6, as on optimux.si).
pub const BLUE: Color = Color::Rgb(59, 130, 246);

/// The logo with `text[i]` beside row i (text may be shorter than the logo).
pub fn beside(text: Vec<Line<'static>>) -> Vec<Line<'static>> {
    let mut text = text.into_iter();
    ROWS.iter()
        .map(|row| {
            let mut spans = vec![Span::styled(*row, Style::default().fg(BLUE)), Span::raw("  ")];
            if let Some(t) = text.next() {
                spans.extend(t.spans);
            }
            Line::from(spans)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use unicode_width::UnicodeWidthStr;

    #[test]
    fn the_rows_are_all_as_wide_as_the_logo() {
        for row in ROWS {
            assert_eq!(row.width(), WIDTH as usize, "{row:?}");
        }
    }

    #[test]
    fn text_goes_beside_the_rows() {
        let l = beside(vec![Line::from("Optimux")]);
        assert_eq!(l.len(), ROWS.len());
        let first: String = l[0].spans.iter().map(|s| s.content.as_ref()).collect();
        assert!(first.ends_with("  Optimux"));
    }
}
