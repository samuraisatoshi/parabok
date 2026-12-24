mod fmt;
mod frontier;
mod panels;
mod theme;
#[cfg(test)]
mod tests;

use ratatui::Frame;
use ratatui::layout::{Constraint, Flex, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph, Wrap};

use crate::model::{Model, Screen};
use theme::panel;

pub fn draw(frame: &mut Frame, model: &Model) {
    let bottom = matches!(model.screen, Screen::Lineage | Screen::Diff | Screen::Recall);
    let [main, lower, status] = Layout::vertical([
        Constraint::Min(8),
        Constraint::Percentage(if bottom { 42 } else { 0 }),
        Constraint::Length(1),
    ])
    .areas(frame.area());
    let [upper, below] =
        Layout::vertical([Constraint::Percentage(40), Constraint::Min(6)]).areas(main);
    let [left, table_area] =
        Layout::horizontal([Constraint::Length(24), Constraint::Min(30)]).areas(upper);
    let [map_area, right] =
        Layout::horizontal([Constraint::Min(30), Constraint::Percentage(38)]).areas(below);

    let focus = |key, name, screen| panel(Some(key), parabok_text::tr(name), model.screen == screen);
    text_box(frame, left, focus('1', "campaigns", Screen::Campaigns), panels::campaigns(model), 0);
    frontier::table(frame, table_area, model);
    frontier::map(frame, map_area, model);
    text_box(frame, right, focus('4', "premise_screen", Screen::Detail), panels::detail(model), 0);
    if bottom {
        let (key, name, lines) = match model.screen {
            Screen::Lineage => ('3', "lineage_screen", panels::lineage(model)),
            Screen::Diff => ('5', "compare_screen", panels::diff(model)),
            _ => ('6', "recall_screen", panels::recall(model)),
        };
        text_box(frame, lower, focus(key, name, model.screen), lines, model.scroll);
    }
    frame.render_widget(status_line(model, status.width), status);
    if model.help {
        help(frame);
    }
}

fn text_box(frame: &mut Frame, area: Rect, block: Block<'static>, lines: Vec<Line<'static>>, scroll: u16) {
    let widget = Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .scroll((scroll, 0))
        .block(block);
    frame.render_widget(widget, area);
}

fn status_line(model: &Model, width: u16) -> Line<'static> {
    let count = |code: &str| model.cloud.iter().filter(|point| point.status == code).count();
    let campaign = model
        .selected_campaign()
        .unwrap_or(parabok_text::tr("no_campaign"))
        .to_string();
    let counts = parabok_text::fill(
        "tui_counts",
        &[
            ("total", &model.cloud.len().to_string()),
            ("frontier", &count(parabok_domain::ON_FRONTIER).to_string()),
            ("rejected", &count(parabok_domain::REJECTED).to_string()),
        ],
    );
    let age = model.refreshed.elapsed().as_secs();
    let left = format!(" {campaign} · {counts} · ↻ {age}s ");
    let room = (width as usize).saturating_sub(left.chars().count() + 1);
    let right = if model.message.is_empty() {
        fit_keys(parabok_text::tr("tui_keys"), room)
    } else {
        model.message.clone()
    };
    let gap = room.saturating_sub(right.chars().count());
    let right_style = if model.message.is_empty() {
        Style::default().fg(theme::MUTED)
    } else {
        Style::default().fg(theme::UNMEASURED).add_modifier(Modifier::BOLD)
    };
    Line::from(vec![
        Span::styled(left, Style::default().fg(theme::ACCENT).add_modifier(Modifier::BOLD)),
        Span::raw(" ".repeat(gap)),
        Span::styled(right, right_style),
    ])
}

/// Drops leading key hints until the rest fits; "? help" and "q quit" stay last.
fn fit_keys(keys: &str, room: usize) -> String {
    let parts: Vec<&str> = keys.split(" · ").collect();
    (0..parts.len())
        .map(|skip| parts[skip..].join(" · "))
        .find(|text| text.chars().count() <= room)
        .unwrap_or_default()
}

fn help(frame: &mut Frame) {
    let keys = [
        "help_campaigns",
        "help_frontier",
        "help_lineage",
        "help_detail",
        "help_diff",
        "help_recall",
        "help_search",
    ];
    let hints: Vec<&str> = parabok_text::tr("tui_keys").split(" · ").collect();
    let mut lines: Vec<Line> = hints.chunks(3).map(|row| Line::from(row.join("    "))).collect();
    lines.push(Line::from(""));
    for (index, key) in keys.iter().enumerate() {
        let digit = if index < 6 { format!("{} ", index + 1) } else { "/ ".into() };
        lines.push(Line::from(vec![
            Span::styled(digit, Style::default().fg(theme::ACCENT).add_modifier(Modifier::BOLD)),
            Span::raw(parabok_text::tr(key)),
        ]));
    }
    let [row] = Layout::vertical([Constraint::Length(lines.len() as u16 + 2)])
        .flex(Flex::Center)
        .areas(frame.area());
    let [area] = Layout::horizontal([Constraint::Percentage(70)])
        .flex(Flex::Center)
        .areas(row);
    frame.render_widget(Clear, area);
    let block = panel(Some('?'), parabok_text::tr("tui_help_title"), true);
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }).block(block), area);
}
