use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, Paragraph};
use crate::command::CommandRegistry;

pub struct CommandPaletteState {
    pub is_open: bool,
    pub query: String,
}

impl CommandPaletteState {
    pub fn new() -> Self {
        Self { is_open: false, query: String::new() }
    }

    pub fn open(&mut self) {
        self.is_open = true;
        self.query.clear();
    }

    pub fn close(&mut self) {
        self.is_open = false;
        self.query.clear();
    }

    pub fn insert_char(&mut self, ch: char) {
        self.query.push(ch);
    }

    pub fn backspace(&mut self) {
        self.query.pop();
    }
}

pub fn render(frame: &mut Frame, palette: &CommandPaletteState, registry: &CommandRegistry) {
    if !palette.is_open {
        return;
    }

    let area = frame.area();
    let width = (area.width as f32 * 0.6) as u16;
    let max_results = 10u16;
    // 2 borders + 1 search line + 1 separator + up to max_results results
    let height = (2 + 1 + 1 + max_results).min(area.height.saturating_sub(4));
    let x = (area.width.saturating_sub(width)) / 2;
    let y = (area.height.saturating_sub(height)) / 3;

    let palette_area = Rect { x, y, width, height };

    // Clear background
    frame.render_widget(Clear, palette_area);

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Command Palette ")
        .border_style(Style::default().fg(Color::Cyan));

    let inner = block.inner(palette_area);
    frame.render_widget(block, palette_area);

    if inner.height < 2 {
        return;
    }

    // Search input area (first line)
    let input_area = Rect { x: inner.x, y: inner.y, width: inner.width, height: 1 };
    // Results area (remaining lines)
    let results_area = Rect {
        x: inner.x,
        y: inner.y + 1,
        width: inner.width,
        height: inner.height.saturating_sub(1),
    };

    let search_text = format!("> {}", palette.query);
    let input_paragraph = Paragraph::new(search_text)
        .style(Style::default().fg(Color::White));
    frame.render_widget(input_paragraph, input_area);

    let results = registry.search(&palette.query);
    let max_show = results_area.height as usize;
    let items: Vec<ListItem> = results.iter().take(max_show).enumerate().map(|(i, cmd)| {
        let style = if i == 0 {
            Style::default().fg(Color::Black).bg(Color::Cyan)
        } else {
            Style::default().fg(Color::White)
        };
        ListItem::new(format!("  {}", cmd.name)).style(style)
    }).collect();

    let list = List::new(items);
    frame.render_widget(list, results_area);
}
