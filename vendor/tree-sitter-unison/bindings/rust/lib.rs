//! Unison grammar for the tree-sitter parsing library.
//! Patched bindings for tree-sitter 0.25+ (ABI version 15).

use tree_sitter_language::LanguageFn;

extern "C" {
    fn tree_sitter_unison() -> *const ();
}

// Safety: tree_sitter_unison is a valid tree-sitter grammar function

/// The tree-sitter [`LanguageFn`] for this grammar.
pub const LANGUAGE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_unison) };

/// The content of the [`node-types.json`] file for this grammar.
pub const NODE_TYPES: &str = include_str!("../../src/node-types.json");
