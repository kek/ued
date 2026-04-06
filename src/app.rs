use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::prelude::*;
use crate::ast::parser::UnisonParser;
use crate::command::{CommandAction, CommandRegistry};
use crate::editor::navigation::handle_structural_key;
use crate::editor::state::EditorState;
use crate::ucm::connection::UcmConnection;
use crate::ui;
use crate::ui::browser_state::BrowserState;
use crate::ui::command_palette::CommandPaletteState;
use crate::ui::docs_state::{DocsState, UcmStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Editor,
    Browser,
}

pub struct App {
    pub should_quit: bool,
    pub editor: Option<EditorState>,
    pub show_help: bool,
    parser: UnisonParser,
    palette: CommandPaletteState,
    registry: CommandRegistry,
    pub browser: BrowserState,
    ucm: Option<UcmConnection>,
    pub docs: DocsState,
    focus: Focus,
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
            ucm: None,
            docs: DocsState::new(),
            focus: Focus::Editor,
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

        // Try to connect to UCM
        self.ucm = UcmConnection::connect().await;
        if let Some(ref ucm) = self.ucm {
            self.docs.ucm_status = UcmStatus::Connected;
            if let Ok(listing) = ucm.client().list_namespace(&ucm.project, &ucm.branch, "").await {
                self.browser.load_root(&listing);
            }
        }

        while !self.should_quit {
            terminal.draw(|frame| self.render(frame))?;
            if crossterm::event::poll(std::time::Duration::from_millis(50))? {
                self.handle_events().await?;
            }
        }
        Ok(())
    }

    fn render(&self, frame: &mut Frame) {
        if let Some(ref editor) = self.editor {
            ui::render(frame, editor, &self.palette, &self.registry, self.show_help, &self.browser, &self.docs);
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
            CommandAction::UcmAdd | CommandAction::UcmUpdate => {
                let _ = editor.write_scratch(".ued-scratch.u");
            }
        }
    }

    async fn handle_events(&mut self) -> color_eyre::Result<()> {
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
                let mode = self.editor.as_ref().map(|e| e.mode());
                let Some(mode) = mode else { return Ok(()); };

                // Ctrl-Left/Right switches panel focus (works in structural mode only)
                if modifiers.contains(KeyModifiers::CONTROL) {
                    match code {
                        KeyCode::Left => { self.focus = Focus::Browser; return Ok(()); }
                        KeyCode::Right => { self.focus = Focus::Editor; return Ok(()); }
                        _ => {}
                    }
                }

                // When focus is Browser and mode is Structural, handle browser keys
                if self.focus == Focus::Browser && mode == Mode::Structural {
                    match code {
                        KeyCode::Up => self.browser.move_up(),
                        KeyCode::Down => self.browser.move_down(),
                        KeyCode::Enter | KeyCode::Right => {
                            self.browser_toggle_or_open().await;
                        }
                        KeyCode::Left => {
                            let selected = self.browser.selected;
                            if let Some(entry) = self.browser.selected_entry() {
                                if entry.expanded {
                                    self.browser.collapse(selected);
                                }
                            }
                        }
                        KeyCode::Char(ch) => {
                            // Typing in browser still enters text mode in editor
                            self.focus = Focus::Editor;
                            if let Some(editor) = self.editor.as_mut() {
                                editor.enter_text_mode();
                                editor.insert_char(ch);
                            }
                        }
                        _ => {}
                    }
                    return Ok(());
                }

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

    async fn browser_toggle_or_open(&mut self) {
        let selected = self.browser.selected;
        let entry = match self.browser.entries.get(selected) {
            Some(e) => e.clone(),
            None => return,
        };
        use crate::ui::browser_state::EntryKind;
        match &entry.kind {
            EntryKind::Namespace { .. } => {
                if entry.expanded {
                    self.browser.collapse(selected);
                } else if !entry.children_loaded {
                    if let Some(ref ucm) = self.ucm {
                        let ns_path = self.browser_entry_path(selected);
                        if let Ok(listing) = ucm.client().list_namespace(
                            &ucm.project, &ucm.branch, &ns_path
                        ).await {
                            self.browser.load_children(selected, &listing);
                        }
                    }
                } else {
                    self.browser.entries[selected].expanded = true;
                }
            }
            _ => {}
        }
    }

    fn browser_entry_path(&self, index: usize) -> String {
        let mut parts: Vec<&str> = Vec::new();
        let target_depth = self.browser.entries[index].depth;
        parts.push(&self.browser.entries[index].name);
        let mut current_depth = target_depth;
        for i in (0..index).rev() {
            if self.browser.entries[i].depth < current_depth {
                parts.push(&self.browser.entries[i].name);
                current_depth = self.browser.entries[i].depth;
                if current_depth == 0 { break; }
            }
        }
        parts.reverse();
        parts.join(".")
    }
}
