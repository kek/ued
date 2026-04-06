use ued::ast::node::AstNode;
use ued::ast::parser::UnisonParser;

#[test]
fn parse_factorial() {
    let source = include_str!("../../fixtures/factorial.u");
    let mut parser = UnisonParser::new();
    let tree = parser.parse(source, None).expect("parse failed");
    let root = tree.root_node();
    assert!(!root.has_error(), "parse tree has errors");
    assert!(root.child_count() > 0, "root should have children");
}

#[test]
fn parse_ability() {
    let source = include_str!("../../fixtures/ability.u");
    let mut parser = UnisonParser::new();
    let tree = parser.parse(source, None).expect("parse failed");
    let root = tree.root_node();
    assert!(!root.has_error(), "parse tree has errors");
}

#[test]
fn parse_types() {
    let source = include_str!("../../fixtures/types.u");
    let mut parser = UnisonParser::new();
    let tree = parser.parse(source, None).expect("parse failed");
    let root = tree.root_node();
    assert!(!root.has_error(), "parse tree has errors");
}

#[test]
fn incremental_reparse() {
    // Test that incremental reparse produces valid trees.
    // Use two structurally identical source variants so tree reuse is clean.
    let source_v1 = "x = 1\n";
    let source_v2 = "y = 1\n";
    let mut parser = UnisonParser::new();
    let tree1 = parser.parse(source_v1, None).expect("parse v1 failed");
    assert!(!tree1.root_node().has_error(), "v1 parse has errors: {}", tree1.root_node().to_sexp());
    // Parse v2 with tree1 as old tree hint (incremental reparse)
    let tree2 = parser.parse(source_v2, Some(&tree1)).expect("parse v2 failed");
    let root = tree2.root_node();
    assert!(!root.has_error(), "incremental parse has errors: {}", root.to_sexp());
}

#[test]
fn root_node_kind() {
    // Discover the root node kind name for documentation
    let source = "x = 1\n";
    let mut parser = UnisonParser::new();
    let tree = parser.parse(source, None).expect("parse failed");
    let root = tree.root_node();
    println!("root node kind: {}", root.kind());
}

#[test]
fn parse_to_ast_factorial() {
    let source = include_str!("../../fixtures/factorial.u");
    let mut parser = UnisonParser::new();
    let ast = parser.parse_to_ast(source).expect("parse_to_ast failed");

    // Root should have children (the definitions)
    assert!(!ast.children.is_empty(), "AST root should have children");

    // Print tree for debugging during development
    fn print_ast(node: &AstNode, depth: usize) {
        let indent = "  ".repeat(depth);
        if node.is_leaf() {
            println!("{}{}: {:?}", indent, node.kind, node.text);
        } else {
            println!("{}{}", indent, node.kind);
        }
        for child in node.children() {
            print_ast(child, depth + 1);
        }
    }
    print_ast(&ast, 0);
}
