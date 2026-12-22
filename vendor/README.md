# Vendored crates

## tinyasr

- Source: crates.io `tinyasr` 0.1.0 (upstream https://github.com/dkaraush/tinyasr)
- Crate archive sha256: `535bb570b41437c9e33f180bcd2a36182c0c6a312b115cfb6cdaa7f48ab85a22`
- Files are untouched; `Cargo.toml` is the crate's own `Cargo.toml.orig`.
- Upgrade only with the fixture suite green (`cargo run -p saykey-cli -- smoke`). Saykey talks to it only
  through `saykey_core::asr::engine::AsrEngine` and `saykey_core::lid::detector::LanguageId`.
