use ued::ast::parser::UnisonParser;
use ued::editor::state::{EditorState, Mode};

fn make_editor(source: &str) -> EditorState {
    let mut parser = UnisonParser::new();
    EditorState::from_source(source, &mut parser).expect("failed to parse")
}

#[test]
fn enter_text_mode() {
    let mut editor = make_editor("x = 1\n");
    editor.enter_text_mode();
    assert_eq!(editor.mode(), Mode::TextInput);
}

#[test]
fn exit_text_mode_with_escape() {
    let mut editor = make_editor("x = 1\n");
    editor.enter_text_mode();
    editor.exit_text_mode();
    assert_eq!(editor.mode(), Mode::Structural);
}

#[test]
fn typing_appends_to_buffer() {
    let mut editor = make_editor("x = 1\n");
    editor.enter_text_mode();
    editor.insert_char('h');
    editor.insert_char('i');
    assert_eq!(editor.text_buffer(), "hi");
}

#[test]
fn backspace_removes_last_char() {
    let mut editor = make_editor("x = 1\n");
    editor.enter_text_mode();
    editor.insert_char('a');
    editor.insert_char('b');
    editor.backspace();
    assert_eq!(editor.text_buffer(), "a");
}

#[test]
fn backspace_on_empty_buffer_exits_text_mode() {
    let mut editor = make_editor("x = 1\n");
    editor.enter_text_mode();
    editor.backspace();
    assert_eq!(editor.mode(), Mode::Structural);
}

#[test]
fn text_buffer_cleared_on_exit() {
    let mut editor = make_editor("x = 1\n");
    editor.enter_text_mode();
    editor.insert_char('x');
    editor.exit_text_mode();
    assert_eq!(editor.text_buffer(), "");
}
