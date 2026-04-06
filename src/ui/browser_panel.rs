use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::text::{Line, Span};
use crate::ui::browser_state::{BrowserState, EntryKind};

pub fn render(frame: &mut Frame, area: Rect, browser: &BrowserState) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Browser ")
        .border_style(Style::default().fg(Color::Rgb(100, 116, 139)));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if !browser.connected {
        let msg = Paragraph::new("No UCM connection")
            .style(Style::default().fg(Color::Rgb(100, 116, 139)));
        frame.render_widget(msg, inner);
        return;
    }

    if browser.entries.is_empty() {
        let msg = Paragraph::new("(empty namespace)")
            .style(Style::default().fg(Color::Rgb(100, 116, 139)));
        frame.render_widget(msg, inner);
        return;
    }

    let lines: Vec<Line> = browser.entries.iter().enumerate()
        .take(inner.height as usize)
        .map(|(i, entry)| {
            let indent = "  ".repeat(entry.depth);
            let (icon, icon_style) = match &entry.kind {
                EntryKind::Namespace { .. } => {
                    let arrow = if entry.expanded { "▾" } else { "▸" };
                    (arrow, Style::default().fg(Color::Rgb(100, 116, 139)))
                }
                EntryKind::Term { .. } => ("λ", Style::default().fg(Color::Rgb(34, 211, 238))),
                EntryKind::Type { .. } => ("T", Style::default().fg(Color::Rgb(192, 132, 252))),
                EntryKind::Patch => ("P", Style::default().fg(Color::Rgb(251, 191, 36))),
            };
            let name_style = if i == browser.selected {
                Style::default().fg(Color::Rgb(226, 232, 240)).bg(Color::Rgb(55, 48, 120))
            } else {
                Style::default().fg(Color::Rgb(226, 232, 240))
            };
            Line::from(vec![
                Span::raw(indent),
                Span::styled(format!("{} ", icon), icon_style),
                Span::styled(entry.name.clone(), name_style),
            ])
        })
        .collect();

    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, inner);
}
