use parabok_domain::Hash;
use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::symbols::Marker;
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Axis, Cell, Chart, Dataset, GraphType, Paragraph, Row, Table, TableState, Wrap,
};

use super::fmt::{arrow, number};
use super::theme::{self, panel};
use crate::model::{Model, Screen};

pub fn table(frame: &mut Frame, area: Rect, model: &Model) {
    let title = format!(
        "{} {}/{}",
        parabok_text::tr("frontier_screen"),
        model.frontier.len(),
        model.cloud.len()
    );
    let block = panel(Some('2'), &title, model.screen == Screen::Frontier);
    if model.frontier.is_empty() {
        let text = vec![
            Line::from(parabok_text::tr("no_scored")),
            Line::from(parabok_text::tr("appears_after_score")),
        ];
        frame.render_widget(Paragraph::new(text).wrap(Wrap { trim: false }).block(block), area);
        return;
    }
    let mut header = vec![Cell::from(""), Cell::from(parabok_text::tr("premise_screen"))];
    let mut widths = vec![Constraint::Length(1), Constraint::Fill(1)];
    for spec in &model.schema {
        let label = format!("{} {}", spec.name, arrow(spec.direction));
        widths.push(Constraint::Length(label.chars().count().max(8) as u16));
        header.push(Cell::from(label));
    }
    let rows = model.frontier.iter().map(|row| {
        let mut cells = vec![
            Cell::from(Span::styled("●", Style::default().fg(theme::FRONTIER))),
            Cell::from(row.claim.clone()),
        ];
        for spec in &model.schema {
            let value = row.metrics.get(&spec.name).copied();
            cells.push(Cell::from(value.map(number).unwrap_or_else(|| "-".into())));
        }
        Row::new(cells)
    });
    let widget = Table::new(rows, widths)
        .header(Row::new(header).style(Style::default().fg(theme::ACCENT).add_modifier(Modifier::BOLD)))
        .column_spacing(2)
        .row_highlight_style(theme::selected())
        .block(block);
    let mut state = TableState::default().with_selected(Some(model.frontier_idx));
    frame.render_stateful_widget(widget, area, &mut state);
}

struct Plot {
    x_name: String,
    y_name: String,
    points: Vec<(Hash, &'static str, f64, f64)>,
}

fn plot(model: &Model) -> Option<Plot> {
    let x_spec = model.schema.get(model.axes.0)?;
    let y_spec = model.schema.get(model.axes.1)?;
    let single = model.schema.len() == 1;
    let measured = model.cloud.iter().filter_map(|point| Some((point, point.metrics.as_ref()?)));
    let points = measured
        .enumerate()
        .filter_map(|(index, (point, values))| {
            let y = *values.get(&y_spec.name)?;
            let x = if single { index as f64 } else { *values.get(&x_spec.name)? };
            Some((point.variant, point.status, x, y))
        })
        .collect::<Vec<_>>();
    let label = |name: &str, direction| format!("{name} {}", arrow(direction));
    Some(Plot {
        x_name: if single { "#".into() } else { label(&x_spec.name, x_spec.direction) },
        y_name: label(&y_spec.name, y_spec.direction),
        points,
    })
}

pub fn map(frame: &mut Frame, area: Rect, model: &Model) {
    let unmeasured = model.cloud.iter().filter(|point| point.metrics.is_none()).count();
    let mut title = parabok_text::tr("map_screen").to_string();
    if unmeasured > 0 {
        title = format!("{title} · {unmeasured} {}", parabok_text::status_label(parabok_domain::UNMEASURED));
    }
    let block = panel(None, &title, false).title_bottom(legend());
    let Some(plot) = plot(model).filter(|plot| !plot.points.is_empty()) else {
        let text = Paragraph::new(parabok_text::tr("map_needs_score")).wrap(Wrap { trim: false });
        frame.render_widget(text.block(block), area);
        return;
    };
    let by_status = |code: &str| -> Vec<(f64, f64)> {
        plot.points.iter().filter(|point| point.1 == code).map(|point| (point.2, point.3)).collect()
    };
    let superseded = by_status(parabok_domain::SUPERSEDED);
    let rejected = by_status(parabok_domain::REJECTED);
    let mut frontier = by_status(parabok_domain::ON_FRONTIER);
    frontier.sort_by(|left, right| left.0.total_cmp(&right.0));
    let picked: Vec<(f64, f64)> = model
        .highlighted()
        .and_then(|id| plot.points.iter().find(|point| point.0 == id))
        .map(|point| vec![(point.2, point.3)])
        .unwrap_or_default();
    let scatter = |data, color| {
        Dataset::default()
            .marker(Marker::Braille)
            .graph_type(GraphType::Scatter)
            .style(Style::default().fg(color))
            .data(data)
    };
    let mut datasets = vec![
        scatter(&superseded, theme::SUPERSEDED),
        scatter(&rejected, theme::REJECTED),
        scatter(&frontier, theme::FRONTIER),
    ];
    if model.schema.len() == 2 && frontier.len() > 1 {
        datasets.push(
            Dataset::default()
                .marker(Marker::Braille)
                .graph_type(GraphType::Line)
                .style(Style::default().fg(theme::FRONTIER))
                .data(&frontier),
        );
    }
    datasets.push(
        Dataset::default()
            .marker(Marker::Block)
            .graph_type(GraphType::Scatter)
            .style(Style::default().fg(theme::ACCENT))
            .data(&picked),
    );
    let xs = bounds(plot.points.iter().map(|point| point.2));
    let ys = bounds(plot.points.iter().map(|point| point.3));
    let chart = Chart::new(datasets)
        .block(block)
        .x_axis(axis(plot.x_name, xs))
        .y_axis(axis(plot.y_name, ys))
        .legend_position(None);
    frame.render_widget(chart, area);
}

/// Legend on the bottom border so it never covers a point.
fn legend() -> Line<'static> {
    let mut spans = vec![Span::raw(" ")];
    for code in [parabok_domain::ON_FRONTIER, parabok_domain::SUPERSEDED, parabok_domain::REJECTED] {
        spans.push(Span::styled("● ", Style::default().fg(theme::status_color(code))));
        spans.push(Span::raw(format!("{}  ", parabok_text::status_label(code))));
    }
    spans.push(Span::styled("█ ", Style::default().fg(theme::ACCENT)));
    spans.push(Span::raw(format!("{} ", parabok_text::tr("map_selected"))));
    Line::from(spans)
}

fn axis(name: String, range: [f64; 2]) -> Axis<'static> {
    let middle = (range[0] + range[1]) / 2.0;
    Axis::default()
        .title(Span::styled(name, Style::default().fg(theme::ACCENT)))
        .style(Style::default().fg(theme::MUTED))
        .bounds(range)
        .labels([number(range[0]), number(middle), number(range[1])].map(Line::from))
}

fn bounds(values: impl Iterator<Item = f64>) -> [f64; 2] {
    let (low, high) = values.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| {
        (low.min(value), high.max(value))
    });
    if !low.is_finite() {
        return [0.0, 1.0];
    }
    let pad = if high > low { (high - low) * 0.08 } else { low.abs().max(1.0) * 0.1 };
    [low - pad, high + pad]
}
