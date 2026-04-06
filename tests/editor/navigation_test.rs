use ued::ast::parser::UnisonParser;
use ued::editor::state::{EditorState, Mode};

fn make_editor(source: &str) -> EditorState {
    let mut parser = UnisonParser::new();
    EditorState::from_source(source, &mut parser).expect("failed to parse")
}

#[test]
fn editor_starts_in_structural_mode() {
    let editor = make_editor("x = 1\n");
    assert_eq!(editor.mode(), Mode::Structural);
}

#[test]
fn editor_starts_at_root() {
    let editor = make_editor("x = 1\n");
    assert_eq!(editor.breadcrumb_kinds()[0], editor.current_node().kind);
}

#[test]
fn navigate_down() {
    let mut editor = make_editor("x = 1\n");
    assert!(editor.move_down());
    assert!(editor.breadcrumb_kinds().len() > 1);
}

#[test]
fn navigate_up_down_roundtrip() {
    let mut editor = make_editor("x = 1\n");
    let root_kind = editor.current_node().kind.clone();
    editor.move_down();
    editor.move_up();
    assert_eq!(editor.current_node().kind, root_kind);
}

#[test]
fn navigate_siblings() {
    let source = include_str!("../../fixtures/factorial.u");
    let mut editor = make_editor(source);
    editor.move_down(); // first top-level definition
    let first_kind = editor.current_node().kind.clone();
    if editor.move_right() {
        editor.move_left();
        assert_eq!(editor.current_node().kind, first_kind);
    }
}

#[test]
fn tab_navigates_to_next_leaf() {
    let mut editor = make_editor("x = 1\n");
    assert!(editor.next_slot());
    assert!(editor.current_node().is_leaf());
}
