use ued::ast::cursor::Cursor;
use ued::ast::node::{AstNode, NodeId, Span};

fn make_span() -> Span {
    Span { start_byte: 0, end_byte: 0, start_row: 0, start_col: 0, end_row: 0, end_col: 0 }
}

fn leaf(kind: &str, text: &str, id: usize) -> AstNode {
    AstNode {
        id: NodeId(id),
        kind: kind.to_string(),
        span: make_span(),
        text: text.to_string(),
        children: vec![],
        is_named: true,
    }
}

fn branch(kind: &str, children: Vec<AstNode>, id: usize) -> AstNode {
    AstNode {
        id: NodeId(id),
        kind: kind.to_string(),
        span: make_span(),
        text: String::new(),
        children,
        is_named: true,
    }
}

/// Build a small tree:
///   root
///   ├── a
///   │   ├── x (leaf)
///   │   └── y (leaf)
///   └── b (leaf)
fn test_tree() -> AstNode {
    branch("root", vec![
        branch("a", vec![
            leaf("x", "x_val", 3),
            leaf("y", "y_val", 4),
        ], 2),
        leaf("b", "b_val", 5),
    ], 1)
}

#[test]
fn cursor_starts_at_root() {
    let tree = test_tree();
    let cursor = Cursor::new(&tree);
    assert_eq!(cursor.current().kind, "root");
}

#[test]
fn cursor_move_down_to_first_child() {
    let tree = test_tree();
    let mut cursor = Cursor::new(&tree);
    assert!(cursor.move_down());
    assert_eq!(cursor.current().kind, "a");
}

#[test]
fn cursor_move_right_to_sibling() {
    let tree = test_tree();
    let mut cursor = Cursor::new(&tree);
    cursor.move_down(); // at "a"
    assert!(cursor.move_right());
    assert_eq!(cursor.current().kind, "b");
}

#[test]
fn cursor_move_left_to_sibling() {
    let tree = test_tree();
    let mut cursor = Cursor::new(&tree);
    cursor.move_down(); // at "a"
    cursor.move_right(); // at "b"
    assert!(cursor.move_left());
    assert_eq!(cursor.current().kind, "a");
}

#[test]
fn cursor_move_up_to_parent() {
    let tree = test_tree();
    let mut cursor = Cursor::new(&tree);
    cursor.move_down(); // at "a"
    assert!(cursor.move_up());
    assert_eq!(cursor.current().kind, "root");
}

#[test]
fn cursor_cannot_move_up_from_root() {
    let tree = test_tree();
    let mut cursor = Cursor::new(&tree);
    assert!(!cursor.move_up());
}

#[test]
fn cursor_cannot_move_down_from_leaf() {
    let tree = test_tree();
    let mut cursor = Cursor::new(&tree);
    cursor.move_down(); // at "a"
    cursor.move_right(); // at "b" (leaf)
    assert!(!cursor.move_down());
}

#[test]
fn cursor_cannot_move_right_past_last_sibling() {
    let tree = test_tree();
    let mut cursor = Cursor::new(&tree);
    cursor.move_down(); // at "a"
    cursor.move_right(); // at "b"
    assert!(!cursor.move_right());
}

#[test]
fn cursor_breadcrumb_path() {
    let tree = test_tree();
    let mut cursor = Cursor::new(&tree);
    cursor.move_down(); // "a"
    cursor.move_down(); // "x"
    cursor.move_right(); // "y"
    let path = cursor.breadcrumb_kinds();
    assert_eq!(path, vec!["root", "a", "y"]);
}

#[test]
fn cursor_next_leaf() {
    let tree = test_tree();
    let mut cursor = Cursor::new(&tree);
    // Navigate to first leaf
    assert!(cursor.next_leaf());
    assert_eq!(cursor.current().kind, "x");
    // Next leaf
    assert!(cursor.next_leaf());
    assert_eq!(cursor.current().kind, "y");
    // Next leaf
    assert!(cursor.next_leaf());
    assert_eq!(cursor.current().kind, "b");
    // No more leaves
    assert!(!cursor.next_leaf());
}
