use ued::ast::parser::UnisonParser;
use ued::editor::state::EditorState;
use ued::editor::transforms;

fn make_editor(source: &str) -> (EditorState, UnisonParser) {
    let mut parser = UnisonParser::new();
    let editor = EditorState::from_source(source, &mut parser).expect("failed to parse");
    (editor, parser)
}

#[test]
fn wrap_in_parens() {
    let (mut editor, _) = make_editor("x = 1 + 2\n");
    while !editor.current_node().is_leaf() { editor.next_slot(); }
    let node = editor.current_node();
    let result = transforms::wrap_parens(editor.source(), node.span.start_byte, node.span.end_byte);
    assert!(result.contains("("));
    assert!(result.contains(")"));
}

#[test]
fn wrap_in_let() {
    let source = "f x = x + 1\n";
    let (mut editor, _) = make_editor(source);
    while !editor.current_node().is_leaf() { editor.next_slot(); }
    let node = editor.current_node();
    let result = transforms::wrap_let(source, node.span.start_byte, node.span.end_byte, "temp");
    assert!(result.contains("let"));
    assert!(result.contains("temp"));
}

#[test]
fn unwrap_parens() {
    let source = "x = (42)\n";
    let result = transforms::unwrap_outer(source, 4, 8); // "(42)" is at bytes 4-8
    assert!(result.contains("42"));
}

#[test]
fn apply_transform_reparses() {
    let (mut editor, mut parser) = make_editor("x = 1\n");
    while !editor.current_node().is_leaf() { editor.next_slot(); }
    let start = editor.current_node().span.start_byte;
    let end = editor.current_node().span.end_byte;
    let success = editor.apply_transform(start, end, "42", &mut parser);
    assert!(success);
    assert!(editor.source().contains("42"));
}

#[test]
fn swap_spans_basic() {
    let result = transforms::swap_spans("abXXcdYYef", (2, 4), (6, 8));
    assert_eq!(result, "abYYcdXXef");
}
