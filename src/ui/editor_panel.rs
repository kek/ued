use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::text::{Line, Span};
use crate::editor::render::render_ast_to_lines;
use crate::editor::state::{EditorState, Mode};

pub fn render(frame: &mut Frame, area: Rect, editor: &EditorState) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Editor ")
        .border_style(Style::default().fg(Color::Rgb(124, 58, 237)));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines = render_ast_to_lines(editor.source(), editor.ast(), editor.current_node().id);

    if editor.mode() == Mode::TextInput {
        // Blank separator line
        lines.push(Line::from(""));

        // Text buffer line with cursor indicator
        let buffer_line = Line::from(vec![
            Span::styled("  \u{2503} ", Style::default().fg(Color::DarkGray)),
            Span::styled(editor.text_buffer().to_string(), Style::default().fg(Color::Green)),
            Span::styled("\u{258f}", Style::default().fg(Color::Green)),
        ]);
        lines.push(buffer_line);

        // Replacing node kind line
        let node_kind = editor.current_node().kind.clone();
        let kind_line = Line::from(vec![
            Span::styled("  \u{2503} ", Style::default().fg(Color::DarkGray)),
            Span::styled(format!("replacing: {}", node_kind), Style::default().fg(Color::DarkGray)),
        ]);
        lines.push(kind_line);
    }

    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, inner);
}
