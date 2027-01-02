//! Map Syntect's innermost scope to a guest-defined class for each styled range.

use serde::Serialize;
use syntect::parsing::{ScopeStack, ScopeStackOp};
use syntect::util::LinesWithEndings;

#[derive(Debug, PartialEq, Eq, Serialize)]
pub(super) struct Span {
    pub(super) start: u32,
    pub(super) end: u32,
    pub(super) class: &'static str,
}

/// Each operation changes the scope starting at its byte offset in the line.
/// A bad offset, parse failure or scope error leaves the entire code block unhandled.
pub(super) fn highlight<E>(
    source: &str,
    mut parse: impl FnMut(&str) -> Result<Vec<(usize, ScopeStackOp)>, E>,
) -> Option<Vec<Span>> {
    let mut stack = ScopeStack::new();
    let mut spans = Vec::new();
    let mut base = 0;
    for line in LinesWithEndings::from(source) {
        let mut at = 0;
        for (index, op) in parse(line).ok()? {
            line.get(at..index)?;
            emit(&mut spans, &stack, base + at..base + index)?;
            stack.apply(&op).ok()?;
            at = index;
        }
        emit(&mut spans, &stack, base + at..base + line.len())?;
        base += line.len();
    }
    Some(spans)
}

fn emit(spans: &mut Vec<Span>, stack: &ScopeStack, range: std::ops::Range<usize>) -> Option<()> {
    if range.is_empty() {
        return Some(());
    }
    let Some(class) = stack
        .as_slice()
        .last()
        .and_then(|scope| class_for(&scope.build_string()))
    else {
        return Some(());
    };
    let start = u32::try_from(range.start).ok()?;
    let end = u32::try_from(range.end).ok()?;
    if let Some(last) = spans.last_mut()
        && last.end == start
        && last.class == class
    {
        last.end = end;
    } else {
        spans.push(Span { start, end, class });
    }
    Some(())
}

/// Scope roots identify the category. Refinements distinguish e.g. Rust's
/// `storage.type.function` keyword from an `entity.name.function` name.
fn class_for(scope: &str) -> Option<&'static str> {
    let scope = scope.to_ascii_lowercase();
    let root = scope.split('.').next()?;
    // Include the leading dot to match atom prefixes such as `.function-call`.
    let rest = &scope[root.len()..];
    Some(match root {
        "punctuation" | "meta" => "hl-punctuation",
        "comment" => "hl-comment",
        "string" => "hl-string",
        "constant" if rest.contains(".numeric") || rest.contains(".number") => "hl-number",
        "constant" => "hl-constant",
        "keyword" if rest.contains(".operator") => "hl-operator",
        "keyword" | "storage" => "hl-keyword",
        "entity" if rest.contains(".name.function") => "hl-function",
        "entity" if rest.contains(".name.type") || rest.contains(".name.class") => "hl-type",
        "entity" if rest.contains(".name.tag") => "hl-tag",
        "entity" if rest.contains(".other.attribute-name") => "hl-attribute",
        "entity" | "variable" => "hl-variable",
        "support" if rest.contains(".function") => "hl-function",
        "support" if rest.contains(".type") || rest.contains(".class") => "hl-type",
        "support" if rest.contains(".constant") => "hl-constant",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use syntect::parsing::Scope;

    #[test]
    fn only_touching_runs_of_the_same_class_merge() {
        let scope = Scope::new("comment.line").expect("construct value");
        let spans = highlight("αβ γ", |_| {
            Ok::<_, ()>(vec![
                (0, ScopeStackOp::Push(scope)),
                (2, ScopeStackOp::Noop),
                (4, ScopeStackOp::Pop(1)),
                (5, ScopeStackOp::Push(scope)),
            ])
        })
        .expect("highlight should succeed");
        assert_eq!(
            spans,
            [
                Span {
                    start: 0,
                    end: 4,
                    class: "hl-comment"
                },
                Span {
                    start: 5,
                    end: 7,
                    class: "hl-comment"
                },
            ]
        );
    }

    #[test]
    fn parse_errors_and_invalid_offsets_leave_the_code_block_unhandled() {
        assert_eq!(
            highlight("x\ny", |_| Err::<Vec<_>, _>("missing context")),
            None
        );
        for at in [1, 3] {
            assert_eq!(
                highlight("α", |_| Ok::<_, ()>(vec![(at, ScopeStackOp::Noop)])),
                None
            );
        }
    }

    #[test]
    fn scope_atoms_select_the_class() {
        for (scope, class) in [
            ("keyword.operator.rust", "hl-operator"),
            ("storage.type.function.rust", "hl-keyword"),
            ("constant.numeric.integer.decimal.rust", "hl-number"),
            ("entity.name.function.rust", "hl-function"),
            ("support.type.rust", "hl-type"),
            ("punctuation.section.block.begin.rust", "hl-punctuation"),
            ("string.quoted.double", "hl-string"),
            ("constant.language", "hl-constant"),
            ("entity.name.tag.html", "hl-tag"),
            ("entity.other.attribute-name.html", "hl-attribute"),
            ("variable.other", "hl-variable"),
            ("entity.name.class", "hl-type"),
            ("support.function", "hl-function"),
            ("support.function-call", "hl-function"),
            ("support.constant", "hl-constant"),
        ] {
            assert_eq!(class_for(scope), Some(class), "{scope}");
        }
        assert_eq!(class_for("source.rust"), None);
    }
}
