use ued::command::CommandRegistry;

#[test]
fn registry_has_builtin_commands() {
    let registry = CommandRegistry::new_with_builtins();
    assert!(!registry.all().is_empty());
}

#[test]
fn fuzzy_find_commands() {
    let registry = CommandRegistry::new_with_builtins();
    let results = registry.search("nav par");
    assert!(results.iter().any(|c| c.name.contains("parent")));
}

#[test]
fn fuzzy_find_no_match() {
    let registry = CommandRegistry::new_with_builtins();
    let results = registry.search("zzzznotacommand");
    assert!(results.is_empty());
}
