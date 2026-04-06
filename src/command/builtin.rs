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
        Command {
            name: "Wrap in parentheses".to_string(),
            description: "Wrap the current node in parentheses".to_string(),
            action: CommandAction::WrapParens,
        },
        Command {
            name: "Wrap in let binding".to_string(),
            description: "Wrap the current node in a let binding".to_string(),
            action: CommandAction::WrapLet,
        },
        Command {
            name: "Wrap in if/then/else".to_string(),
            description: "Wrap the current node in an if/then/else expression".to_string(),
            action: CommandAction::WrapIf,
        },
        Command {
            name: "Wrap in match".to_string(),
            description: "Wrap the current node in a match expression".to_string(),
            action: CommandAction::WrapMatch,
        },
        Command {
            name: "Wrap in lambda".to_string(),
            description: "Wrap the current node in a lambda expression".to_string(),
            action: CommandAction::WrapLambda,
        },
        Command {
            name: "Wrap in handler".to_string(),
            description: "Wrap the current node in a handle/with block".to_string(),
            action: CommandAction::WrapHandler,
        },
        Command {
            name: "Unwrap".to_string(),
            description: "Remove outer wrapping from the current node".to_string(),
            action: CommandAction::Unwrap,
        },
        Command {
            name: "Extract to binding".to_string(),
            description: "Extract the current expression into a let binding".to_string(),
            action: CommandAction::ExtractBinding,
        },
        Command {
            name: "Swap with next sibling".to_string(),
            description: "Swap the current node with its next sibling".to_string(),
            action: CommandAction::SwapRight,
        },
        Command {
            name: "Swap with previous sibling".to_string(),
            description: "Swap the current node with its previous sibling".to_string(),
            action: CommandAction::SwapLeft,
        },
        Command {
            name: "Reload extensions".to_string(),
            description: "Re-discover Unison extensions from ued.extensions namespace".to_string(),
            action: CommandAction::ReloadExtensions,
        },
    ];
    for cmd in commands {
        registry.register(cmd);
    }
}
