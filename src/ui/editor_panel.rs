use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph};
use crate::editor::render::render_ast_to_lines;
use crate::editor::state::EditorState;

pub fn render(frame: &mut Frame, area: Rect, editor: &EditorState) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Editor ")
        .border_style(Style::default().fg(Color::Rgb(124, 58, 237)));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let lines = render_ast_to_lines(editor.source(), editor.ast(), editor.current_node().id);
    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, inner);
}
