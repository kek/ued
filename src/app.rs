use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::prelude::*;
use crate::ast::parser::UnisonParser;
use crate::command::{CommandAction, CommandRegistry};
use crate::editor::navigation::handle_structural_key;
use crate::editor::state::EditorState;
use crate::extension::host::ExtensionHost;
use crate::extension::registry::ExtensionRegistry;
use crate::extension::protocol::ExtensionRequest;
use crate::lsp::client::{LspClient, LspEvent};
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
    lsp: Option<LspClient>,
    ext_host: Option<ExtensionHost>,
    ext_registry: ExtensionRegistry,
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
            lsp: None,
            ext_host: None,
            ext_registry: ExtensionRegistry::new(),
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

        // Discover extensions
        if let Some(ref ucm) = self.ucm {
            self.ext_registry.discover(ucm.client(), &ucm.project, &ucm.branch).await;
        }
        // Register discovered extensions as commands
        for ext in self.ext_registry.all() {
            self.registry.register(crate::command::Command {
                name: ext.name.clone(),
                description: ext.description.clone(),
                action: CommandAction::RunExtension(ext.name.clone()),
            });
        }

        // Try to connect to LSP (try multiple hosts for VM environments)
        for host in crate::ucm::connection::candidate_hosts() {
            if let Some(client) = LspClient::connect(&host, 5757).await {
                self.lsp = Some(client);
                break;
            }
        }

        // Send didOpen if LSP connected and editor has content
        if let (Some(lsp), Some(editor)) = (&self.lsp, &self.editor) {
            let uri = Self::editor_uri(editor);
            lsp.did_open(&uri, editor.source()).await;
        }

        while !self.should_quit {
            terminal.draw(|frame| self.render(frame))?;
            if crossterm::event::poll(std::time::Duration::from_millis(50))? {
                self.handle_events().await?;
            }

            // Poll LSP events
            if let Some(ref mut lsp) = self.lsp {
                while let Ok(event) = lsp.events.try_recv() {
                    match event {
                        LspEvent::Diagnostics { diagnostics, .. } => {
                            if let Some(ref mut editor) = self.editor {
                                editor.set_diagnostics(diagnostics.clone());
                            }
                            // Update UCM status based on diagnostics
                            let error_count = diagnostics.iter()
                                .filter(|d| d.severity == Some(lsp_types::DiagnosticSeverity::ERROR))
                                .count();
                            if diagnostics.is_empty() {
                                self.docs.ucm_status = UcmStatus::TypecheckOk;
                            } else if error_count > 0 {
                                self.docs.ucm_status = UcmStatus::TypecheckError(
                                    format!("{} error{}", error_count, if error_count == 1 { "" } else { "s" })
                                );
                            }
                        }
                        LspEvent::Hover(contents) => {
                            if let Some(contents) = contents {
                                let text = extract_hover_text(&contents);
                                if !text.is_empty() {
                                    // Set the name from current editor node
                                    if let Some(ref editor) = self.editor {
                                        let node = editor.current_node();
                                        if node.is_leaf() {
                                            self.docs.definition_name = Some(node.text.clone());
                                        } else {
                                            self.docs.definition_name = Some(node.kind.clone());
                                        }
                                    }
                                    self.docs.definition_type = Some(text);
                                }
                            } else {
                                // Null hover result — clear
                                self.docs.definition_name = None;
                                self.docs.definition_type = None;
                            }
                        }
                        LspEvent::Completions(_items) => {
                            // Completions will be used in Phase 3
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn render(&self, frame: &mut Frame) {
        if let Some(ref editor) = self.editor {
            ui::render(frame, editor, &self.palette, &self.registry, self.show_help, &self.browser, &self.docs, self.ext_registry.all().len());
        }
    }

    fn is_transform(action: &CommandAction) -> bool {
        matches!(action,
            CommandAction::WrapParens | CommandAction::WrapLet | CommandAction::WrapIf
            | CommandAction::WrapMatch | CommandAction::WrapLambda | CommandAction::WrapHandler
            | CommandAction::Unwrap | CommandAction::ExtractBinding
            | CommandAction::SwapRight | CommandAction::SwapLeft
        )
    }

    fn execute_transform(editor: &mut EditorState, parser: &mut UnisonParser, action: &CommandAction) {
        use crate::editor::transforms;
        let node = editor.current_node();
        let start = node.span.start_byte;
        let end = node.span.end_byte;

        let new_source = match action {
            CommandAction::WrapParens => transforms::wrap_parens(editor.source(), start, end),
            CommandAction::WrapIf => transforms::wrap_if(editor.source(), start, end),
            CommandAction::WrapMatch => transforms::wrap_match(editor.source(), start, end),
            CommandAction::WrapLambda => transforms::wrap_lambda(editor.source(), start, end),
            CommandAction::WrapHandler => transforms::wrap_handler(editor.source(), start, end),
            CommandAction::WrapLet => transforms::wrap_let(editor.source(), start, end, "_name"),
            CommandAction::ExtractBinding => transforms::extract_binding(editor.source(), start, end, "_extracted"),
            CommandAction::Unwrap => transforms::unwrap_outer(editor.source(), start, end),
            CommandAction::SwapRight => {
                if let Some(next) = editor.sibling_node(1) {
                    let ns = next.span.start_byte;
                    let ne = next.span.end_byte;
                    transforms::swap_spans(editor.source(), (start, end), (ns, ne))
                } else { return; }
            }
            CommandAction::SwapLeft => {
                if let Some(prev) = editor.sibling_node(-1) {
                    let ps = prev.span.start_byte;
                    let pe = prev.span.end_byte;
                    transforms::swap_spans(editor.source(), (ps, pe), (start, end))
                } else { return; }
            }
            _ => return,
        };

        // Replace entire source with the transformed version
        let len = editor.source().len();
        editor.apply_transform(0, len, &new_source, parser);
    }

    async fn handle_palette_key(&mut self, code: KeyCode) {
        // Handle prompt input first
        if self.palette.is_prompting() {
            match code {
                KeyCode::Esc => {
                    self.palette.close();
                }
                KeyCode::Backspace => {
                    let is_empty = self.palette.prompt.as_ref().map_or(true, |p| p.input.is_empty());
                    if is_empty {
                        self.palette.close();
                    } else if let Some(ref mut prompt) = self.palette.prompt {
                        prompt.input.pop();
                    }
                }
                KeyCode::Char(ch) => {
                    if let Some(ref mut prompt) = self.palette.prompt {
                        prompt.input.push(ch);
                    }
                }
                KeyCode::Enter => {
                    let (name, action) = match self.palette.prompt.take() {
                        Some(p) => (p.input, p.action),
                        None => return,
                    };
                    self.palette.close();
                    if let Some(ref mut editor) = self.editor {
                        use crate::editor::transforms;
                        let node = editor.current_node();
                        let start = node.span.start_byte;
                        let end = node.span.end_byte;
                        let new_source = match action {
                            CommandAction::WrapLet => transforms::wrap_let(editor.source(), start, end, &name),
                            CommandAction::ExtractBinding => transforms::extract_binding(editor.source(), start, end, &name),
                            _ => return,
                        };
                        let len = editor.source().len();
                        editor.apply_transform(0, len, &new_source, &mut self.parser);
                    }
                }
                _ => {}
            }
            return;
        }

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
                let query = self.palette.query.clone();
                let results = self.registry.search(&query);
                if let Some(cmd) = results.first() {
                    let action = cmd.action.clone();
                    if matches!(action, CommandAction::WrapLet) {
                        self.palette.query.clear();
                        self.palette.start_prompt("Binding name".to_string(), action);
                    } else if matches!(action, CommandAction::ExtractBinding) {
                        self.palette.query.clear();
                        self.palette.start_prompt("Extract as".to_string(), action);
                    } else if let CommandAction::RunExtension(ref name) = action {
                        let name = name.clone();
                        self.palette.close();
                        self.run_extension(&name).await;
                    } else if matches!(action, CommandAction::ReloadExtensions) {
                        self.palette.close();
                        self.reload_extensions().await;
                    } else {
                        self.palette.close();
                        if Self::is_transform(&action) {
                            if let Some(ref mut editor) = self.editor {
                                Self::execute_transform(editor, &mut self.parser, &action);
                            }
                        } else {
                            self.execute_command(action);
                        }
                    }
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
            CommandAction::WrapParens | CommandAction::WrapLet | CommandAction::WrapIf
            | CommandAction::WrapMatch | CommandAction::WrapLambda | CommandAction::WrapHandler
            | CommandAction::Unwrap | CommandAction::ExtractBinding
            | CommandAction::SwapRight | CommandAction::SwapLeft => {}
            CommandAction::RunExtension(_) | CommandAction::ReloadExtensions => {}
        }
    }

    async fn run_extension(&mut self, name: &str) {
        let (source, start, end, kind, text) = {
            let Some(editor) = self.editor.as_ref() else { return };
            let node = editor.current_node();
            (
                editor.source().to_string(),
                node.span.start_byte,
                node.span.end_byte,
                node.kind.clone(),
                node.text.clone(),
            )
        };

        let request = ExtensionRequest {
            command: name.to_string(),
            source,
            selection_start: start,
            selection_end: end,
            node_kind: kind,
            node_text: text,
        };

        if let Some(ref mut host) = self.ext_host {
            if let Some(response) = host.execute(&request).await {
                use crate::extension::protocol::ExtensionResponse;
                match response {
                    ExtensionResponse::Replace { source } => {
                        if let Some(ref mut editor) = self.editor {
                            let len = editor.source().len();
                            editor.apply_transform(0, len, &source, &mut self.parser);
                        }
                    }
                    ExtensionResponse::Message { text } => {
                        self.docs.definition_name = Some("Extension".to_string());
                        self.docs.definition_type = Some(text);
                    }
                    ExtensionResponse::Error { message } => {
                        self.docs.definition_name = Some("Extension Error".to_string());
                        self.docs.definition_type = Some(message);
                    }
                    ExtensionResponse::Noop => {}
                }
            }
        }
    }

    async fn reload_extensions(&mut self) {
        self.ext_registry = ExtensionRegistry::new();
        if let Some(ref ucm) = self.ucm {
            self.ext_registry.discover(ucm.client(), &ucm.project, &ucm.branch).await;
        }
        for ext in self.ext_registry.all() {
            self.registry.register(crate::command::Command {
                name: ext.name.clone(),
                description: ext.description.clone(),
                action: CommandAction::RunExtension(ext.name.clone()),
            });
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
                    self.handle_palette_key(code).await;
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

        // Sync document changes with LSP
        if let Some(ref lsp) = self.lsp {
            if let Some(ref mut editor) = self.editor {
                let version = editor.increment_version();
                let uri = Self::editor_uri(editor);
                lsp.did_change(&uri, version, editor.source()).await;
            }
        }

        // Request hover for current cursor position
        if let Some(ref lsp) = self.lsp {
            if let Some(ref editor) = self.editor {
                if editor.mode() == crate::editor::state::Mode::Structural {
                    let node = editor.current_node();
                    let uri = Self::editor_uri(editor);
                    lsp.hover(&uri, node.span.start_row as u32, node.span.start_col as u32).await;
                }
            }
        }

        Ok(())
    }

    fn editor_uri(editor: &EditorState) -> String {
        match editor.file_path() {
            Some(path) => {
                let canonical = std::fs::canonicalize(path).unwrap_or_else(|_| path.into());
                format!("file://{}", canonical.display())
            }
            None => "file:///tmp/ued-scratch.u".to_string(),
        }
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

fn extract_hover_text(contents: &lsp_types::HoverContents) -> String {
    match contents {
        lsp_types::HoverContents::Scalar(lsp_types::MarkedString::String(s)) => s.clone(),
        lsp_types::HoverContents::Scalar(lsp_types::MarkedString::LanguageString(ls)) => ls.value.clone(),
        lsp_types::HoverContents::Array(items) => {
            items.iter().map(|item| match item {
                lsp_types::MarkedString::String(s) => s.clone(),
                lsp_types::MarkedString::LanguageString(ls) => ls.value.clone(),
            }).collect::<Vec<_>>().join("\n")
        }
        lsp_types::HoverContents::Markup(markup) => markup.value.clone(),
    }
}
