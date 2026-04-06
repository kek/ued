use ratatui::prelude::*;
use ratatui::text::Span;
use crate::editor::state::{EditorState, Mode};

pub fn render(frame: &mut Frame, area: Rect, editor: &EditorState, ext_count: usize) {
    let mode_str = match editor.mode() {
        Mode::Structural => "STRUCT",
        Mode::TextInput => "TEXT",
    };
    let mode_style = match editor.mode() {
        Mode::Structural => Style::default().fg(Color::Rgb(124, 58, 237)).add_modifier(Modifier::BOLD),
        Mode::TextInput => Style::default().fg(Color::Rgb(34, 197, 94)).add_modifier(Modifier::BOLD),
    };
    let breadcrumb = editor.breadcrumb_kinds().join(" > ");
    let node_kind = editor.current_node().kind.clone();

    let spans = vec![
        Span::styled(format!(" {} ", mode_str), mode_style),
        Span::styled(" │ ", Style::default().fg(Color::Rgb(100, 116, 139))),
        Span::styled(breadcrumb, Style::default().fg(Color::Rgb(148, 163, 184))),
        Span::styled(" │ ", Style::default().fg(Color::Rgb(100, 116, 139))),
        Span::styled(node_kind, Style::default().fg(Color::Rgb(34, 211, 238))),
        if ext_count > 0 {
            Span::styled(format!(" │ {} ext", ext_count), Style::default().fg(Color::Rgb(34, 197, 94)))
        } else {
            Span::raw("")
        },
        Span::styled(" │ Ctrl-P: commands  Esc: structural  Enter: commit", Style::default().fg(Color::Rgb(100, 116, 139))),
    ];
    let bar = ratatui::text::Line::from(spans);
    let paragraph = ratatui::widgets::Paragraph::new(bar)
        .style(Style::default().bg(Color::Rgb(15, 15, 26)));
    frame.render_widget(paragraph, area);
}
