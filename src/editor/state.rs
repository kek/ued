use crate::ast::node::AstNode;
use crate::ast::parser::UnisonParser;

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
        })
    }

    pub fn mode(&self) -> Mode { self.mode }
    pub fn source(&self) -> &str { &self.source }
    pub fn ast(&self) -> &AstNode { &self.ast }

    pub fn current_node(&self) -> &AstNode {
        let mut node = &self.ast;
        for &index in &self.cursor_path {
            node = &node.children[index];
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

    fn parent_node(&self) -> &AstNode {
        let mut node = &self.ast;
        for &index in &self.cursor_path[..self.cursor_path.len() - 1] {
            node = &node.children[index];
        }
        node
    }
}
