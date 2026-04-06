use super::{Command, CommandAction, CommandRegistry};

pub fn register(registry: &mut CommandRegistry) {
    let commands = vec![
        Command {
            name: "Navigate to parent".to_string(),
            description: "Move cursor to the parent node".to_string(),
            action: CommandAction::NavigateUp,
        },
        Command {
            name: "Navigate to first child".to_string(),
            description: "Move cursor to the first child node".to_string(),
            action: CommandAction::NavigateDown,
        },
        Command {
            name: "Navigate to previous sibling".to_string(),
            description: "Move cursor to the previous sibling node".to_string(),
            action: CommandAction::NavigateLeft,
        },
        Command {
            name: "Navigate to next sibling".to_string(),
            description: "Move cursor to the next sibling node".to_string(),
            action: CommandAction::NavigateRight,
        },
        Command {
            name: "Next slot".to_string(),
            description: "Move cursor to the next leaf slot".to_string(),
            action: CommandAction::NextSlot,
        },
        Command {
            name: "Previous slot".to_string(),
            description: "Move cursor to the previous leaf slot".to_string(),
            action: CommandAction::PrevSlot,
        },
        Command {
            name: "Enter text mode".to_string(),
            description: "Enter text editing mode for current node".to_string(),
            action: CommandAction::EnterTextMode,
        },
        Command {
            name: "Save file".to_string(),
            description: "Save the current file to disk".to_string(),
            action: CommandAction::Save,
        },
        Command {
            name: "Quit".to_string(),
            description: "Quit the editor".to_string(),
            action: CommandAction::Quit,
        },
        Command {
            name: "UCM: add to codebase".to_string(),
            description: "Add current definition to the Unison codebase".to_string(),
            action: CommandAction::UcmAdd,
        },
        Command {
            name: "UCM: update in codebase".to_string(),
            description: "Update current definition in the Unison codebase".to_string(),
            action: CommandAction::UcmUpdate,
        },
    ];
    for cmd in commands {
        registry.register(cmd);
    }
}
