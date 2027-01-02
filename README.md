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
export MODULE="$(cd "$release_dir" && pwd)/satz-plugin-syntect.wasm"
cp "$release_dir/satz_plugin_syntect.wasm" "$MODULE"
```

Cargo can hard-link its build output. The copy gives Satz an independent
file to install.

If you prefer a prebuilt module, [verify the release](#verify-a-release).
Those commands also set `MODULE` for installation.

From your **site root**, install the module.

```sh
satz plugins install --local "$MODULE"
```

Installation saves the module in the project’s plugin store. To use it,
append this entry to `satz.toml` with the version printed by the installer.
The first `tag` selects the store. The second matches the `--local` install.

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

For a registry install, use `registry_url` in place of `local`. Set
`catalog_url` and `version` to match the installation.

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

## Verify a release

The signature and build attestation cover `satz-plugin-syntect.wasm`.
Unpack the download before verification. Only install the module after
both checks pass. The same signature works on the installed bytes.

Use a current GitHub CLI and Cosign. In an empty directory, set `TAG` to
the release tag and `COMMIT` to the full commit ID you reviewed independently.

```sh
set -eu
: "${TAG:?Set the reviewed release tag}" "${COMMIT:?Set the reviewed commit ID}"
repo=satz-rs/satz-plugin-syntect
workflow="$repo/.github/workflows/artifacts.yml"
file=satz-plugin-syntect.wasm
if [ "$TAG" = v0.1.0 ]; then file=plugin.wasm; fi
assets=$(gh release view "$TAG" --repo "$repo" --json assets --jq '.assets[].name')
download="$file"
if printf '%s\n' "$assets" | grep -Fxq "$file.gz"; then download="$file.gz"; fi
gh release download "$TAG" --repo "$repo" -p "$download" -p "$file.sigstore.json"
if [ "$download" != "$file" ]; then gzip -dk "$download"; fi
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity "https://github.com/$workflow@refs/tags/$TAG" \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com "$file"
gh attestation verify "$file" --repo "$repo" \
  --signer-workflow "$workflow" --source-ref "refs/tags/$TAG" \
  --source-digest "$COMMIT" --deny-self-hosted-runners
sha256sum "$download"
export MODULE="$PWD/$file"
```

Only install the module if both checks pass. See the
[Cosign verification guide](https://docs.sigstore.dev/cosign/verifying/verify/)
and [GitHub CLI verification options](https://cli.github.com/manual/gh_attestation_verify).

## Contributing

See [how to add a grammar](CONTRIBUTING.md#add-a-grammar), the
[security policy](SECURITY.md) and the [release process](CONTRIBUTING.md#prepare-a-release).

Licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
See [third-party notices](NOTICES.md) for bundled dependencies.
