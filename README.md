# satz-plugin-syntect

Highlight Markdown and AsciiDoc code blocks at build time. [Syntect](https://github.com/trishume/syntect)
identifies the tokens, Satz escapes the source and writes HTML, and your
theme supplies the colors. Highlighting works with JavaScript turned off.

## Installation

Start with a Satz site that already has a layout and theme. Choose **one**
installation method and add its `[[plugins]]` entry to `satz.toml` alongside
your existing plugins. No plugin settings are required.

### Local module

To build from source, run these commands from the root of this repository
with Rustup installed.

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --release --target wasm32-unknown-unknown
release_dir="${CARGO_TARGET_DIR:-$PWD/target}/wasm32-unknown-unknown/release"
cp "$release_dir/satz_plugin_syntect.wasm" "$release_dir/plugin.wasm"
export MODULE="$(cd "$release_dir" && pwd)/plugin.wasm"
```

Cargo can hard-link its build output. The copy gives Satz an independent
file to install.

If you already have a [verified release](docs/releases.md#verify-a-release),
set `MODULE` to the absolute path of the downloaded `plugin.wasm` instead.

From your **site root**, install the module.

```sh
satz plugins install --local "$MODULE"
```

Use the version printed by the installer in `satz.toml`.

```toml
[[plugins]]
tag = "installed_source"
[plugins.value.key]
tag = "local"
value = { name = "satz-plugin-syntect", version = "0.1.0" }
```

### Registry

Once your registry lists `satz-plugin-syntect`, run these commands from your site
root. Replace the example version with one listed by `plugins info`.

```sh
satz plugins info satz-plugin-syntect --registry-name default
satz plugins install satz-plugin-syntect --version 0.1.0 --registry-name default
```

Use the same version and catalogue URL in `satz.toml`. If your project
overrides the default registry, change `catalog_url` accordingly.

```toml
[[plugins]]
tag = "installed_source"
[plugins.value.key]
tag = "registry_url"
value = { catalog_url = "https://satz-rs.github.io/satz-plugins/catalog.json", name = "satz-plugin-syntect", version = "0.1.0" }
```

## Highlight a code block

In **Markdown**, put the language after the opening backticks.

````markdown
```toml
[site]
title = "Field notes"
```
````

In **AsciiDoc**, set the language on the source block.

```asciidoc
[source,rust]
----
fn main() {}
----
```

Add either example to a page, then run these commands from the site root.

```sh
satz plugins plan
satz build
```

Look for `highlight` in the plan. In the generated HTML, the TOML string
gets the class `hl-string` and the Rust keyword `fn` gets `hl-keyword`.
Once installed, the plugin works offline.

## Language support

Use a syntax name or file extension. For example, `Rust` and `rs` select
the same grammar, as do `Python`
and `py`. The plugin derives its language list from Syntect’s bundled
grammars and the [TOML grammar](TOML.sublime-syntax). When no plugin
recognizes a label, Satz renders the code as escaped plain text.

The TOML grammar highlights tables, keys, strings, comments, numbers,
dates and booleans. It does not validate configuration.

## Styling

If the HTML contains spans but the colors look unchanged, check the theme’s
stylesheet. The [default styles](styles.json) use bold for keywords,
functions, types and tags, and italics for comments. You can set colors
in your theme using these classes.

| Tokens | Classes |
| --- | --- |
| Names | `hl-function`, `hl-type`, `hl-variable` |
| Values | `hl-string`, `hl-number`, `hl-constant` |
| Syntax | `hl-keyword`, `hl-operator`, `hl-punctuation` |
| Markup | `hl-tag`, `hl-attribute` |
| Comments | `hl-comment` |

For example, if your theme defines `--satz-code-keyword`, use it for keywords.

```css
pre .hl-keyword {
  color: var(--satz-code-keyword);
}
```

## Contributing

See [how to add a grammar](CONTRIBUTING.md#add-a-grammar), the
[security policy](SECURITY.md) and the [release process](docs/releases.md).

Licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
See [third-party notices](NOTICES.md) for bundled dependencies.
