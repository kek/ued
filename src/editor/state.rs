use crate::ast::node::AstNode;
use crate::ast::parser::UnisonParser;
use lsp_types::Diagnostic;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Structural,
    TextInput,
}

pub struct EditorState {
    source: String,
    ast: AstNode,
    cursor_path: Vec<usize>,
    mode: Mode,
    text_buffer: String,
    file_path: Option<String>,
    diagnostics: Vec<Diagnostic>,
    doc_version: i32,
}

impl EditorState {
    pub fn from_source(source: &str, parser: &mut UnisonParser) -> Option<Self> {
        let ast = parser.parse_to_ast(source)?;
        Some(Self {
            source: source.to_string(),
            ast,
            cursor_path: vec![],
            mode: Mode::Structural,
            text_buffer: String::new(),
            file_path: None,
            diagnostics: Vec::new(),
            doc_version: 0,
        })
    }

    pub fn from_file(path: &str, parser: &mut UnisonParser) -> color_eyre::Result<Self> {
        let source = std::fs::read_to_string(path)?;
        let ast = parser.parse_to_ast(&source)
            .ok_or_else(|| color_eyre::eyre::eyre!("Failed to parse {}", path))?;
        Ok(Self {
            source,
            ast,
            cursor_path: vec![],
            mode: Mode::Structural,
            text_buffer: String::new(),
            file_path: Some(path.to_string()),
            diagnostics: Vec::new(),
            doc_version: 0,
        })
    }

    pub fn file_path(&self) -> Option<&str> { self.file_path.as_deref() }

    pub fn diagnostics(&self) -> &[Diagnostic] { &self.diagnostics }
    pub fn set_diagnostics(&mut self, diagnostics: Vec<Diagnostic>) { self.diagnostics = diagnostics; }
    pub fn doc_version(&self) -> i32 { self.doc_version }
    pub fn increment_version(&mut self) -> i32 { self.doc_version += 1; self.doc_version }

    pub fn save(&self) -> color_eyre::Result<()> {
        if let Some(ref path) = self.file_path {
            std::fs::write(path, &self.source)?;
        }
        Ok(())
    }

    pub fn write_scratch(&self, path: &str) -> color_eyre::Result<()> {
        std::fs::write(path, &self.source)?;
        Ok(())
    }

    pub fn mode(&self) -> Mode { self.mode }
    pub fn source(&self) -> &str { &self.source }
    pub fn ast(&self) -> &AstNode { &self.ast }

    pub fn current_node(&self) -> &AstNode {
        let mut node = &self.ast;
        for &index in &self.cursor_path {
            match node.children.get(index) {
                Some(child) => node = child,
                None => return &self.ast, // fallback to root if path is stale
            }
        }
        node
    }

    pub fn breadcrumb_kinds(&self) -> Vec<&str> {
        let mut path = vec![self.ast.kind.as_str()];
        let mut node = &self.ast;
        for &index in &self.cursor_path {
            node = &node.children[index];
            path.push(node.kind.as_str());
        }
        path
    }

    pub fn move_down(&mut self) -> bool {
        if self.current_node().children.is_empty() { return false; }
        self.cursor_path.push(0);
        true
    }

    pub fn move_up(&mut self) -> bool {
        if self.cursor_path.is_empty() { return false; }
        self.cursor_path.pop();
        true
    }

    pub fn move_right(&mut self) -> bool {
        if let Some(&current_index) = self.cursor_path.last() {
            let parent = self.parent_node();
            if current_index + 1 < parent.children.len() {
                *self.cursor_path.last_mut().unwrap() = current_index + 1;
                return true;
            }
        }
        false
    }

    pub fn move_left(&mut self) -> bool {
        if let Some(&current_index) = self.cursor_path.last() {
            if current_index > 0 {
                *self.cursor_path.last_mut().unwrap() = current_index - 1;
                return true;
            }
        }
        false
    }

    pub fn next_slot(&mut self) -> bool {
        if !self.current_node().children.is_empty() {
            while !self.current_node().children.is_empty() {
                self.cursor_path.push(0);
            }
            return true;
        }
        loop {
            if self.move_right() {
                while !self.current_node().children.is_empty() {
                    self.cursor_path.push(0);
                }
                return true;
            }
            if !self.move_up() { return false; }
        }
    }

    pub fn prev_slot(&mut self) -> bool {
        if !self.current_node().children.is_empty() {
            while !self.current_node().children.is_empty() {
                let last = self.current_node().children.len() - 1;
                self.cursor_path.push(last);
            }
            return true;
        }
        loop {
            if self.move_left() {
                while !self.current_node().children.is_empty() {
                    let last = self.current_node().children.len() - 1;
                    self.cursor_path.push(last);
                }
                return true;
            }
            if !self.move_up() { return false; }
        }
    }

    pub fn cursor_path(&self) -> &[usize] { &self.cursor_path }

    pub fn text_buffer(&self) -> &str { &self.text_buffer }

    pub fn enter_text_mode(&mut self) {
        self.mode = Mode::TextInput;
        self.text_buffer.clear();
    }

    pub fn exit_text_mode(&mut self) {
        self.mode = Mode::Structural;
        self.text_buffer.clear();
    }

    pub fn insert_char(&mut self, ch: char) {
        self.text_buffer.push(ch);
    }

    pub fn backspace(&mut self) {
        if self.text_buffer.is_empty() {
            self.exit_text_mode();
        } else {
            self.text_buffer.pop();
        }
    }

    /// Try to parse the text buffer as a valid Unison expression.
    /// If it parses without errors, splice into source and snap to structural mode.
    pub fn try_snap(&mut self, parser: &mut UnisonParser) -> bool {
        if self.text_buffer.is_empty() {
            return false;
        }
        // Wrap in a minimal binding to test if it's a valid expression
        let test_source = format!("_snap_ = {}\n", self.text_buffer);
        if let Some(tree) = parser.parse(&test_source, None) {
            let root = tree.root_node();
            if !root.has_error() {
                return self.splice_text_buffer(parser);  // Task 10
            }
        }
        false
    }

    /// Replace the text of the current node with the text buffer contents,
    /// then reparse the entire source.
    pub fn splice_text_buffer(&mut self, parser: &mut UnisonParser) -> bool {
        if self.text_buffer.is_empty() {
            return false;
        }
        let node = self.current_node();
        let start = node.span.start_byte;
        let end = node.span.end_byte;

        let mut new_source = String::with_capacity(self.source.len());
        new_source.push_str(&self.source[..start]);
        new_source.push_str(&self.text_buffer);
        new_source.push_str(&self.source[end..]);

        if let Some(new_ast) = parser.parse_to_ast(&new_source) {
            self.source = new_source;
            self.ast = new_ast;
            self.cursor_path.clear();  // Reset to root
            self.text_buffer.clear();
            self.mode = Mode::Structural;
            return true;
        }
        false
    }

    /// Apply a full source replacement and reparse.
    pub fn apply_transform(&mut self, start: usize, end: usize, replacement: &str, parser: &mut UnisonParser) -> bool {
        let mut new_source = String::with_capacity(self.source.len());
        new_source.push_str(&self.source[..start]);
        new_source.push_str(replacement);
        new_source.push_str(&self.source[end..]);
        if let Some(new_ast) = parser.parse_to_ast(&new_source) {
            self.source = new_source;
            self.ast = new_ast;
            self.cursor_path.clear();
            return true;
        }
        false
    }

    /// Get parent of current node. None if at root.
    pub fn parent_for_current(&self) -> Option<&AstNode> {
        if self.cursor_path.is_empty() { return None; }
        Some(self.parent_node())
    }

    /// Get sibling at offset from current. 1=next, -1=prev.
    pub fn sibling_node(&self, offset: i32) -> Option<&AstNode> {
        if self.cursor_path.is_empty() { return None; }
        let current_index = *self.cursor_path.last().unwrap();
        let new_index = current_index as i32 + offset;
        if new_index < 0 { return None; }
        let parent = self.parent_node();
        parent.children.get(new_index as usize)
    }

    fn parent_node(&self) -> &AstNode {
        if self.cursor_path.is_empty() {
            return &self.ast;
        }
        let mut node = &self.ast;
        for &index in &self.cursor_path[..self.cursor_path.len() - 1] {
            match node.children.get(index) {
                Some(child) => node = child,
                None => return &self.ast,
            }
        }
        node
    }
}
