use ued::ast::parser::UnisonParser;
use ued::editor::state::EditorState;

fn make_editor_with_parser(source: &str) -> (EditorState, UnisonParser) {
    let mut parser = UnisonParser::new();
    let editor = EditorState::from_source(source, &mut parser).expect("failed to parse");
    (editor, parser)
}

#[test]
fn splice_replaces_current_node_text() {
    let (mut editor, mut parser) = make_editor_with_parser("x = 1\n");
    // Navigate to a leaf node
    while !editor.current_node().is_leaf() {
        editor.next_slot();
    }
    editor.enter_text_mode();
    editor.insert_char('9');
    editor.insert_char('9');
    let spliced = editor.splice_text_buffer(&mut parser);
    assert!(spliced, "splice should succeed");
    assert_ne!(editor.source(), "x = 1\n");
    assert!(editor.source().contains("99"), "source should contain '99'");
}
