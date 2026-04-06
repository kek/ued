pub mod browser_panel;
pub mod browser_state;
pub mod command_palette;
pub mod docs_panel;
pub mod docs_state;
pub mod editor_panel;
pub mod status_bar;

use ratatui::prelude::*;
use crate::command::CommandRegistry;
use crate::editor::state::EditorState;
use crate::ui::browser_state::BrowserState;
use crate::ui::command_palette::CommandPaletteState;
use crate::ui::docs_state::DocsState;

pub fn render(frame: &mut Frame, editor: &EditorState, palette: &CommandPaletteState, registry: &CommandRegistry, show_help: bool, browser: &BrowserState, docs: &DocsState, ext_count: usize) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(frame.area());

    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(20), Constraint::Percentage(55), Constraint::Percentage(25)])
        .split(chunks[0]);

    browser_panel::render(frame, columns[0], browser);
    editor_panel::render(frame, columns[1], editor, show_help);
    docs_panel::render(frame, columns[2], docs);
    status_bar::render(frame, chunks[1], editor, ext_count);
    command_palette::render(frame, palette, registry);
}
