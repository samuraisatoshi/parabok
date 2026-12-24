use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType};

pub const ACCENT: Color = Color::Cyan;
pub const MUTED: Color = Color::DarkGray;
pub const FRONTIER: Color = Color::Green;
pub const REJECTED: Color = Color::Red;
pub const UNMEASURED: Color = Color::Yellow;
pub const SUPERSEDED: Color = Color::Gray;

pub fn status_color(code: &str) -> Color {
    match code {
        parabok_domain::ON_FRONTIER => FRONTIER,
        parabok_domain::REJECTED => REJECTED,
        parabok_domain::UNMEASURED => UNMEASURED,
        _ => SUPERSEDED,
    }
}

pub fn selected() -> Style {
    Style::default()
        .fg(Color::Black)
        .bg(ACCENT)
        .add_modifier(Modifier::BOLD)
}

/// Rounded box whose title carries the shortcut digit, as in btop.
pub fn panel(key: Option<char>, title: &str, focused: bool) -> Block<'static> {
    let edge = if focused { ACCENT } else { MUTED };
    let mut spans = vec![Span::raw(" ")];
    if let Some(key) = key {
        spans.push(Span::styled(
            superscript(key).to_string(),
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        ));
    }
    spans.push(Span::styled(
        title.to_string(),
        Style::default()
            .fg(if focused { Color::White } else { Color::Gray })
            .add_modifier(Modifier::BOLD),
    ));
    spans.push(Span::raw(" "));
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(edge))
        .title(Line::from(spans))
}

fn superscript(key: char) -> char {
    match key {
        '1' => '¹',
        '2' => '²',
        '3' => '³',
        '4' => '⁴',
        '5' => '⁵',
        '6' => '⁶',
        other => other,
    }
}
