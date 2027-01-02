# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/satz-rs/satz-plugin-syntect/compare/v0.1.1...v0.2.0) - 2027-01-02

### Features

- distribute the Wasm plugin as a signed gzip download ([#8](https://github.com/satz-rs/satz-plugin-syntect/pull/8))

### Fixes

- sign and attest the raw Wasm module ([#10](https://github.com/satz-rs/satz-plugin-syntect/pull/10))

### Other changes

- upload Rust coverage to Codecov ([#7](https://github.com/satz-rs/satz-plugin-syntect/pull/7))

## [0.1.1](https://github.com/satz-rs/satz-plugin-syntect/compare/v0.1.0...v0.1.1) - 2026-12-31

### Fixes

- *(toml)* highlight dotted keys with numeric segments ([#5](https://github.com/satz-rs/satz-plugin-syntect/pull/5))

### Other changes

- name Syntect release assets after the plugin ([#4](https://github.com/satz-rs/satz-plugin-syntect/pull/4))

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
