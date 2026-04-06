use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::text::{Line, Span};
use crate::editor::render::render_ast_to_lines;
use crate::editor::state::{EditorState, Mode};

const HELP_LINES: &[(&str, &str)] = &[
    ("Arrow keys", "Navigate AST (Up=parent, Down=child, Left/Right=sibling)"),
    ("Tab / Shift-Tab", "Jump to next / previous leaf node"),
    ("Type any key", "Start typing to replace selected node"),
    ("Enter", "Commit typed text into AST"),
    ("Escape", "Cancel text input, return to structural mode"),
    ("Ctrl-P", "Open command palette"),
    ("Ctrl-S", "Save file"),
    ("Ctrl-C", "Quit"),
    ("F1", "Toggle this help"),
    ("Ctrl-P + ext name", "Run a Unison extension command"),
    ("Ctrl-P + reload", "Reload extensions from codebase"),
    ("Ctrl-Left/Right", "Switch focus between panels"),
];

pub fn render(frame: &mut Frame, area: Rect, editor: &EditorState, show_help: bool) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Editor ")
        .border_style(Style::default().fg(Color::Rgb(124, 58, 237)));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if show_help {
        // Split inner area: code on top, help on bottom
        let help_height = (HELP_LINES.len() as u16) + 2; // +2 for header + separator
        let splits = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(1), Constraint::Length(help_height)])
            .split(inner);

        render_code(frame, splits[0], editor);
        render_help(frame, splits[1]);
    } else {
        render_code(frame, inner, editor);
    }
}

fn render_code(frame: &mut Frame, area: Rect, editor: &EditorState) {
    let mut lines = render_ast_to_lines(editor.source(), editor.ast(), editor.current_node().id);

    if editor.mode() == Mode::TextInput {
        lines.push(Line::from(""));
        let buffer_line = Line::from(vec![
            Span::styled("  \u{2503} ", Style::default().fg(Color::DarkGray)),
            Span::styled(editor.text_buffer().to_string(), Style::default().fg(Color::Green)),
            Span::styled("\u{258f}", Style::default().fg(Color::Green)),
        ]);
        lines.push(buffer_line);

        let node_kind = editor.current_node().kind.clone();
        let kind_line = Line::from(vec![
            Span::styled("  \u{2503} ", Style::default().fg(Color::DarkGray)),
            Span::styled(format!("replacing: {}", node_kind), Style::default().fg(Color::DarkGray)),
        ]);
        lines.push(kind_line);
    }

    // Show diagnostics below the code
    if !editor.diagnostics().is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "\u{2500}\u{2500} Diagnostics \u{2500}\u{2500}",
            Style::default().fg(Color::Rgb(239, 68, 68)),
        )));
        for diag in editor.diagnostics() {
            let severity = match diag.severity {
                Some(lsp_types::DiagnosticSeverity::ERROR) => "error",
                Some(lsp_types::DiagnosticSeverity::WARNING) => "warn",
                Some(lsp_types::DiagnosticSeverity::INFORMATION) => "info",
                Some(lsp_types::DiagnosticSeverity::HINT) => "hint",
                _ => "note",
            };
            let style = match diag.severity {
                Some(lsp_types::DiagnosticSeverity::ERROR) => Style::default().fg(Color::Rgb(239, 68, 68)),
                Some(lsp_types::DiagnosticSeverity::WARNING) => Style::default().fg(Color::Rgb(251, 191, 36)),
                _ => Style::default().fg(Color::Rgb(148, 163, 184)),
            };
            let loc = format!("  {}:{}: ", diag.range.start.line + 1, diag.range.start.character + 1);
            lines.push(Line::from(vec![
                Span::styled(loc, Style::default().fg(Color::Rgb(100, 116, 139))),
                Span::styled(format!("[{}] ", severity), style),
                Span::styled(diag.message.clone(), style),
            ]));
        }
    }

    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, area);
}

fn render_help(frame: &mut Frame, area: Rect) {
    let dim = Style::default().fg(Color::Rgb(100, 116, 139));
    let key_style = Style::default().fg(Color::Rgb(192, 132, 252));
    let desc_style = Style::default().fg(Color::Rgb(148, 163, 184));

    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(Span::styled(
        "\u{2500}\u{2500} Keybindings (F1 to close) \u{2500}\u{2500}",
        dim,
    )));

    for (key, desc) in HELP_LINES {
        lines.push(Line::from(vec![
            Span::styled(format!("  {:<20}", key), key_style),
            Span::styled(*desc, desc_style),
        ]));
    }

    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, area);
}
