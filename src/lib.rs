//! Syntax highlighter guest for the compose stage's code block address.
//!
//! Each result is styled text or an explicit indication that the host should
//! render the source as plain text. The guest owns the mapping from syntax
//! scopes to CSS classes. The host escapes and renders the original source.

use syntect::parsing::{ParseState, SyntaxSet};

pub mod spans;

satz_wit::embed_manifest!();
#[cfg(test)]
const OP: &str = "highlight";

/// The generated WIT export dispatches to this typed operation.
struct Highlighter;

impl Highlighter {
    fn execute(
        call: satz_wit::bindings::Operation,
    ) -> Result<satz_wit::bindings::Reply, satz_wit::PluginError> {
        use satz_wit::bindings::{CodeBlock, Input, Output, Presentation, Reply, Span};
        let _: std::collections::BTreeMap<String, serde::de::IgnoredAny> =
            satz_wit::settings(call.settings)?;
        let set = syntaxes();
        let decorate = |item: CodeBlock| match highlight_spans(&set, &item.language, &item.source) {
            Some(spans) => Presentation::StyledText(
                spans
                    .into_iter()
                    .map(|s| Span {
                        start: s.start,
                        end: s.end,
                        class: s.class.into(),
                    })
                    .collect(),
            ),
            None => Presentation::Unhandled,
        };
        Ok(Reply::new(match call.input {
            Input::Compose(item) => Output::CodeBlock(decorate(item)),
            Input::Batch(items) => Output::Batch(items.into_iter().map(decorate).collect()),
            _ => return Err("code block or batch required".into()),
        }))
    }
}
satz_wit::exports!(Highlighter);

#[cfg(test)]
mod abi_tests;

/// Syntect's newline-aware grammars plus our TOML grammar.
pub fn syntaxes() -> SyntaxSet {
    syntect::dumps::from_uncompressed_data(include_bytes!(concat!(
        env!("OUT_DIR"),
        "/syntaxes.packdump"
    )))
    .expect("syntax set produced by this package")
}

/// Highlights one code block against an already-loaded set.
fn highlight_spans(set: &SyntaxSet, language: &str, source: &str) -> Option<Vec<spans::Span>> {
    (!language.is_empty())
        .then(|| set.find_syntax_by_token(language))
        .flatten()
        .and_then(|syntax| {
            let mut state = ParseState::new(syntax);
            spans::highlight(source, |line| state.parse_line(line, set))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    /// The syntax set is loaded once per call, so the domain tests share one.
    fn set() -> SyntaxSet {
        syntaxes()
    }

    #[test]
    fn known_languages_return_only_classes_and_byte_ranges() {
        let set = set();
        assert_eq!(
            highlight_spans(&set, "rust", "fn").expect("highlight spans succeeds"),
            [spans::Span {
                start: 0,
                end: 2,
                class: "hl-keyword"
            }]
        );
        // An extension resolves to the same syntax as the name.
        assert!(highlight_spans(&set, "py", "x = 1").is_some());
        // An empty source is styled, with nothing in it.
        assert_eq!(
            highlight_spans(&set, "rust", "").expect("highlight spans succeeds"),
            []
        );
    }

    #[test]
    fn spans_use_byte_offsets_across_lines_and_leave_unstyled_gaps() {
        let source = "  // café 🦀\r\nfn main() {}\n";
        let spans = highlight_spans(&set(), "rs", source).expect("highlight_spans should succeed");
        assert!(spans[0].start as usize >= 2);
        let start = source.find("fn").expect("matching item exists");
        assert!(spans.contains(&spans::Span {
            start: start as u32,
            end: (start + 2) as u32,
            class: "hl-keyword"
        }));
        let mut previous = 0;
        let mut class = "";
        for span in &spans {
            let (start, end) = (span.start as usize, span.end as usize);
            assert!(previous <= start && start < end);
            assert!(source.is_char_boundary(start) && source.is_char_boundary(end));
            assert!(source.get(start..end).is_some());
            if previous == start {
                assert_ne!(span.class, class);
            }
            previous = end;
            class = span.class;
        }
    }

    /// The metadata declares exactly one operation, and the guest answers it
    /// through the two input variants rather than a second name on the wire.
    #[test]
    fn the_metadata_declares_one_operation() {
        let meta: Value = serde_json::from_slice(&SATZ_PLUGIN).expect("decode JSON");
        assert_eq!(meta["identity"]["name"], env!("CARGO_PKG_NAME"));
        assert_eq!(
            meta["bindings"].as_object().expect("expected object").len(),
            1
        );
        let route = &meta["bindings"]["compose-code-block"];
        assert_eq!(route["operation"], OP);
        assert_eq!(route["settings"], true);
        assert!(route.get("resources").is_none());
        for retired in ["interface", "operations", "manifest"] {
            assert!(meta.get(retired).is_none());
        }
    }

    #[test]
    fn manifest_routes_syntax_names_and_extensions() {
        let metadata: Value = serde_json::from_slice(&SATZ_PLUGIN).expect("decode JSON");
        assert_eq!(
            metadata["bindings"]
                .as_object()
                .expect("expected object")
                .len(),
            1
        );
        let route = &metadata["bindings"]["compose-code-block"];
        assert_eq!(route["operation"], OP);
        let claims = route["claims"].as_array().expect("expected array");
        for language in ["Python", "py", "Rust", "rs", "js", "toml"] {
            assert!(
                claims.iter().any(|claim| claim
                    .as_str()
                    .expect("expected string")
                    .eq_ignore_ascii_case(language)),
                "{language}"
            );
        }
    }

    #[test]
    fn toml_styles_settings_and_preserves_utf8_byte_offsets() {
        let set = set();
        let source = r#"[[plugins]]
name = "café #1" # selected
features.enabled = true
limits = { workers = 4, sizes = [1_024, -2.5e+4] }
note = """multi
# still text"""
path = 'C:\tmp'
"#;
        let ranges = highlight_spans(&set, "toml", source).expect("TOML is supported");
        assert_eq!(
            highlight_spans(&set, "TOML", source).as_ref(),
            Some(&ranges)
        );
        for (text, class) in [
            ("plugins", "hl-type"),
            ("name", "hl-attribute"),
            ("café #1", "hl-string"),
            ("# selected", "hl-comment"),
            ("true", "hl-constant"),
            ("workers", "hl-attribute"),
            ("1_024", "hl-number"),
            ("-2.5e+4", "hl-number"),
            ("# still text", "hl-string"),
            ("C:\\tmp", "hl-string"),
        ] {
            assert!(
                ranges.iter().any(|span| span.class == class
                    && source[span.start as usize..span.end as usize].contains(text)),
                "missing {class} for {text}: {ranges:?}"
            );
        }
    }

    #[test]
    fn toml_distinguishes_numeric_dotted_keys_from_decimal_values() {
        let source = "servers.0.port = 8080\n3.14159 = 3.14159\n";
        let spans = highlight_spans(&set(), "toml", source).expect("TOML is supported");
        let mut tokens = spans
            .iter()
            .map(|span| (&source[span.start as usize..span.end as usize], span.class));
        for expected in [
            ("servers", "hl-attribute"),
            (".", "hl-punctuation"),
            ("0", "hl-attribute"),
            (".", "hl-punctuation"),
            ("port", "hl-attribute"),
            ("=", "hl-operator"),
            ("8080", "hl-number"),
            ("3", "hl-attribute"),
            (".", "hl-punctuation"),
            ("14159", "hl-attribute"),
            ("=", "hl-operator"),
            ("3.14159", "hl-number"),
        ] {
            assert_eq!(tokens.next(), Some(expected));
        }
        assert_eq!(tokens.next(), None);
    }

    #[test]
    fn language_catalogue_and_routes_match_the_embedded_syntax_set() {
        let metadata: Value = serde_json::from_slice(&SATZ_PLUGIN).expect("plugin metadata");
        let routes = metadata["bindings"]["compose-code-block"]["claims"]
            .as_array()
            .expect("code block languages");
        let set = syntaxes();
        let languages = set
            .syntaxes()
            .iter()
            .filter(|syntax| !syntax.hidden)
            .map(|syntax| json!({"name":syntax.name,"extensions":syntax.file_extensions}))
            .collect::<Vec<_>>();
        assert_eq!(metadata["meta"]["languages"], Value::Array(languages));
        for name in routes {
            let token = name.as_str().expect("language token");
            assert!(set.find_syntax_by_token(token).is_some(), "{token}");
        }
    }
}
