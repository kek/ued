use crossterm::event::{KeyCode, KeyModifiers};
use crate::editor::state::{EditorState, Mode};

pub enum NavResult {
    Handled,
    NotHandled,
}

pub fn handle_structural_key(
    editor: &mut EditorState,
    code: KeyCode,
    modifiers: KeyModifiers,
) -> NavResult {
    if editor.mode() != Mode::Structural {
        return NavResult::NotHandled;
    }
    match (code, modifiers) {
        (KeyCode::Up, KeyModifiers::NONE) => { editor.move_up(); NavResult::Handled }
        (KeyCode::Down, KeyModifiers::NONE) => { editor.move_down(); NavResult::Handled }
        (KeyCode::Left, KeyModifiers::NONE) => { editor.move_left(); NavResult::Handled }
        (KeyCode::Right, KeyModifiers::NONE) => { editor.move_right(); NavResult::Handled }
        (KeyCode::Tab, KeyModifiers::NONE) => { editor.next_slot(); NavResult::Handled }
        (KeyCode::BackTab, KeyModifiers::SHIFT) => { editor.prev_slot(); NavResult::Handled }
        _ => NavResult::NotHandled,
    }
}
