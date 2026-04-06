use tree_sitter::{Language, Parser, Tree};

pub struct UnisonParser {
    parser: Parser,
}

impl UnisonParser {
    pub fn new() -> Self {
        let mut parser = Parser::new();
        let language = Language::new(tree_sitter_unison::LANGUAGE);
        parser
            .set_language(&language)
            .expect("failed to set tree-sitter-unison language");
        Self { parser }
    }

    pub fn parse(&mut self, source: &str, old_tree: Option<&Tree>) -> Option<Tree> {
        self.parser.parse(source, old_tree)
    }
}
