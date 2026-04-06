use ued::ast::parser::UnisonParser;
use ued::editor::state::{EditorState, Mode};

fn make_editor_with_parser(source: &str) -> (EditorState, UnisonParser) {
    let mut parser = UnisonParser::new();
    let editor = EditorState::from_source(source, &mut parser).expect("failed to parse");
    (editor, parser)
}

#[test]
fn snap_detects_valid_expression() {
    let (mut editor, mut parser) = make_editor_with_parser("x = 1\n");
    editor.enter_text_mode();
    editor.insert_char('4');
    editor.insert_char('2');
    let snapped = editor.try_snap(&mut parser);
    assert!(snapped, "should snap on valid expression '42'");
    assert_eq!(editor.mode(), Mode::Structural);
}

#[test]
fn no_snap_on_incomplete_input() {
    let (mut editor, mut parser) = make_editor_with_parser("x = 1\n");
    editor.enter_text_mode();
    editor.insert_char('i');
    editor.insert_char('f');
    let snapped = editor.try_snap(&mut parser);
    assert!(!snapped, "'if' alone should not snap");
    assert_eq!(editor.mode(), Mode::TextInput);
}
