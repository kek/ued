use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::text::{Line, Span};
use crate::ui::docs_state::{DocsState, UcmStatus};

pub fn render(frame: &mut Frame, area: Rect, docs: &DocsState) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Docs ")
        .border_style(Style::default().fg(Color::Rgb(100, 116, 139)));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines: Vec<Line> = Vec::new();

    if docs.definition_name.is_some() || docs.definition_type.is_some() {
        if let Some(ref name) = docs.definition_name {
            lines.push(Line::from(Span::styled(
                name.clone(),
                Style::default().fg(Color::Rgb(192, 132, 252)).add_modifier(Modifier::BOLD),
            )));
        }
        if let Some(ref type_sig) = docs.definition_type {
            // Hover info can be multi-line — render each line
            for line in type_sig.lines() {
                lines.push(Line::from(Span::styled(
                    line.to_string(),
                    Style::default().fg(Color::Rgb(34, 211, 238)),
                )));
            }
        }
        lines.push(Line::from(""));
    }

    if let Some(ref doc_text) = docs.docs {
        lines.push(Line::from(Span::styled("DOCS", Style::default().fg(Color::Rgb(100, 116, 139)))));
        for line in doc_text.lines() {
            lines.push(Line::from(Span::styled(
                line.to_string(), Style::default().fg(Color::Rgb(148, 163, 184)),
            )));
        }
        lines.push(Line::from(""));
    }

    let ucm_line = match &docs.ucm_status {
        UcmStatus::NotConnected => Line::from(Span::styled(
            "UCM: not connected", Style::default().fg(Color::Rgb(100, 116, 139)),
        )),
        UcmStatus::Connected => Line::from(Span::styled(
            "UCM: connected", Style::default().fg(Color::Rgb(34, 197, 94)),
        )),
        UcmStatus::TypecheckOk => Line::from(Span::styled(
            "UCM: \u{2713} typechecks", Style::default().fg(Color::Rgb(34, 197, 94)),
        )),
        UcmStatus::TypecheckError(msg) => Line::from(Span::styled(
            format!("UCM: \u{2717} {}", msg), Style::default().fg(Color::Rgb(239, 68, 68)),
        )),
    };
    lines.push(ucm_line);

    if docs.definition_name.is_none() && matches!(docs.ucm_status, UcmStatus::NotConnected) {
        lines = vec![Line::from(Span::styled(
            "(no definition selected)", Style::default().fg(Color::Rgb(100, 116, 139)),
        ))];
    }

    let paragraph = Paragraph::new(lines).wrap(Wrap { trim: false });
    frame.render_widget(paragraph, inner);
}
