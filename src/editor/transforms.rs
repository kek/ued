/// Wrap source[start..end] in parentheses.
pub fn wrap_parens(source: &str, start: usize, end: usize) -> String {
    let mut result = String::with_capacity(source.len() + 2);
    result.push_str(&source[..start]);
    result.push('(');
    result.push_str(&source[start..end]);
    result.push(')');
    result.push_str(&source[end..]);
    result
}

/// Wrap in let binding. Original expr becomes body, bound to `name`.
pub fn wrap_let(source: &str, start: usize, end: usize, name: &str) -> String {
    let expr = &source[start..end];
    let replacement = format!("let {} = _\n  {}", name, expr);
    let mut result = String::with_capacity(source.len() + replacement.len());
    result.push_str(&source[..start]);
    result.push_str(&replacement);
    result.push_str(&source[end..]);
    result
}

/// Wrap in if/then/else.
pub fn wrap_if(source: &str, start: usize, end: usize) -> String {
    let expr = &source[start..end];
    let replacement = format!("if _ then\n  {}\nelse\n  _", expr);
    let mut result = String::with_capacity(source.len() + replacement.len());
    result.push_str(&source[..start]);
    result.push_str(&replacement);
    result.push_str(&source[end..]);
    result
}

/// Wrap in match expression.
pub fn wrap_match(source: &str, start: usize, end: usize) -> String {
    let expr = &source[start..end];
    let replacement = format!("match {} with\n  _ -> _", expr);
    let mut result = String::with_capacity(source.len() + replacement.len());
    result.push_str(&source[..start]);
    result.push_str(&replacement);
    result.push_str(&source[end..]);
    result
}

/// Wrap in lambda.
pub fn wrap_lambda(source: &str, start: usize, end: usize) -> String {
    let expr = &source[start..end];
    let replacement = format!("x -> {}", expr);
    let mut result = String::with_capacity(source.len() + replacement.len());
    result.push_str(&source[..start]);
    result.push_str(&replacement);
    result.push_str(&source[end..]);
    result
}

/// Wrap in handle/with block.
pub fn wrap_handler(source: &str, start: usize, end: usize) -> String {
    let expr = &source[start..end];
    let replacement = format!("handle {} with cases\n  {{ a }} -> a", expr);
    let mut result = String::with_capacity(source.len() + replacement.len());
    result.push_str(&source[..start]);
    result.push_str(&replacement);
    result.push_str(&source[end..]);
    result
}

/// Remove outer wrapping (first and last non-whitespace chars like parens).
pub fn unwrap_outer(source: &str, start: usize, end: usize) -> String {
    let inner = &source[start..end];
    let trimmed = inner.trim();
    if trimmed.len() < 2 { return source.to_string(); }
    let unwrapped = &trimmed[1..trimmed.len() - 1].trim();
    let mut result = String::with_capacity(source.len());
    result.push_str(&source[..start]);
    result.push_str(unwrapped);
    result.push_str(&source[end..]);
    result
}

/// Extract expression at [start..end] into a let binding with `name`.
pub fn extract_binding(source: &str, start: usize, end: usize, name: &str) -> String {
    let expr = &source[start..end];
    let line_start = source[..start].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let indent: String = source[line_start..start].chars().take_while(|c| c.is_whitespace()).collect();
    let binding = format!("{}let {} = {}\n", indent, name, expr);
    let mut result = String::with_capacity(source.len() + binding.len());
    result.push_str(&source[..line_start]);
    result.push_str(&binding);
    result.push_str(&source[line_start..start]);
    result.push_str(name);
    result.push_str(&source[end..]);
    result
}

/// Swap two sibling spans. span_a must come before span_b.
pub fn swap_spans(source: &str, span_a: (usize, usize), span_b: (usize, usize)) -> String {
    assert!(span_a.1 <= span_b.0, "spans must not overlap and a must come first");
    let text_a = &source[span_a.0..span_a.1];
    let text_b = &source[span_b.0..span_b.1];
    let mut result = String::with_capacity(source.len());
    result.push_str(&source[..span_a.0]);
    result.push_str(text_b);
    result.push_str(&source[span_a.1..span_b.0]);
    result.push_str(text_a);
    result.push_str(&source[span_b.1..]);
    result
}
