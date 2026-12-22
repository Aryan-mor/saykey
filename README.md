<p align="center">
  <img src="apps/desktop/src/shared/ui/logo-mark.svg" alt="Saykey logo: a coral keycap with a cream S" width="160">
</p>

<h1 align="center">Saykey</h1>

<p align="center">
  <strong>Open-source, local, multilingual voice dictation for the desktop.</strong><br>
  Hold a hotkey, speak, and the text appears in whatever app you are typing in. Nothing leaves your PC.
</p>

<p align="center">
  Windows first · Linux and macOS later · GPL-3.0-or-later
</p>

<p align="center">
  <a href="https://aryanmoradi.com/work/saykey">
    <img src="https://aryanmoradi.com/video/saykey.gif?v=2" alt="A cartoon on a desk: a smiling coral key says a sentence, the word um floats away, and the sentence is typed into an app" width="90%">
  </a>
</p>

<p align="center">
  ▶ <a href="https://aryanmoradi.com/video/saykey.mp4">Watch the 30-second video with sound</a> ·
  <a href="https://aryanmoradi.com/work/saykey">What Saykey is, on aryanmoradi.com</a>
</p>

---

> **Status: early development.** Saykey is not usable yet. The design is in [PLAN.md](PLAN.md); the list below describes the target for the first Windows release.

## What it does

- **Push to talk anywhere.** Hold `Ctrl+Win` and speak, release to insert. Tap the chord for hands-free mode. `Esc` cancels.
- **Runs offline.** Speech recognition runs on the CPU with [TinyASR](vendor/tinyasr) models stored on your machine. After the one-time model download, nothing leaves your PC.
- **Multilingual with automatic language detection.** English, Persian and German first. Saykey detects the spoken language per utterance and routes it to the right model.
- **Stays out of your way.** A small HUD pill shows a live waveform and a streaming preview without taking focus from the app you are typing in.
- **Clean text.** Post-processing removes filler words, applies your dictionary and normalizes Persian text (ZWNJ, Persian letters and punctuation).
- **Voice commands.** Choose your own phrases to delete the last sentence or cancel the recording while you speak.
- **Small footprint.** Only the model packs for the languages you choose are downloaded and verified (SHA-256).

## Repository layout

| Path                     | Contents                                                                 |
| ------------------------ | ------------------------------------------------------------------------ |
| `crates/saykey-core`     | Catalog, model store, audio, ASR, language detection, post-processing    |
| `crates/saykey-platform` | OS integration: hotkey hook, text insertion, clipboard, HUD window       |
| `crates/saykey-cli`      | Benchmarks, fixtures and evaluation tools                                |
| `apps/desktop`           | Tauri v2 shell with a React 19 + Tailwind UI (onboarding, HUD, settings) |
| `vendor/tinyasr`         | Speech engine, vendored at a pinned commit                               |
| `catalog/`               | Model pack catalog with hashes and sizes                                 |
| `docs/`                  | Architecture decision records and project rules                          |

## Development

Requirements: Node ≥ 24, pnpm, and the Rust toolchain pinned in `rust-toolchain.toml` (installed automatically by rustup). On Windows you also need the MSVC build tools and WebView2.

```sh
pnpm install
pnpm dev            # run the desktop app with hot reload
pnpm build          # build the Windows installer (NSIS)
```

Quality checks:

```sh
pnpm lint && pnpm check-types && pnpm test
cargo clippy --workspace -- -D warnings
cargo test --workspace
```

Commits follow [Conventional Commits](https://www.conventionalcommits.org/) and are checked by commitlint.

## Roadmap

1. **Spikes:** verify engine speed, language detection accuracy and Windows input behaviour.
2. **Windows MVP:** hotkey, HUD, streaming dictation, onboarding, installer.
3. **Quality:** dictionary, history, per-app language hints, optional grammar fix.
4. **v1.0 for Windows:** signed installer, auto-update, winget and Scoop.
5. **Linux**, then **macOS**.

See [PLAN.md](PLAN.md) for the full plan.

## License

Saykey is licensed under the GNU General Public License v3.0 or later. Third-party notices will be generated into `THIRD_PARTY_NOTICES.md`.
