# Contributing to Saykey

Thank you for helping. Bug reports from real computers are as useful as code, above all from macOS,
Linux with X11 and Linux with Wayland.

By taking part you agree to the [Code of Conduct](CODE_OF_CONDUCT.md). Report security problems
privately, as [SECURITY.md](SECURITY.md) describes.

## Reporting a bug or suggesting a feature

Search the [existing issues](https://github.com/Aryan-mor/saykey/issues) first, then open a new one
with a [template](https://github.com/Aryan-mor/saykey/issues/new/choose). Do not paste private
dictation into an issue.

For a larger change, open an issue before you write the code, so we can agree on the design.
[PLAN.md](PLAN.md) and the [decision records](docs/adr) explain the current one.

## Setting up

You need:

- Node 24 or later and pnpm (the version is in `package.json`). npm and yarn are not supported.
- Rust. rustup installs the version in `rust-toolchain.toml` by itself.
- Windows: the MSVC build tools and WebView2.
- macOS: the Xcode command line tools.
- Debian or Ubuntu: the libraries installed by `scripts/linux-deps.sh`.

```sh
pnpm install
pnpm dev                                  # the desktop app, with hot reload
pnpm --filter @apps/desktop dev:web       # only the UI, in a browser, against a mock backend
```

## Before you open a pull request

CI runs these, so run them first:

```sh
pnpm format:check && pnpm lint && pnpm check-types && pnpm test
cargo fmt --all -- --check
cargo clippy --workspace --no-deps --all-targets -- -D warnings
cargo test --workspace
```

- `cargo test` regenerates the TypeScript IPC types in `apps/desktop/src/shared/ipc/generated`.
  Commit them when they change, and never edit them by hand.
- A new dependency must have a licence compatible with GPL-3.0-or-later (`cargo deny check`).
- Do not silence a failure by weakening a lint rule or a TypeScript option.

## Code and commits

The code rules are in [AGENTS.md](AGENTS.md) and [docs/rules](docs/rules). They apply to everyone,
not only to coding agents.

Commit messages follow [Conventional Commits](https://www.conventionalcommits.org/), for example
`fix: keep the clipboard after pasting`. A git hook checks them.

## Pull requests

Branch from `main`, keep each pull request about one thing, and fill in the template. Say on which
systems you tried the change. A pull request is merged when the `ci-ok` check passes.

Contributions are licensed under [GPL-3.0-or-later](LICENSE), like the rest of Saykey.
