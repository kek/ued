use crate::ast::node::AstNode;

#[derive(Debug, Clone)]
struct Breadcrumb<'a> {
    node: &'a AstNode,
    child_index: usize,
}

#[derive(Debug, Clone)]
pub struct Cursor<'a> {
    current: &'a AstNode,
    breadcrumbs: Vec<Breadcrumb<'a>>,
}

impl<'a> Cursor<'a> {
    pub fn new(root: &'a AstNode) -> Self {
        Self {
            current: root,
            breadcrumbs: Vec::new(),
        }
    }

    pub fn current(&self) -> &'a AstNode {
        self.current
    }

    pub fn move_down(&mut self) -> bool {
        if self.current.children.is_empty() {
            return false;
        }
        let parent = self.current;
        self.breadcrumbs.push(Breadcrumb {
            node: parent,
            child_index: 0,
        });
        self.current = &parent.children[0];
        true
    }

    pub fn move_up(&mut self) -> bool {
        match self.breadcrumbs.pop() {
            Some(crumb) => {
                self.current = crumb.node;
                true
            }
            None => false,
        }
    }

    pub fn move_right(&mut self) -> bool {
        if let Some(crumb) = self.breadcrumbs.last_mut() {
            let next_index = crumb.child_index + 1;
            if next_index < crumb.node.children.len() {
                crumb.child_index = next_index;
                self.current = &crumb.node.children[next_index];
                return true;
            }
        }
        false
    }

    pub fn move_left(&mut self) -> bool {
        if let Some(crumb) = self.breadcrumbs.last_mut() {
            if crumb.child_index > 0 {
                crumb.child_index -= 1;
                self.current = &crumb.node.children[crumb.child_index];
                return true;
            }
        }
        false
    }

    pub fn breadcrumb_kinds(&self) -> Vec<&str> {
        let mut path: Vec<&str> = self.breadcrumbs.iter().map(|b| b.node.kind.as_str()).collect();
        path.push(self.current.kind.as_str());
        path
    }

    pub fn next_leaf(&mut self) -> bool {
        if !self.current.children.is_empty() {
            while !self.current.children.is_empty() {
                self.move_down();
            }
            return true;
        }
        loop {
            if self.move_right() {
                while !self.current.children.is_empty() {
                    self.move_down();
                }
                return true;
            }
            if !self.move_up() {
                return false;
            }
        }
    }

    pub fn prev_leaf(&mut self) -> bool {
        if !self.current.children.is_empty() {
            while !self.current.children.is_empty() {
                let last = self.current.children.len() - 1;
                let parent = self.current;
                self.breadcrumbs.push(Breadcrumb {
                    node: parent,
                    child_index: last,
                });
                self.current = &parent.children[last];
            }
            return true;
        }
        loop {
            if self.move_left() {
                while !self.current.children.is_empty() {
                    let last = self.current.children.len() - 1;
                    let parent = self.current;
                    self.breadcrumbs.push(Breadcrumb {
                        node: parent,
                        child_index: last,
                    });
                    self.current = &parent.children[last];
                }
                return true;
            }
            if !self.move_up() {
                return false;
            }
        }
    }

    pub fn depth(&self) -> usize {
        self.breadcrumbs.len()
    }

    pub fn child_index(&self) -> Option<usize> {
        self.breadcrumbs.last().map(|b| b.child_index)
    }
}
