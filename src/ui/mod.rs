pub mod browser_panel;
pub mod docs_panel;
pub mod editor_panel;
pub mod status_bar;

use ratatui::prelude::*;
use crate::editor::state::EditorState;

pub fn render(frame: &mut Frame, editor: &EditorState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(frame.area());

    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(20), Constraint::Percentage(55), Constraint::Percentage(25)])
        .split(chunks[0]);

    browser_panel::render(frame, columns[0]);
    editor_panel::render(frame, columns[1], editor);
    docs_panel::render(frame, columns[2]);
    status_bar::render(frame, chunks[1], editor);
}
