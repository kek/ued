use crate::ast::node::{AstNode, NodeId, Span};
use std::sync::atomic::{AtomicUsize, Ordering};
use tree_sitter::{Language, Node, Parser, Tree};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

fn next_node_id() -> NodeId {
    NodeId(NEXT_ID.fetch_add(1, Ordering::Relaxed))
}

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

    /// Parse source and convert to our AST representation.
    /// Only includes named nodes (skips anonymous punctuation).
    pub fn parse_to_ast(&mut self, source: &str) -> Option<AstNode> {
        let tree = self.parse(source, None)?;
        Some(Self::ts_node_to_ast(tree.root_node(), source))
    }

    fn ts_node_to_ast(node: Node, source: &str) -> AstNode {
        let children: Vec<AstNode> = (0..node.named_child_count())
            .filter_map(|i| node.named_child(i))
            .map(|child| Self::ts_node_to_ast(child, source))
            .collect();

        AstNode {
            id: next_node_id(),
            kind: node.kind().to_string(),
            span: Span {
                start_byte: node.start_byte(),
                end_byte: node.end_byte(),
                start_row: node.start_position().row,
                start_col: node.start_position().column,
                end_row: node.end_position().row,
                end_col: node.end_position().column,
            },
            text: source[node.start_byte()..node.end_byte()].to_string(),
            children,
            is_named: node.is_named(),
        }
    }
}
