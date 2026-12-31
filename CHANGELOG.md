# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0](https://github.com/satz-rs/satz-plugin-syntect/releases/tag/v0.1.0) - 2026-12-31

### Features

- highlight Satz code blocks with Syntect and TOML support

### Fixes

- *(deps)* use patched serde_json for plugin metadata and tests

### Other changes

- move release verification and maintainer steps into the root guides
- refresh the release PR on pushes to master
- rename the Syntect plugin to satz-plugin-syntect ([#2](https://github.com/satz-rs/satz-plugin-syntect/pull/2))
- use the configured GitHub App ID in release workflows
- put Syntect setup, examples and styling in the README
- install actionlint from its verified release archive
- test Wasm builds and sign GitHub releases with provenance
- explain installation, grammar contributions and release verification
