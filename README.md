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

## Install

**[Download Saykey for Windows](https://github.com/Aryan-mor/saykey/releases/latest/download/Saykey-windows-x64-setup.exe)** (Windows 10 and 11, 64-bit)

1. Run the installer. It installs for your user only, without administrator rights.
2. The installer is not signed yet, so Windows may show "Windows protected your PC". Choose **More info**, then **Run anyway**. Each [release](https://github.com/Aryan-mor/saykey/releases) has checksums and a build attestation you can check.
3. Choose the [languages](#languages) you speak, one or several. Saykey downloads their speech models once.
4. Hold `Ctrl+Win` in any app, speak, and let go.

> **Status: early preview.** Expect rough edges. Recognition has only been measured here with synthetic English speech, and insertion has not been tested in every app. [Tell us](https://github.com/Aryan-mor/saykey/issues) what works and what does not. There is no Linux or macOS version yet: the hotkey and text insertion are only written for Windows.

## What it does

- **Push to talk anywhere.** Hold `Ctrl+Win` and speak, release to insert. Tap the chord for hands-free mode. `Esc` cancels.
- **Runs offline.** Speech recognition runs on the CPU with [TinyASR](vendor/tinyasr) models stored on your machine. After the one-time model download, nothing leaves your PC.
- **73 languages with automatic detection.** Choose the ones you speak; Saykey detects which one you are speaking and uses the right model. See the [full list](#languages).
- **Stays out of your way.** A small HUD pill shows a live waveform and a streaming preview without taking focus from the app you are typing in.
- **Clean text.** Post-processing removes filler words, applies your dictionary and adds punctuation. Persian also gets its own letters, half-spaces and punctuation marks.
- **Voice commands.** Choose your own phrases to delete the last sentence or cancel the recording while you speak.
- **Small footprint.** Only the model packs for the languages you choose are downloaded and verified (SHA-256).

## Languages

Saykey understands 73 languages. You can use up to 8 at once and switch between them just by speaking. One language is a download of 35 to 45 MiB; related languages often share a model, so adding one may cost nothing extra.

- **Europe:** Albanian, Belarusian, Bosnian, Bulgarian, Croatian, Czech, Danish, Dutch, English, Estonian, Finnish, French, German, Greek, Hungarian, Icelandic, Italian, Latvian, Lithuanian, Macedonian, Norwegian, Polish, Portuguese, Romanian, Russian, Serbian, Slovak, Slovenian, Spanish, Swedish, Ukrainian
- **Middle East, Caucasus and Central Asia:** Arabic, Armenian, Azerbaijani, Bashkir, Georgian, Hebrew, Kazakh, Kurdish, Kyrgyz, Persian, Tajik, Tatar, Turkish, Turkmen, Uzbek
- **South Asia:** Assamese, Bengali, Gujarati, Hindi, Kannada, Malayalam, Marathi, Odia, Punjabi, Sinhala, Tamil, Telugu, Urdu
- **East and Southeast Asia:** Burmese, Cantonese, Chinese, Indonesian, Japanese, Khmer, Korean, Lao, Malay, Mongolian, Thai, Vietnamese
- **Africa:** Afrikaans, Amharic

Accuracy differs between languages. The error rates the model authors published are in [catalog.json](catalog/catalog.json) (`wer`, lower is better).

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

To release, set the version in the root `Cargo.toml`, commit, and push a tag with the same version (`git tag v0.2.0 && git push origin v0.2.0`). The [release workflow](.github/workflows/release.yml) builds the installer, installs and starts it on a clean Windows machine, and publishes it only if that works. Run the workflow by hand to try a build without publishing.

Commits follow [Conventional Commits](https://www.conventionalcommits.org/) and are checked by commitlint.

## Roadmap

1. **Spikes:** verify engine speed, language detection accuracy and Windows input behaviour.
2. **Windows MVP:** hotkey, HUD, streaming dictation, onboarding, installer.
3. **Quality:** dictionary, history, per-app language hints, optional grammar fix.
4. **v1.0 for Windows:** signed installer, auto-update, winget and Scoop.
5. **Linux**, then **macOS**.

See [PLAN.md](PLAN.md) for the full plan.

## License

Saykey is licensed under the GNU General Public License v3.0 or later. The installer includes the notices of the third-party software it uses (`pnpm notices` generates them).
