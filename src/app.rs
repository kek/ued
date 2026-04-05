use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Paragraph},
};

use crate::terminal::Tui;

pub struct App {
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        Self { should_quit: false }
    }

    pub fn run(&mut self, terminal: &mut Tui) -> Result<()> {
        while !self.should_quit {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn render(&self, frame: &mut Frame) {
        let area = frame.area();

        // Split into three columns: 20% | 55% | 25%
        let columns = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(20),
                Constraint::Percentage(55),
                Constraint::Percentage(25),
            ])
            .split(area);

        let browser_block = Block::default()
            .title(" Browser ")
            .borders(Borders::ALL);
        let editor_block = Block::default()
            .title(" Editor ")
            .borders(Borders::ALL);
        let docs_block = Block::default()
            .title(" Docs ")
            .borders(Borders::ALL);

        let browser = Paragraph::new("(namespace browser)")
            .block(browser_block)
            .alignment(Alignment::Center);
        let editor = Paragraph::new("(structural editor)")
            .block(editor_block)
            .alignment(Alignment::Center);
        let docs = Paragraph::new("(documentation)")
            .block(docs_block)
            .alignment(Alignment::Center);

        frame.render_widget(browser, columns[0]);
        frame.render_widget(editor, columns[1]);
        frame.render_widget(docs, columns[2]);
    }

    fn handle_events(&mut self) -> Result<()> {
        if let Event::Key(key) = event::read()? {
            self.handle_key(key);
        }
        Ok(())
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.should_quit = true;
            }
            _ => {}
        }
    }
}
