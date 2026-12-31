# Highlight code with Syntect

Choose one installation method. Use an existing Satz project with a layout
and theme. Run the Satz commands from the site root.

## Install from a registry

Once your registry lists the plugin, find an exact version and install it.
This example uses 0.1.0. Use the same version in both places.

```sh
satz plugins info satz-syntect --registry-name default
satz plugins install satz-syntect --version 0.1.0 --registry-name default
```

Append this entry to the top-level plugin list in `satz.toml`. If your
project overrides the default registry, use its catalogue URL here.

```toml
[[plugins]]
tag = "installed_source"
[plugins.value.key]
tag = "registry_url"
value = { catalog_url = "https://satz-rs.github.io/satz-plugins/catalog.json", name = "satz-syntect", version = "0.1.0" }
```

## Install a local module

[Verify a release](releases.md#verify-a-release) or build one in this repository.

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --release --target wasm32-unknown-unknown
export MODULE="$PWD/target/wasm32-unknown-unknown/release/satz_highlight_guest.wasm"
```

For a downloaded release, set `MODULE` to the absolute path of the verified
`plugin.wasm`. Return to your site and run `satz plugins install --local "$MODULE"`.
Use the version printed by the installer.

```toml
[[plugins]]
tag = "installed_source"
[plugins.value.key]
tag = "local"
value = { name = "satz-syntect", version = "0.1.0" }
```

## Check the result

Run `satz plugins plan` and look for the `highlight` operation. Add a
[code block](../README.md) to a page and run `satz build`. Look for
`hl-keyword` on the Rust keyword `fn` in the generated HTML.
The build uses the installed module offline. No settings are required.

## Language support

Use a syntax name or file extension, such as `Rust` or `rs`. The plugin
derives its language list from the grammars in its syntax set. Unknown
languages render as escaped plain code when no plugin handles them.

The TOML grammar recognizes tables, keys, strings, comments, numbers, dates
and booleans. It does not validate configuration.

## Styling

The plugin returns UTF-8 byte ranges and class names. Satz applies those
ranges to the original text. A batch of blocks shares one syntax set and
returns one result per input, in order.

| Tokens | Classes |
| --- | --- |
| Names | `hl-function`, `hl-type`, `hl-variable` |
| Values | `hl-string`, `hl-number`, `hl-constant` |
| Syntax | `hl-keyword`, `hl-operator`, `hl-punctuation` |
| Markup | `hl-tag`, `hl-attribute` |
| Comments | `hl-comment` |

The [defaults](../styles.json) emphasize keywords, functions, types and tags
in bold and comments in italics. Set colors in the theme, for example
`pre .hl-keyword { color: var(--satz-code-keyword); }` when the theme defines that token.
