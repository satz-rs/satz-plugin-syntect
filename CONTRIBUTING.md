# Contributing

Run these commands from the repository root with Rustup and cargo-nextest.

```sh
rustup target add wasm32-unknown-unknown
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown --lib -- -D warnings
cargo nextest run --locked --lib
cargo build --locked --release --target wasm32-unknown-unknown
```

CI runs `cargo llvm-cov nextest --locked --lib --fail-under-lines 80`.
See [the installation instructions](README.md#local-module) to try your build on a site.

## Add a grammar

1. Put a Sublime syntax definition in the repository. Include its name,
   scope and extensions. Record its origin and license in [NOTICES.md](NOTICES.md).
2. Add the relative path ending in `.sublime-syntax` to [build-inputs.txt](build-inputs.txt).
   The build script derives the syntax set and language catalogue together.
3. Add a test with non-ASCII text and check the UTF-8 byte boundaries.
   Test the language name and an extension. Verify both single and batched blocks.

## Submit a change

Use a Conventional Commit subject such as `fix(toml): preserve quoted keys`.
Run `git config core.hooksPath .githooks` to enable the local subject check.
The [hook](.githooks/commit-msg) lists the accepted types. Sign off with
`git commit -s` to certify the [Developer Certificate of Origin](https://developercertificate.org/).
Use `-S` to sign with your configured key.

See the [code of conduct](CODE_OF_CONDUCT.md), [accessibility guidance](ACCESSIBILITY.md),
[security policy](SECURITY.md) and [release process](docs/releases.md).
