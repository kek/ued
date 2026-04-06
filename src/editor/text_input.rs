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
        KeyCode::Esc => {
            editor.exit_text_mode();
            TextResult::Handled
        }
        KeyCode::Backspace => {
            editor.backspace();
            TextResult::Handled
        }
        KeyCode::Enter => {
            // Commit: try to snap the text buffer into the AST
            if !editor.text_buffer().is_empty() {
                editor.try_snap(parser);
            }
            TextResult::Handled
        }
        KeyCode::Char(ch) => {
            editor.insert_char(ch);
            TextResult::Handled
        }
        _ => TextResult::NotHandled,
    }
}
