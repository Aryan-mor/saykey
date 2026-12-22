# Phase 0 findings

Measured on the development machine (Windows 11, `saykey-cli` release build, 4 threads unless
noted). Audio was synthetic English speech (SAPI voices); no German or Persian recordings were
available, so those rows are still open.

## Facts verified against the sources

| Question                   | Answer                                                                                       |
| -------------------------- | -------------------------------------------------------------------------------------------- |
| Model licence              | GPL-3.0 (Hugging Face card of `TelegramMessenger/TinyASR`), compatible with Saykey           |
| Pinned revision            | `444b8ff30da9237f4b0e9532bf483d158dde40cb`                                                   |
| File location              | `models/` prefix: `https://huggingface.co/{repo}/resolve/{rev}/models/{file}`                |
| Dedicated `en`, `de` packs | Do not exist. English comes from `en-*` multi packs, German from `fr-de`                     |
| Engine sample rate         | 16 kHz mono f32                                                                              |
| Session lifetime           | `tinyasr::Session<'m>` borrows `Models`; held with `self_cell` over `Arc<Models>` (ADR 0003) |
| Language ID classes        | 79, Persian reported as `fa` (catalog alias `pes`/`prs` → `fa` kept for safety)              |

## Latency and memory

| Measurement                             | Result                                                                         |
| --------------------------------------- | ------------------------------------------------------------------------------ |
| Pack load (`en-fa`, `fr-de`)            | 136–202 ms                                                                     |
| Resident memory per loaded pack         | ≈ 15 MiB (physical); catalog plans 46 MiB                                      |
| Streaming throughput, beam 1 / beam 4   | ≈ 6× / 3× real time                                                            |
| `finish()` on 9.9 s, beam 4 / beam 1    | 297 ms / 134 ms                                                                |
| `finish()` on 4.4 s, beam 4             | 166 ms                                                                         |
| Language ID at 0.5 / 1.0 / 1.5 s / full | en 0.965 (35 ms) / 0.987 (76 ms) / 0.986 (125 ms) / 0.994 (278 ms)             |
| Cross-pack switch with replay           | Correct transcript; replay costs ≈ ⅓ of the audio length, not the plan's 40 ms |
| Post-processing                         | 50–70 µs per utterance                                                         |
| Install `en + fa + de` (65.7 MiB)       | 3.2 s on a fast connection                                                     |

Consequence: language-ID checkpoints run every 0.25 s of new audio up to 30 s, and the switch
threshold stays high (0.80 default) because a wrong switch costs a replay.

## Still open (needs a person)

1. **Insertion matrix:** paste and typing in 10 apps (Notepad, Word, Chrome, Edge, Teams,
   Slack, VS Code, Windows Terminal, Telegram, an elevated console).
2. **Clipboard history:** confirm dictated text stays out of Win+V history and cloud sync.
3. **Persian and German accuracy:** record a personal set (≥ 20 utterances each, plus mixed
   en/fa sentences) and measure WER and language-ID switching.
4. **HUD focus:** confirm the HUD never steals focus in full-screen apps and games.
5. **Sounds:** confirm WebView2 plays the HUD's Web Audio cues without a user gesture.
