//! Exercise the packaged grammars through the Wasm compose export.
mod host;

use host::bindings::*;

fn block(language: &str, source: &str) -> CodeBlock {
    CodeBlock {
        language: language.into(),
        source: source.into(),
        format: None,
    }
}

#[test]
fn compose_preserves_utf8_ranges_and_batch_order() {
    let (mut store, plugin) = host::load();
    let source = "title = \"café #1\"\nenabled = true\n";
    let mut operation = Operation {
        request_id: "ab".repeat(32),
        settings: Some(vec![Node::Object(vec![])]),
        resources: None,
        input: Input::Compose(block("toml", source)),
    };
    let reply = plugin
        .call_compose_code_block(&mut store, &operation)
        .expect("compose-code-block trapped")
        .expect("compose TOML");
    assert!(reply.used_resources.is_empty());
    let Output::CodeBlock(Presentation::StyledText(spans)) = reply.output else {
        panic!("expected styled TOML");
    };
    let tokens = spans.iter().map(|span| {
        let text = &source[span.start as usize..span.end as usize];
        (text, span.class.as_str())
    });
    assert_eq!(
        tokens.collect::<Vec<_>>(),
        [
            ("title", "hl-attribute"),
            ("=", "hl-operator"),
            ("\"café #1\"", "hl-string"),
            ("enabled", "hl-attribute"),
            ("=", "hl-operator"),
            ("true", "hl-constant"),
        ]
    );

    operation.request_id = "cd".repeat(32);
    operation.input = Input::Batch(vec![
        block("txt", "fn"),
        block("no-such-language", "fn"),
        block("rs", "fn"),
    ]);
    let reply = plugin
        .call_compose_code_block(&mut store, &operation)
        .expect("compose-code-block trapped")
        .expect("compose mixed batch");
    let Output::Batch(items) = reply.output else {
        panic!("expected batch output");
    };
    let [
        Presentation::StyledText(plain),
        Presentation::Unhandled,
        Presentation::StyledText(rust),
    ] = items.as_slice()
    else {
        panic!("expected plain text, fallback and Rust in order, got {items:?}");
    };
    assert!(plain.is_empty());
    let [keyword] = rust.as_slice() else {
        panic!("expected one Rust keyword, got {rust:?}");
    };
    assert_eq!(
        (keyword.start, keyword.end, keyword.class.as_str()),
        (0, 2, "hl-keyword")
    );
}
