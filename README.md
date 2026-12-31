# satz-syntect

Highlight code while Satz builds your site. The plugin uses
[Syntect](https://github.com/trishume/syntect) to find tokens. Satz escapes the
source and writes HTML, and your theme chooses the colors. Readers can see
the highlighting with JavaScript turned off.

In Markdown, put the language after the opening backticks.

````markdown
```toml
[site]
title = "Field notes"
```
````

In AsciiDoc, set the language on the source block.

```asciidoc
[source,rust]
----
fn main() {}
----
```

## Get started

[Install a release or build from source](docs/guide.md) and enable
`satz-syntect` in your project. The plugin ships as a single WebAssembly
module. It includes Syntect’s default grammars and a TOML grammar.

- [Language support and CSS classes](docs/guide.md#language-support)
- [Verify a release](docs/releases.md#verify-a-release)
- [Contribute a grammar or report a bug](CONTRIBUTING.md)

Licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
See [third-party notices](NOTICES.md) for bundled dependencies.
