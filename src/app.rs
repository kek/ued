use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::prelude::*;
use crate::ast::parser::UnisonParser;
use crate::command::{CommandAction, CommandRegistry};
use crate::editor::navigation::handle_structural_key;
use crate::editor::state::EditorState;
use crate::ui;
use crate::ui::browser_state::BrowserState;
use crate::ui::command_palette::CommandPaletteState;

pub struct App {
    pub should_quit: bool,
    pub editor: Option<EditorState>,
    pub show_help: bool,
    parser: UnisonParser,
    palette: CommandPaletteState,
    registry: CommandRegistry,
    pub browser: BrowserState,
}

impl App {
    pub fn new() -> Self {
        Self {
            should_quit: false,
            editor: None,
            show_help: false,
            parser: UnisonParser::new(),
            palette: CommandPaletteState::new(),
            registry: CommandRegistry::new_with_builtins(),
            browser: BrowserState::new(),
        }
    }

    pub fn open_file(&mut self, path: &str) -> color_eyre::Result<()> {
        let editor = EditorState::from_file(path, &mut self.parser)?;
        self.editor = Some(editor);
        Ok(())
    }

    pub fn open_source(&mut self, source: &str) {
        if let Some(editor) = EditorState::from_source(source, &mut self.parser) {
            self.editor = Some(editor);
        }
    }

    pub async fn run(&mut self, terminal: &mut crate::terminal::Tui) -> color_eyre::Result<()> {
        if self.editor.is_none() {
            self.open_source("example : Nat -> Nat\nexample n =\n  n + 1\n");
        }
        while !self.should_quit {
            terminal.draw(|frame| self.render(frame))?;
            if crossterm::event::poll(std::time::Duration::from_millis(50))? {
                self.handle_events()?;
            }
        }
        Ok(())
    }

    fn render(&self, frame: &mut Frame) {
        if let Some(ref editor) = self.editor {
            ui::render(frame, editor, &self.palette, &self.registry, self.show_help, &self.browser);
        }
    }

    fn handle_palette_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => {
                self.palette.close();
            }
            KeyCode::Backspace => {
                if self.palette.query.is_empty() {
                    self.palette.close();
                } else {
                    self.palette.backspace();
                }
            }
            KeyCode::Char(ch) => {
                self.palette.insert_char(ch);
            }
            KeyCode::Enter => {
                // Execute first match
                let query = self.palette.query.clone();
                let results = self.registry.search(&query);
                if let Some(cmd) = results.first() {
                    let action = cmd.action.clone();
                    self.palette.close();
                    self.execute_command(action);
                } else {
                    self.palette.close();
                }
            }
            _ => {}
        }
    }

    fn execute_command(&mut self, action: CommandAction) {
        let editor = match self.editor.as_mut() {
            Some(e) => e,
            None => return,
        };
        match action {
            CommandAction::NavigateUp => { editor.move_up(); }
            CommandAction::NavigateDown => { editor.move_down(); }
            CommandAction::NavigateLeft => { editor.move_left(); }
            CommandAction::NavigateRight => { editor.move_right(); }
            CommandAction::NextSlot => { editor.next_slot(); }
            CommandAction::PrevSlot => { editor.prev_slot(); }
            CommandAction::EnterTextMode => { editor.enter_text_mode(); }
            CommandAction::Save => {
                let _ = editor.save();
            }
            CommandAction::Quit => {
                self.should_quit = true;
            }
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
                // F1 toggles help in any mode
                if code == KeyCode::F(1) {
                    self.show_help = !self.show_help;
                    return Ok(());
                }

                // Handle palette input when open
                if self.palette.is_open {
                    self.handle_palette_key(code);
                    return Ok(());
                }

                use crate::editor::state::Mode;
                // Peek at mode and handle palette-opening / save specially to avoid borrow issues
                let mode = self.editor.as_ref().map(|e| e.mode());
                let Some(mode) = mode else { return Ok(()); };

                match mode {
                    Mode::Structural => {
                        match code {
                            KeyCode::Char('p') if modifiers.contains(KeyModifiers::CONTROL) => {
                                self.palette.open();
                                return Ok(());
                            }
                            KeyCode::Char('s') if modifiers.contains(KeyModifiers::CONTROL) => {
                                if let Some(ref editor) = self.editor {
                                    let _ = editor.save();
                                }
                                return Ok(());
                            }
                            _ => {}
                        }
                    }
                    Mode::TextInput => {
                        match code {
                            KeyCode::Char('s') if modifiers.contains(KeyModifiers::CONTROL) => {
                                if let Some(ref editor) = self.editor {
                                    let _ = editor.save();
                                }
                                return Ok(());
                            }
                            _ => {}
                        }
                    }
                }

                let editor = match self.editor.as_mut() {
                    Some(e) => e,
                    None => return Ok(()),
                };
                let parser = &mut self.parser;
                match mode {
                    Mode::TextInput => {
                        crate::editor::text_input::handle_text_key(editor, code, modifiers, parser);
                    }
                    Mode::Structural => match code {
                        // Typing any character immediately enters text mode
                        KeyCode::Char(ch) => {
                            editor.enter_text_mode();
                            editor.insert_char(ch);
                        }
                        _ => { handle_structural_key(editor, code, modifiers); }
                    },
                }
            }
            _ => {}
        }
        Ok(())
    }
}
