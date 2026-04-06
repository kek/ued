use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::prelude::*;
use crate::ast::parser::UnisonParser;
use crate::editor::navigation::handle_structural_key;
use crate::editor::state::EditorState;
use crate::ui;

pub struct App {
    pub should_quit: bool,
    pub editor: Option<EditorState>,
    parser: UnisonParser,
}

impl App {
    pub fn new() -> Self {
        Self { should_quit: false, editor: None, parser: UnisonParser::new() }
    }

    pub fn open_file(&mut self, path: &str) -> color_eyre::Result<()> {
        let source = std::fs::read_to_string(path)?;
        let editor = EditorState::from_source(&source, &mut self.parser)
            .ok_or_else(|| color_eyre::eyre::eyre!("Failed to parse {}", path))?;
        self.editor = Some(editor);
        Ok(())
    }

    pub fn open_source(&mut self, source: &str) {
        if let Some(editor) = EditorState::from_source(source, &mut self.parser) {
            self.editor = Some(editor);
        }
    }

    pub fn run(&mut self, terminal: &mut crate::terminal::Tui) -> color_eyre::Result<()> {
        if self.editor.is_none() {
            self.open_source("example : Nat -> Nat\nexample n =\n  n + 1\n");
        }
        while !self.should_quit {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn render(&self, frame: &mut Frame) {
        if let Some(ref editor) = self.editor {
            ui::render(frame, editor);
        }
    }

    fn handle_events(&mut self) -> color_eyre::Result<()> {
        let event = event::read()?;
        match event {
            Event::Key(KeyEvent { code: KeyCode::Char('c'), modifiers, .. })
                if modifiers.contains(KeyModifiers::CONTROL) => {
                self.should_quit = true;
            }
            Event::Key(KeyEvent { code, modifiers, .. }) => {
                let editor = match self.editor.as_mut() {
                    Some(e) => e,
                    None => return Ok(()),
                };
                let parser = &mut self.parser;
                use crate::editor::state::Mode;
                let mut quit = false;
                match editor.mode() {
                    Mode::TextInput => {
                        crate::editor::text_input::handle_text_key(editor, code, modifiers, parser);
                    }
                    Mode::Structural => match code {
                        KeyCode::Char('q') => quit = true,
                        KeyCode::Enter => editor.enter_text_mode(),
                        _ => { handle_structural_key(editor, code, modifiers); }
                    },
                }
                if quit { self.should_quit = true; }
            }
            _ => {}
        }
        Ok(())
    }
}
