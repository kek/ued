use crossterm::event::{KeyCode, KeyModifiers};
use crate::ast::parser::UnisonParser;
use crate::editor::state::{EditorState, Mode};

pub enum TextResult {
    Handled,
    NotHandled,
}

pub fn handle_text_key(
    editor: &mut EditorState,
    code: KeyCode,
    _modifiers: KeyModifiers,
    parser: &mut UnisonParser,
) -> TextResult {
    if editor.mode() != Mode::TextInput {
        return TextResult::NotHandled;
    }
    match code {
        KeyCode::Esc => { editor.exit_text_mode(); TextResult::Handled }
        KeyCode::Backspace => { editor.backspace(); TextResult::Handled }
        KeyCode::Char(ch) => {
            editor.insert_char(ch);
            editor.try_snap(parser);  // Task 9: snap detection
            TextResult::Handled
        }
        _ => TextResult::NotHandled,
    }
}
