use ratatui::prelude::*;
use ratatui::text::{Line, Span as TuiSpan};
use crate::ast::node::{AstNode, NodeId};

fn keyword_style() -> Style {
    Style::default().fg(Color::Rgb(192, 132, 252))
}

fn identifier_style() -> Style {
    Style::default().fg(Color::Rgb(226, 232, 240))
}

fn type_style() -> Style {
    Style::default().fg(Color::Rgb(34, 211, 238))
}

fn literal_style() -> Style {
    Style::default().fg(Color::Rgb(251, 191, 36))
}

fn operator_style() -> Style {
    Style::default().fg(Color::Rgb(148, 163, 184))
}

fn selected_bg() -> Style {
    Style::default().bg(Color::Rgb(55, 48, 120))
}

fn style_for_kind(kind: &str) -> Style {
    // Keywords
    if kind.contains("cases")
        || kind.starts_with("kw_")
        || kind.contains("match")
        || kind.contains("if")
        || kind.contains("let")
        || kind.contains("handle")
        || kind.contains("where")
        || kind == "type"
        || kind.contains("ability")
        || kind.contains("structural")
        || kind.contains("unique")
        || kind.contains("forall")
    {
        return keyword_style();
    }

    // Types
    if kind == "term_type" || kind == "type_signature" || kind == "type_declaration" {
        return type_style();
    }

    // Literals
    if kind == "nat"
        || kind == "int"
        || kind == "float"
        || kind == "text_literal"
        || kind == "char_literal"
        || kind == "boolean"
    {
        return literal_style();
    }

    // Operators
    if kind == "operator"
        || kind == "arrow_symbol"
        || kind == "type_signature_colon"
        || kind == "kw_equals"
    {
        return operator_style();
    }

    // Identifiers
    if kind == "regular_identifier" || kind == "var_or_nullary_ctor" {
        return identifier_style();
    }

    // Default
    identifier_style()
}

/// Collect all leaf nodes whose span includes `row`, returning (node, start_col, end_col).
/// For multi-line leaves, start_col/end_col are clipped to the row's bounds.
fn collect_leaves_on_row<'a>(
    node: &'a AstNode,
    row: usize,
    result: &mut Vec<(&'a AstNode, usize, usize)>,
) {
    if node.span.start_row > row || node.span.end_row < row {
        return;
    }

    if node.is_leaf() {
        let start_col = if node.span.start_row == row {
            node.span.start_col
        } else {
            0
        };
        let end_col = if node.span.end_row == row {
            node.span.end_col
        } else {
            usize::MAX // will be clamped to line length later
        };
        result.push((node, start_col, end_col));
        return;
    }

    for child in node.children() {
        collect_leaves_on_row(child, row, result);
    }
}

/// Check whether `target_id` is `selected_id` or a descendant of the node with `selected_id`.
fn is_selected_or_descendant(root: &AstNode, selected_id: NodeId, target_id: NodeId) -> bool {
    // Find the selected node in the tree, then check if target_id is within its subtree.
    find_and_check(root, selected_id, target_id)
}

/// Returns Some(true/false) when the selected node is found:
///   Some(true)  = target_id is in the selected subtree
///   Some(false) = selected node found but target_id is not in it
/// Returns None if selected_id has not been found yet in this subtree.
fn find_and_check(node: &AstNode, selected_id: NodeId, target_id: NodeId) -> bool {
    if node.id == selected_id {
        // Check if target_id is this node or any descendant
        return contains_id(node, target_id);
    }
    for child in node.children() {
        if find_and_check(child, selected_id, target_id) {
            return true;
        }
    }
    false
}

/// Returns true if `node` or any of its descendants has the given id.
fn contains_id(node: &AstNode, id: NodeId) -> bool {
    if node.id == id {
        return true;
    }
    node.children().any(|child| contains_id(child, id))
}

pub fn render_ast_to_lines(source: &str, ast: &AstNode, selected_id: NodeId) -> Vec<Line<'static>> {
    let source_lines: Vec<&str> = source.lines().collect();
    let mut output: Vec<Line<'static>> = Vec::with_capacity(source_lines.len());

    for (row, line_text) in source_lines.iter().enumerate() {
        let mut leaves: Vec<(&AstNode, usize, usize)> = Vec::new();
        collect_leaves_on_row(ast, row, &mut leaves);

        // Sort by start column
        leaves.sort_by_key(|&(_, start_col, _)| start_col);

        // Clamp end_col to line length
        let line_len = line_text.chars().count();
        let leaves: Vec<(&AstNode, usize, usize)> = leaves
            .into_iter()
            .map(|(n, s, e)| (n, s, e.min(line_len)))
            .collect();

        if leaves.is_empty() {
            // Render the whole line as default
            output.push(Line::from(vec![TuiSpan::styled(
                line_text.to_string(),
                identifier_style(),
            )]));
            continue;
        }

        let mut spans: Vec<TuiSpan<'static>> = Vec::new();
        let mut col: usize = 0;

        for (node, start_col, end_col) in &leaves {
            let start = *start_col;
            let end = *end_col;

            // Gap before this leaf
            if col < start {
                let gap_text = chars_slice(line_text, col, start);
                if !gap_text.is_empty() {
                    spans.push(TuiSpan::styled(gap_text, operator_style()));
                }
            }

            if start >= end {
                col = col.max(end);
                continue;
            }

            let leaf_text = chars_slice(line_text, start, end);
            if !leaf_text.is_empty() {
                let base_style = style_for_kind(&node.kind);
                let style = if is_selected_or_descendant(ast, selected_id, node.id) {
                    base_style.patch(selected_bg())
                } else {
                    base_style
                };
                spans.push(TuiSpan::styled(leaf_text, style));
            }

            col = col.max(end);
        }

        // Trailing text after last leaf
        if col < line_len {
            let tail = chars_slice(line_text, col, line_len);
            if !tail.is_empty() {
                spans.push(TuiSpan::styled(tail, identifier_style()));
            }
        }

        output.push(Line::from(spans));
    }

    output
}

/// Slice a string by char indices [start, end).
fn chars_slice(s: &str, start: usize, end: usize) -> String {
    s.chars().skip(start).take(end.saturating_sub(start)).collect()
}
