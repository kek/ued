use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph};

pub fn render(frame: &mut Frame, area: Rect) {
    let content = Paragraph::new("(Phase 2)")
        .block(Block::default().borders(Borders::ALL).title(" Browser ")
            .border_style(Style::default().fg(Color::Rgb(100, 116, 139))))
        .style(Style::default().fg(Color::Rgb(100, 116, 139)));
    frame.render_widget(content, area);
}
