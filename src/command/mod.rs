pub mod builtin;

#[derive(Debug, Clone)]
pub struct Command {
    pub name: String,
    pub description: String,
    pub action: CommandAction,
}

#[derive(Debug, Clone)]
pub enum CommandAction {
    NavigateUp, NavigateDown, NavigateLeft, NavigateRight,
    NextSlot, PrevSlot, EnterTextMode, Save, Quit,
    UcmAdd, UcmUpdate,
    WrapParens,
    WrapLet,
    WrapIf,
    WrapMatch,
    WrapLambda,
    WrapHandler,
    Unwrap,
    ExtractBinding,
    SwapRight,
    SwapLeft,
    RunExtension(String),
    ReloadExtensions,
}

pub struct CommandRegistry {
    commands: Vec<Command>,
}

impl CommandRegistry {
    pub fn new() -> Self { Self { commands: Vec::new() } }

    pub fn new_with_builtins() -> Self {
        let mut registry = Self::new();
        builtin::register(&mut registry);
        registry
    }

    pub fn register(&mut self, command: Command) { self.commands.push(command); }
    pub fn all(&self) -> &[Command] { &self.commands }

    pub fn search(&self, query: &str) -> Vec<&Command> {
        if query.is_empty() { return self.commands.iter().collect(); }
        let query_lower = query.to_lowercase();
        let query_words: Vec<&str> = query_lower.split_whitespace().collect();
        let mut scored: Vec<(&Command, i32)> = self.commands.iter().filter_map(|cmd| {
            let name_lower = cmd.name.to_lowercase();
            let desc_lower = cmd.description.to_lowercase();
            let haystack = format!("{} {}", name_lower, desc_lower);
            if !query_words.iter().all(|w| haystack.contains(w)) { return None; }
            let mut score = 0i32;
            for word in &query_words {
                if name_lower.contains(word) { score += 10; }
                if name_lower.starts_with(word) { score += 5; }
            }
            Some((cmd, score))
        }).collect();
        scored.sort_by(|a, b| b.1.cmp(&a.1));
        scored.into_iter().map(|(cmd, _)| cmd).collect()
    }
}
