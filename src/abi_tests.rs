//! Exercise typed operations and compare serialized replies for determinism.

use satz_wit::bindings::{CodeBlock, Input, Operation, Output, Presentation, Reply, Span};
use serde_json::{Value, json};

use crate::Highlighter;

/// One code block through the `compose` input variant.
fn compose(language: &str, source: &str) -> Operation {
    operation(Input::Compose(CodeBlock {
        language: language.into(),
        source: source.into(),
        format: None,
    }))
}

/// Several code blocks through the `batch` input variant.
fn batch(items: Vec<(&str, &str)>) -> Operation {
    operation(Input::Batch(
        items
            .into_iter()
            .map(|(language, source)| CodeBlock {
                language: language.into(),
                source: source.into(),
                format: None,
            })
            .collect(),
    ))
}

fn operation(input: Input) -> Operation {
    Operation {
        request_id: "ab".repeat(32),
        resources: None,
        settings: Some(satz_wit::metadata::encode(json!({})).expect("encode should succeed")),
        input,
    }
}

/// The generated records have no `PartialEq`, so equality is checked on the
/// JSON they serialize to.
fn json<T: serde::Serialize>(value: &T) -> Value {
    serde_json::to_value(value).expect("serialize JSON")
}

/// The presentation of one code block, or a panic naming what came back.
fn presentation(call: Operation) -> Presentation {
    let Reply { output, .. } = Highlighter::execute(call).expect("a reply");
    match output {
        Output::CodeBlock(presentation) => presentation,
        other => panic!("expected a code block, got {other:?}"),
    }
}

/// The styled spans of one code block.
fn styled(call: Operation) -> Vec<Span> {
    match presentation(call) {
        Presentation::StyledText(spans) => spans,
        other => panic!("expected styled text, got {other:?}"),
    }
}

#[test]
fn a_known_language_returns_styled_spans() {
    assert_eq!(
        json(&styled(compose("rust", "fn"))),
        json(&[Span {
            start: 0,
            end: 2,
            class: "hl-keyword".into(),
        }])
    );
}

#[test]
fn an_unsupported_language_is_unhandled_not_an_error() {
    // The host renders the source as plain text, so an unknown language is an
    // answer rather than a failure.
    for language in ["no-such-language", ""] {
        assert!(
            matches!(
                presentation(compose(language, "x")),
                Presentation::Unhandled
            ),
            "{language}"
        );
    }
}

/// Batching changes the framing, not the answer: each item's presentation is
/// the one the same item would get on its own, in the order it was sent.
#[test]
fn a_batch_returns_one_presentation_per_item_in_order() {
    let items = vec![
        ("rust", "fn x() {}\n"),
        ("py", "x = 1"),
        ("no-such-language", "x"),
        ("", ""),
    ];
    let Reply { output, .. } =
        Highlighter::execute(batch(items.clone())).expect("execute should succeed");
    let Output::Batch(presentations) = output else {
        panic!("expected a batch")
    };
    assert_eq!(presentations.len(), items.len());
    for ((language, source), got) in items.iter().zip(&presentations) {
        let alone = presentation(compose(language, source));
        assert_eq!(json(got), json(&alone), "{language} {source}");
    }
}

#[test]
fn an_empty_batch_returns_an_empty_list() {
    let Reply { output, .. } = Highlighter::execute(batch(vec![])).expect("execute should succeed");
    assert!(matches!(output, Output::Batch(items) if items.is_empty()));
}

#[test]
fn non_code_block_input_is_rejected() {
    let call = operation(Input::Transform(satz_wit::bindings::Document {
        path: "page.md".into(),
        text: String::new(),
    }));
    let error = Highlighter::execute(call).expect_err("invalid input must be rejected");
    assert!(
        error.to_string().contains("code block or batch required"),
        "got: {error}"
    );
}

#[test]
fn settings_must_be_an_object() {
    let mut call = compose("rust", "fn x() {}");
    call.settings = Some(satz_wit::metadata::encode(json!([])).expect("encode should succeed"));
    assert!(Highlighter::execute(call).is_err());
}

/// Ruling dd0eed5f: the plugin's own tests prove run-twice determinism, because
/// the host no longer re-runs a fence to confirm it.
#[test]
fn the_same_call_twice_returns_identical_replies() {
    let first = Highlighter::execute(compose("rust", "fn x() {}")).expect("execute should succeed");
    let second =
        Highlighter::execute(compose("rust", "fn x() {}")).expect("execute should succeed");
    assert_eq!(json(&first.output), json(&second.output));
    assert_eq!(first.used_resources, second.used_resources);
}
