<p align="center">
  <img src="apps/desktop/src/shared/ui/logo-mark.svg" alt="Sayra logo: a coral keycap with a cream S" width="160">
</p>

<h1 align="center">Sayra</h1>

<p align="center">
  <strong>Open-source, local, multilingual voice dictation for the desktop.</strong><br>
  Hold a hotkey, speak, and the text appears in whatever app you are typing in. Nothing leaves your computer.
</p>

<p align="center">
  Windows · macOS · Linux · 73 languages · GPL-3.0-or-later
</p>

<p align="center">
  <a href="https://github.com/Aryan-mor/sayra/actions/workflows/ci.yml"><img src="https://github.com/Aryan-mor/sayra/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI status"></a>
  <a href="https://github.com/Aryan-mor/sayra/releases/latest"><img src="https://img.shields.io/github/v/release/Aryan-mor/sayra" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/Aryan-mor/sayra" alt="Licence: GPL-3.0"></a>
</p>

<p align="center">
  <a href="https://aryanmoradi.com/work/sayra">
    <img src="https://aryanmoradi.com/video/sayra.gif?v=3" alt="A cartoon on a desk: a smiling coral key says a sentence, the word um floats away, and the sentence is typed into an app" width="90%">
  </a>
</p>

<p align="center">
  ▶ <a href="https://aryanmoradi.com/video/sayra.mp4">Watch the 30-second video with sound</a> ·
  <a href="https://aryanmoradi.com/work/sayra">What Sayra is, on aryanmoradi.com</a>
</p>

---

## Install

Sayra was called Saykey until version 0.3. If you have Saykey installed, quit and uninstall it first; Sayra takes over your settings, history and models.

| System                              | Download                                                                                                                                                                                                                                                                             |
| ----------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Windows 10 and 11 (64-bit)          | [Installer](https://github.com/Aryan-mor/sayra/releases/latest/download/Sayra-windows-x64-setup.exe)                                                                                                                                                                                 |
| macOS 13 or later (Apple and Intel) | [Disk image](https://github.com/Aryan-mor/sayra/releases/latest/download/Sayra-macos-universal.dmg)                                                                                                                                                                                  |
| Linux (x64)                         | [AppImage](https://github.com/Aryan-mor/sayra/releases/latest/download/Sayra-linux-x64.AppImage) · [.deb](https://github.com/Aryan-mor/sayra/releases/latest/download/Sayra-linux-x64.deb) · [.rpm](https://github.com/Aryan-mor/sayra/releases/latest/download/Sayra-linux-x64.rpm) |

1. Install Sayra. The builds are not signed by a paid certificate yet, so your system may warn you:
   - **Windows:** at "Windows protected your PC", choose **More info**, then **Run anyway**. It installs for your user only, without administrator rights.
   - **macOS:** drag Sayra to Applications and open it. When macOS blocks it, open System Settings → Privacy & Security and choose **Open Anyway**.
   - **Linux:** install the `.deb` or `.rpm`, or make the AppImage executable and run it.
2. Choose the [languages](#languages) you speak. English is already selected; every other language is optional. Sayra downloads their speech models once.
3. On macOS, and on Linux with Wayland, allow Sayra to type for you when it asks.
4. Hold the shortcut in any app, speak, and let go.

| System             | Shortcut                                                      |
| ------------------ | ------------------------------------------------------------- |
| Windows            | `Ctrl+Win`                                                    |
| macOS              | `Control+Command`                                             |
| Linux with X11     | `Ctrl+Super`                                                  |
| Linux with Wayland | `Ctrl+Super+Space`, or what you choose when your desktop asks |

Each [release](https://github.com/Aryan-mor/sayra/releases) has checksums and a build attestation you can check.

> **Status: early preview.** Expect rough edges. The macOS and Linux versions are new: they pass automated tests on real macOS and Linux (X11) systems, but have had little use on people's own computers, and the Wayland part has not been tried on a real desktop yet. Recognition has only been measured here with synthetic English speech. [Tell us](https://github.com/Aryan-mor/sayra/issues) what works and what does not.

**Known limits on Wayland:** the desktop needs the GlobalShortcuts and RemoteDesktop portals. Sayra cannot see which app you are in, so per-app rules do not apply, and you cancel with the button on the bar instead of `Esc`. Without the typing permission, the text is copied and you paste it.

## What it does

- **Push to talk anywhere.** Hold the shortcut and speak, release to insert. Tap it for hands-free mode. `Esc` cancels.
- **Runs offline.** Speech recognition runs on the CPU with [TinyASR](vendor/tinyasr) models stored on your machine. After the one-time model download, your voice and text never leave your computer. The only other network use is asking GitHub for app updates, which you can turn off under Privacy.
- **73 languages with automatic detection.** Choose the ones you speak; Sayra detects which one you are speaking and uses the right model. See the [full list](#languages).
- **Stays out of your way.** A small HUD pill shows a live waveform and a streaming preview without taking focus from the app you are typing in.
- **Clean text.** Post-processing removes filler words, applies your dictionary and adds punctuation. Persian also gets its own letters, half-spaces and punctuation marks.
- **Voice commands.** Choose your own phrases to delete the last sentence or cancel the recording while you speak.
- **Small footprint.** Only the model packs for the languages you choose are downloaded and verified (SHA-256).

## Languages

Sayra understands 73 languages. You can use up to 8 at once and switch between them just by speaking. One language is a download of 35 to 45 MiB; related languages often share a model, so adding one may cost nothing extra.

- **Europe:** Albanian, Belarusian, Bosnian, Bulgarian, Croatian, Czech, Danish, Dutch, English, Estonian, Finnish, French, German, Greek, Hungarian, Icelandic, Italian, Latvian, Lithuanian, Macedonian, Norwegian, Polish, Portuguese, Romanian, Russian, Serbian, Slovak, Slovenian, Spanish, Swedish, Ukrainian
- **Middle East, Caucasus and Central Asia:** Arabic, Armenian, Azerbaijani, Bashkir, Georgian, Hebrew, Kazakh, Kurdish, Kyrgyz, Persian, Tajik, Tatar, Turkish, Turkmen, Uzbek
- **South Asia:** Assamese, Bengali, Gujarati, Hindi, Kannada, Malayalam, Marathi, Odia, Punjabi, Sinhala, Tamil, Telugu, Urdu
- **East and Southeast Asia:** Burmese, Cantonese, Chinese, Indonesian, Japanese, Khmer, Korean, Lao, Malay, Mongolian, Thai, Vietnamese
- **Africa:** Afrikaans, Amharic

Accuracy differs between languages. The error rates the model authors published are in [catalog.json](catalog/catalog.json) (`wer`, lower is better).

## Repository layout

| Path                    | Contents                                                                 |
| ----------------------- | ------------------------------------------------------------------------ |
| `crates/sayra-core`     | Catalog, model store, audio, ASR, language detection, post-processing    |
| `crates/sayra-platform` | OS integration: hotkey hook, text insertion, clipboard, HUD window       |
| `crates/sayra-cli`      | Benchmarks, fixtures and evaluation tools                                |
| `apps/desktop`          | Tauri v2 shell with a React 19 + Tailwind UI (onboarding, HUD, settings) |
| `vendor/tinyasr`        | Speech engine, vendored at a pinned commit                               |
| `catalog/`              | Model pack catalog with hashes and sizes                                 |
| `docs/`                 | Architecture decision records and project rules                          |

## Development

Requirements: Node ≥ 24, pnpm, and the Rust toolchain pinned in `rust-toolchain.toml` (installed automatically by rustup). On Windows you also need the MSVC build tools and WebView2, on macOS the Xcode command line tools, and on Debian or Ubuntu the libraries that `scripts/linux-deps.sh` installs.

```sh
pnpm install
pnpm dev            # run the desktop app with hot reload
pnpm build          # build the installers for the system you are on
```

Quality checks:

```sh
pnpm lint && pnpm check-types && pnpm test
cargo clippy --workspace -- -D warnings
cargo test --workspace
```

To release, set the version in the root `Cargo.toml`, commit, and push a tag with the same version (`git tag v0.2.0 && git push origin v0.2.0`). The [release workflow](.github/workflows/release.yml) builds the installers on Windows, macOS and Linux, installs and starts Sayra on each, and publishes only if all three work. Run the workflow by hand to try a build without publishing.

Commits follow [Conventional Commits](https://www.conventionalcommits.org/) and are checked by commitlint.

## Contributing

Bug reports and pull requests are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md). Report security problems privately, as [SECURITY.md](SECURITY.md) describes.

## Roadmap

1. **Three systems, tried by people:** fix what testers find on Windows, macOS, X11 and Wayland.
2. **Quality:** recognition measured with real recordings in more languages, optional grammar fix.
3. **v1.0:** signed installers, and packages for winget, Scoop, Homebrew and Flathub.

See [PLAN.md](PLAN.md) for the full plan.

## License

Sayra is licensed under the GNU General Public License v3.0 or later. The installer includes the notices of the third-party software it uses (`pnpm notices` generates them).
