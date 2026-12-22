# Saykey

**Open-source, local, multilingual voice dictation for the desktop.** Built for Windows first; the first Linux and macOS versions came with 0.2.0. GPL-3.0-or-later.
Owner: Aryan. Reference machine: i7-13700H, 64 GB RAM, RTX 4070 (unused, because the engine is CPU-only). Languages: English, Persian, German.

> Conventions. Anything marked **[V]** must be verified in Phase 0 before anything is built on it. "Pack" means one TinyASR `.tzf` model. Sizes are gzip download sizes unless marked otherwise.

---

## 1. Final stack & repo layout

### Stack

| Layer                | Choice                                                                                                                                                                                                         | Notes                                                                                   |
| -------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| STT                  | `tinyasr` 0.1.0, vendored with git subtree and pinned to a commit                                                                                                                                              | Edition 2024, so Rust ≥ 1.85. Used only through the `AsrEngine` trait in `saykey-core`. |
| LID                  | `tinyasr::lid` (tinylid, 78 languages)                                                                                                                                                                         | Restricted to the user's installed languages.                                           |
| Audio                | `cpal` (WASAPI shared) → `rtrb` SPSC ring → `rubato` resample to 16 kHz mono f32 **[V: engine sample rate]**                                                                                                   | Runs on its own engine thread.                                                          |
| Decompression / hash | `flate2` (miniz_oxide backend), `sha2`                                                                                                                                                                         | tinyasr has no dependencies, so it cannot decompress; Saykey has to.                    |
| Network              | `reqwest` + `native-tls` (SChannel)                                                                                                                                                                            | Using the OS TLS stack avoids the ring/aws-lc licence questions.                        |
| Win32                | `windows` crate                                                                                                                                                                                                | LL hook, SendInput, clipboard, integrity level, window styles.                          |
| Shell                | Tauri v2: tray, single-instance, autostart, updater, log plugins                                                                                                                                               | No `global-shortcut` plugin; Saykey uses its own LL hook.                               |
| UI                   | React 19, Vite, Tailwind, shadcn/ui (Radix), lucide; Vazirmatn subset (OFL-1.1) for RTL                                                                                                                        | Strict TS following ts-clean-starter.                                                   |
| IPC types            | `ts-rs`-generated TS types plus zod validation at the TS edge                                                                                                                                                  | No `any`.                                                                               |
| Storage              | `settings.json` (serde) and `history.sqlite` (`rusqlite` bundled), both in `%APPDATA%\Saykey`; models in `%LOCALAPPDATA%\Saykey\models`                                                                        |                                                                                         |
| Optional corrector   | `tract-onnx` (pure Rust) for tinyfix; `ort` behind feature `fix-ort` as a fallback add-on                                                                                                                      |                                                                                         |
| Quality gates        | ESLint 10 (type-aware, perfectionist, unused-imports, unicorn kebab-case, import/no-cycle), Prettier, commitlint, husky, lint-staged, clippy `-D warnings` (pedantic subset), rustfmt, cargo-deny, cargo-about |                                                                                         |

### Tree

```
saykey/
├─ AGENTS.md  CLAUDE.md  .cursor/rules/            # from https://github.com/Aryan-mor/ts-clean-starter + Rust rules
├─ .editorconfig .prettierrc eslint.config.js tsconfig.base.json
├─ commitlint.config.js .husky/ .lintstagedrc.json package.json pnpm-workspace.yaml
├─ Cargo.toml (workspace)  rust-toolchain.toml  rustfmt.toml  clippy.toml  deny.toml  about.toml
├─ LICENSE (GPL-3.0-or-later)  THIRD_PARTY_NOTICES.md (generated)
├─ vendor/tinyasr/                                 # git subtree @ pinned SHA, untouched
├─ crates/
│  ├─ saykey-core/                                 # no Tauri/Win32 deps; 100% unit-testable
│  │  └─ src/
│  │     ├─ catalog/   manifest.rs  select.rs (set cover)  routing.rs
│  │     ├─ store/     download.rs  verify.rs  install.rs  residency.rs
│  │     ├─ audio/     capture.rs  resample.rs  ring.rs  levels.rs
│  │     ├─ asr/       engine.rs (trait)  tinyasr_engine.rs  session.rs  events.rs
│  │     ├─ lid/       detector.rs  decision.rs (keep/switch/dual)
│  │     ├─ dictation/ controller.rs (utterance lifecycle)  replay.rs
│  │     ├─ postproc/  assemble.rs  fa_normalize.rs  fillers.rs  dictionary.rs  pipeline.rs
│  │     ├─ history/   repo.rs
│  │     └─ settings/  schema.rs  limits.rs (all limits in one place)
│  ├─ saykey-fix/                                  # tinyfix port: tract (default), ort (feature)
│  ├─ saykey-platform/                             # trait Platform {hotkey, inject, clipboard, focus, hud}
│  │  └─ src/ windows/ (hook.rs, inject.rs, clipboard.rs, uipi.rs, hud_window.rs)  linux/  macos/
│  └─ saykey-cli/                                  # bench, fixtures, golden tests, LID eval
├─ apps/desktop/
│  ├─ src-tauri/  src/{main.rs, commands/, state.rs, tray.rs, windows.rs}  tauri.conf.json  capabilities/
│  └─ src/
│     ├─ app/                (routes, providers)
│     ├─ features/onboarding/ hud/ settings/{general,hotkey,microphone,languages,text,dictionary,insertion,history,privacy,advanced,about}/
│     └─ shared/{ui (shadcn), ipc (generated types + zod), i18n, hooks}
├─ catalog/catalog.json                            # pinned HF revision + hashes, embedded at build
├─ fixtures/audio/{en,fa,de}/  fixtures/golden/tinyfix/
├─ docs/adr/  docs/architecture.md
└─ .github/workflows/ ci.yml  release.yml  license-audit.yml
```

---

## 2. TinyASR + TinyLID pack architecture

### 2.1 Catalog & manifest schema

The catalog ships embedded in the binary and is pinned to one Hugging Face revision. It changes only through app releases, so there is no remote catalog and no supply-chain surface.

```jsonc
{
  "schema": 1,
  "catalogVersion": "2026.12.1",
  "source": { "repo": "TelegramMessenger/TinyASR", "revision": "<git-sha>" },   // [V]
  "artifacts": [
    { "id": "asr/en-fa", "kind": "asr", "file": "en-fa.tzf.gz", "langs": ["en","fa"],
      "gz":  { "bytes": 30100000, "sha256": "…" },
      "raw": { "bytes": 0, "sha256": "…" },          // filled in Phase 0
      "ramMiB": 44, "wer": { "en": null, "fa": null },  // per-lang WER if published [V]
      "dedicated": false, "license": "<spdx> [V]" },
    { "id": "asr/fa",  "kind": "asr", "file": "fa.tzf.gz",  "langs": ["fa"], "wer": {"fa": 5.5}, "dedicated": true, … },
    { "id": "asr/fr-de", "kind": "asr", "file": "fr-de.tzf.gz", "langs": ["fr","de"], … },
    { "id": "vad/silero", "kind": "vad",  "file": "silero_vad.onnx.gz", "required": true, … },
    { "id": "para/tinypar", "kind": "para", "file": "tinypar.tpar.gz", "required": true, … },
    { "id": "lid/tinylid", "kind": "lid",  "file": "tinylid.bin.gz", "langs": ["…78…"], "required": true, … },
    { "id": "fix/tinyfix", "kind": "fix",  "url": "<tinyfix release>", "langs": ["en"], "optional": true, … }
  ],
  "langAliases": { "fa": ["pes","prs"] }               // ASR↔LID code mapping [V]
}
```

The local state lives in `installed.json`: `{ artifactId: { revision, rawPath, rawSha256, verifiedAt } }`.

### 2.2 Download, verify and install

1. Download `https://huggingface.co/<repo>/resolve/<revision>/<file>` to `models/.tmp/<file>.part`. Downloads resume with HTTP Range, run at most 2 at a time, and retry with exponential backoff (max 5). Free disk space is checked first.
2. Hash the gz stream while downloading and compare it with `gz.sha256`. On a mismatch, delete the file and retry once, then report an error.
3. Decompress the stream to `.tzf` while hashing, and compare with `raw.sha256`. Then rename atomically to `models/<revision>/<name>.tzf` and delete the `.gz`.
4. Packs are stored uncompressed so that a load is a single file read with no gunzip on the hot path. This costs about 1.3× disk.
5. On startup, check only size and mtime. A full re-hash runs from Settings → Models → "Verify".

### 2.3 Set-cover selection

The input is the user's languages `L` and the ASR packs `P`. Filter `P` to packs that cover at least one language in `L`; in practice that leaves 10 or fewer, so all subsets can be enumerated.

```
for S in subsets(candidates) where ⋃langs(S) ⊇ L:
    route[l] = argmin_{p∈S, l∈p} (wer[p][l] ?? (dedicated(p)? 0 : 1) , rawBytes(p))
    drop S if some p∈S serves no l in route           // no dead packs
    cost(S) = ( |S|,                                   // 1. fewest packs (RAM, routing risk)
                Σ_l q(route[l], l),                    // 2. quality: WER (rounded 0.5pt); unknown → dedicated=0 / multi=1
                Σ_p gzBytes(p) )                       // 3. smallest download
pick lexicographic min; tie → catalog order
```

With the "Prefer quality" setting (off by default), keys 1 and 2 swap places.

A pack's `Session` receives only `langs(p) ∩ L`. For example, `en-ru-uk` serving English never gets Russian or Ukrainian.

**Worked examples.** Sizes are as given. The existence of `en`, `de` and `en-de` is still **[V]**.

| L        | If mono/`en-de` packs exist                                                                                                         | If they don't (known packs only)                                                                                    | Routing                                                                                                                     |
| -------- | ----------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------- |
| en       | `en` (dedicated)                                                                                                                    | `en-fa` 30.1 MB. It beats `en-es-it-pt` 32.2 and `en-ru-uk` 33.4 on size, all quality keys being unknown and equal. | en → pack, session langs `[en]`                                                                                             |
| en+fa    | `en-fa` 30.1 MB. One pack beats `en` + `fa`.                                                                                        | `en-fa` 30.1 MB                                                                                                     | One pack, so switching happens inside the pack. "Prefer quality" gives `en-fa` + `fa` = 65.9 MB, with fa → `fa` (5.5% WER). |
| en+fa+de | `en-fa` + `de` (or + `en-de`), 2 packs. Size decides between them; with `en-de`, en routes to whichever pack has the better en WER. | `en-fa` + `fr-de` = **62.4 MB**                                                                                     | en, fa → `en-fa` (session `[en,fa]`); de → `fr-de` (session `[de]`). Switching is cross-pack.                               |
| fa       | `fa` 35.8 MB                                                                                                                        | `fa` 35.8 MB. The quality key (5.5% dedicated) beats `en-fa` 30.1 on size.                                          | `[fa]`                                                                                                                      |
| de       | `de`, else `en-de`                                                                                                                  | `fr-de` 32.3 MB                                                                                                     | session `[de]`                                                                                                              |

### 2.4 Loading & RAM residency

- `Models::load(Files{asr, vad})` borrows bytes. **[V]** Check whether `Models` copies or borrows. If it borrows, `ResidentPack` owns `Arc<[u8]>` plus `Models` through `self_cell`. If it copies, the buffer is dropped right after loading.
- The following are shared and always resident: silero VAD (passed into every `Files`), tinylid (`lid::Model::from_bytes` + `set_vad`), and tinypar (`set_para` on each `Models`). Together they are about 10–15 MB **[V]**.
- Threads: `set_threads(4)`, which is 4 of the 6 P-cores. On battery, use `low_cpu = true` and 2 threads. One `Models` serves many sessions, so dual-running two sessions does not duplicate RAM.
- Residency policies (Settings → Languages & Models):
  - **Keep all loaded** (default on machines with ≥ 16 GB): every selected pack stays resident, about 40–46 MB each.
  - **Low memory:** only the most recently used pack stays resident. Other packs load on demand; audio is buffered meanwhile, so only the preview is delayed. Everything unloads after 5 minutes idle. The target is a cold load under 150 ms from NVMe **[V: Models::load time]**.

### 2.5 Real-time flow (one utterance)

```
hotkey down ─► open WASAPI ─► 16k f32 frames ─► UtteranceRing (whole utterance, cap 5 min)
                                     │
                                     ├─► S0 = Session(P_prior, langs∩L, start_lang=prior_lang)   ← preview starts immediately
                                     │        prior = per-foreground-app last language, else global last-used
                                     └─► LID accumulator (lid.speech() frames only)
at ≥1.0 s speech (or at release if 0.5–1.0 s): probs = lid.predict(speech)
     fold sisters into L members (prs→fa, …) → restrict(probs, L) → (top1,p1),(top2,p2)
     blend with app prior: p ∝ p_lid^0.8 · prior^0.2
decide:
  pack(top1)==P0                    → KEEP (in-pack lang choice left to Session; Event::Language updates chip)
  pack(top1)!=P0 ∧ p1≥0.80 ∧ p1−p2≥0.30 → SWITCH: S1 = Session(pack(top1)); replay ring into S1
                                        (1–2 s audio at 50–150× ≈ 10–40 ms); drop S0; HUD crossfades preview
  else (ambiguous across packs)     → DUAL-RUN S0+S1 (max 2), re-run LID at 2 s and 3 s cumulative;
                                        at finish: LID on first_30s decides; tie → P0
manual pin (tray/HUD chip or Shift-tap while holding) overrides LID entirely
```

- **In-pack switch** (for example en ↔ fa in `en-fa`): no restart. The Session picks the language by mean token log-probability and may emit `Event::Language`. Code-switching inside a sentence works as well as the pack supports it.
- **Cross-pack switch** (for example en ↔ de when `fr-de` is used): one language per utterance. The losing session is discarded. Words mixed across packs are a documented limitation.
- **Short utterances:** with < 0.5 s of speech, skip LID and use P0. With no speech at all, the HUD shows "No speech" and nothing is inserted.

### 2.6 Event → HUD / insert mapping

| Event                                            | Controller                                                                                      | HUD                                                                                                         | Insert                                                                    |
| ------------------------------------------------ | ----------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| `Partial{open, tail}`                            | Keeps the latest (open, tail) pair; throttled to 30 Hz                                          | `committed` (solid) + `open` (solid, 80% opacity) + `tail` (grey italic) **[V: exact open/tail semantics]** |                                                                           |
| `Commit(words)`                                  | Appends to `committed`                                                                          | Text becomes solid                                                                                          | Insertion happens on release; "type while speaking" is a later option     |
| `Language(l)`                                    | Records `l` and updates the per-app prior                                                       | Language chip changes                                                                                       | Chooses the post-processing language                                      |
| `Eou{at,p}`                                      | Hands-free mode only: finish when `p ≥ 0.85` and trailing silence ≥ the setting (default 1.5 s) | Subtle "…"                                                                                                  | Triggers finish                                                           |
| `Replace(words)` (at `finish()`, tinypar loaded) | Replaces `committed` with the final punctuated text                                             | Brief final-text flash                                                                                      | **This text is inserted.** Without tinypar, the commits are used.         |

Words are assembled with `Word.join` (`join` means attach with no leading space). This is needed for Persian clitics and punctuation.

### 2.7 Latency budget (reference laptop, utterance ≤ 10 s)

| Segment                                                      | Target (p95)                                                                       |
| ------------------------------------------------------------ | ---------------------------------------------------------------------------------- |
| Key down → HUD visible (pre-created hidden window)           | ≤ 50 ms                                                                            |
| Key down → mic capturing                                     | ≤ 80 ms (audio from key-down is kept; the 250 ms hold threshold never drops audio) |
| Speech onset → first partial                                 | ≤ 350 ms                                                                           |
| LID decision + cross-pack replay                             | at 1.0 s of speech + ≤ 40 ms                                                       |
| Key up → capture stop (release tail, keeps the last phoneme) | 100 ms                                                                             |
| `finish()` + tinypar `Replace`                               | ≤ 70 ms                                                                            |
| Post-processing (+ tinyfix when on)                          | ≤ 5 ms (+ ≤ 15 ms)                                                                 |
| Paste injection                                              | ≤ 40 ms                                                                            |
| **Key up → text in target**                                  | **≤ 250 ms typical, ≤ 300 ms p95**                                                 |

---

## 3. Post-processing pipeline (strict order)

1. **Assemble.** Build the text from `Replace`, or from the commits, using `join`. Apply Unicode NFC.
2. **Language tag.** Use the utterance language from `session.lang()`. Every later step is gated on it.
3. **Persian normalization** (fa only, on by default):
   - `ي/ى→ی`, `ك→ک`. Strip tatweel U+0640.
   - Insert ZWNJ in `می/نمی` + verb, `ها/های/تر/ترین` suffixes, using a conservative rule list with tests.
   - Map `? ; ,` to `؟ ؛ ،`.
   - Optionally convert digits to `۰–۹` (off by default).
   - Remove spaces before punctuation.
4. **Filler cleanup** (on by default):
   - Per-language lists: en `um, uh, er, hmm`; de `äh, ähm, öhm`; fa `اِم، اوم، اِ`.
   - Collapsing repeated words ("the the") is a separate setting and off by default.
   - Afterwards, re-fix capitalization of the first word and spacing.
5. **Spoken commands** (off until the user sets phrases):
   - Delete the last sentence. Runs right after step 1, so no later step can change the phrase.
   - Cancel the recording, when the phrase is the last thing said. Handled by the controller, not here.
   - Later (Phase 2+): "new line / neue Zeile / خط جدید" → `\n`.
6. **tinyfix** (en only, off by default, ≤ 15 ms). Dictionary terms are **masked** first so they are never "corrected".
7. **User dictionary** (last, so the user always wins): longest match first, whole word, per-language or any, with case options.
8. **Final formatting:** optional trailing space (on by default). No bidi control characters are inserted.

---

## 4. UI/UX

### 4.1 Onboarding (target ≤ 90 s, 5 steps, shadcn `Card` + `Progress` stepper)

1. **Microphone (≈10 s):** device `Select` with a live level meter. Windows privacy hints appear if the device is blocked.
2. **Languages (≈15 s):**
   - Language chips are preselected from the OS UI language and `GetKeyboardLayoutList`. A Persian or German layout pre-checks fa or de.
   - A card shows the computed plan, for example "2 packs · 62 MB · ~95 MB RAM".
   - The **download starts as soon as the user clicks Continue** and runs in the background through the following steps.
3. **Hotkey (≈15 s):** "Hold Ctrl+Win and speak. Tap it for hands-free." A live chord recorder offers to change it, with conflict warnings.
4. **Try it (≈40 s):** an in-app practice textarea with a real HUD and streaming. If the pack is still downloading, a progress bar is shown and the step continues automatically when it finishes. Success requires one correct insertion.
5. **Done (≈10 s):** start with Windows (`Switch`, on), a tray location hint, and a link to Privacy ("Nothing leaves this PC").

### 4.2 HUD (non-activating pill)

- **Window:**
  - Tauri: transparent, undecorated, always on top, skip taskbar, not focusable.
  - On the raw HWND: `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST`, and `WM_MOUSEACTIVATE → MA_NOACTIVATE` so the ✕ button can be clicked without stealing focus.
  - Placement: bottom-centre of the monitor that holds the foreground window, 16 px above the taskbar. It can be moved to the top.
- **Layout:** `[● waveform] [preview text, max 2 lines, head-ellipsis] [lang chip] [✕]`. The waveform shows 20 ms RMS bars at 30 fps.
- **RTL:** when the language is fa, the preview uses `dir="rtl"` with the Vazirmatn font; otherwise `dir="auto"`.

| State               | Visual                                                       | Exit                       |
| ------------------- | ------------------------------------------------------------ | -------------------------- |
| Hidden              |                                                              | chord down                 |
| Listening           | Red dot, live waveform, chip "…" while LID runs              | speech / release / Esc     |
| Previewing          | Streaming text; chip shows the language (pulses on a switch) | release / Eou (hands-free) |
| Locked (hands-free) | Lock icon, "Tap Ctrl+Win to finish"                          | chord tap / Eou / Esc      |
| Processing          | Spinner (usually < 300 ms)                                   | inserted / error           |
| Inserted            | ✓ for 400 ms, then fade                                      | → Hidden                   |
| Copied fallback     | "Copied. Press Ctrl+V" (UIPI, or no target), 2.5 s          | → Hidden                   |
| Cancelled           | "Cancelled", 600 ms                                          | → Hidden                   |
| No speech           | "No speech detected", 1 s                                    | → Hidden                   |
| Error               | "Mic unavailable" / "Model missing"; click opens Settings    | → Hidden                   |

### 4.3 Hotkey state machine (WH_KEYBOARD_LL, default Ctrl+Win)

**Hook thread.** The hook runs on a dedicated thread with `SetWindowsHookExW` and a `GetMessage` pump. The callback must stay trivial: update a bit-state, `try_send` on a channel, and return in under 1 ms. If a callback exceeds `LowLevelHooksTimeout`, Windows removes the hook silently. Events with `LLKHF_INJECTED` are ignored. The hook is re-installed on session unlock and resume (`WTSRegisterSessionNotification`, power broadcast).

```
Idle ──chord complete (Ctrl+Win down, no other key)──► Armed{t0}: start capture, show HUD
Armed ──other non-modifier key (e.g. Ctrl+Win+D)──► Abort (silent, discard; it's a system shortcut)
Armed ──chord released, t<250 ms──► HandsFree (toggle)
Armed ──t≥250 ms──► Holding
Holding ──Space (swallowed)──► HandsFree (lock)
Holding ──chord released──► Finishing
HandsFree ──chord tap │ Eou(p≥0.85, silence≥1.5 s) │ max 5 min──► Finishing
Holding/HandsFree/Armed ──Esc (swallowed only here)──► Cancelled ──► Idle
Holding ──Shift tap (swallowed)──► cycle pinned language (Auto→en→fa→de→Auto)
Finishing ──inserted/fallback──► Idle   (a new chord during Finishing starts a new recording; inserts are serialized)
```

- **Start-menu suppression:** before Win is released, inject a masked dummy key (VK `0xFF`, the "menu mask" technique) so that Ctrl+Win does not open Start.
- The hold threshold can be set from 150 to 500 ms. Modes: hold+tap (default), hold only, toggle only.
- Single-key bindings (Right Alt, F13–F24) are supported. Mouse X-buttons via `WH_MOUSE_LL` come in Phase 2.
- Optional (off by default): hold the left and right mouse buttons together to talk. A lone right press is held back for up to 100 ms and then replayed. The mouse hook is installed only while the option is on.

### 4.4 Insertion (Windows)

1. **Target.** Use the current foreground HWND at insert time. If it is Saykey itself or the desktop, use the clipboard fallback.
2. **UIPI.** Get the target PID, then `OpenProcess(QUERY_LIMITED)`, then `TokenIntegrityLevel`. If the target's level is higher than Saykey's, copy to the clipboard and show "Copied. Press Ctrl+V (app is elevated)". Saykey always runs at medium integrity because the installer is per-user.
3. **Method** (per-app rules table, default Auto): **Paste** for anything longer than 1 character; **Type** (SendInput Unicode) where a per-app rule says so or the clipboard cannot be opened.
4. **Clipboard-preserving paste:**
   - `OpenClipboard`: up to 10 retries, 10 ms apart.
   - Snapshot every format with `EnumClipboardFormats`, copying each handle's data. Delayed-render and owner-display formats are skipped. If the snapshot exceeds 32 MB, Saykey does not restore and logs a warning.
   - `EmptyClipboard`, then set:
     - `CF_UNICODETEXT`
     - `ExcludeClipboardContentFromMonitorProcessing` (any data)
     - `CanIncludeInClipboardHistory = 0` (DWORD)
     - `CanUploadToCloudClipboard = 0` (DWORD)
   - Wait until Ctrl, Win, Shift and Alt are physically up, up to 150 ms. If they are still down, send synthetic key-ups.
   - `SendInput` Ctrl↓ V↓ V↑ Ctrl↑.
   - After 250 ms (configurable from 100 to 1000 ms), restore the snapshot only if `GetClipboardSequenceNumber` shows nobody else wrote to the clipboard in between.
5. **Unicode typing:** `KEYEVENTF_UNICODE` per UTF-16 unit, in batches of 64, with `\n` sent as `VK_RETURN`. It does not depend on the keyboard layout, so Persian works with any layout.

### 4.5 Tray

- **Icon states:** idle, recording (red), downloading (progress ring), paused, error.
- **Menu:**
  - Status line: "Ready · en fa de"
  - Language ▸ Auto / en / fa / de (radio)
  - Microphone ▸
  - Paste last transcript
  - Copy last
  - History…
  - Settings…
  - Pause hotkey
  - Check for updates
  - Quit
- **Left-click** opens Settings.

### 4.6 Settings (single window, created on demand and **destroyed on close** to free WebView memory)

shadcn `Sidebar` navigation. Each page is a feature folder in `features/settings/<page>`.

| Page               | Components                                                                                                                                                                                                                                          |
| ------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| General            | `Switch` start with Windows / launch hidden / sounds; `RadioGroup` HUD position; `Select` theme                                                                                                                                                     |
| Hotkey             | Chord recorder (`Input` + `Kbd`); `Slider` hold threshold; `RadioGroup` mode; `Switch` Eou auto-stop + `Slider` silence; conflict `Alert`                                                                                                           |
| Microphone         | `Select` device; level `Progress`; "Test" `Button`; `Switch` keep mic warm (off; privacy)                                                                                                                                                           |
| Languages & Models | Multi-select `Command` combobox with `Badge`s; plan `Card` (packs, MB, RAM); `Switch` prefer quality; pack `Table` (status, `Progress`, download/remove/verify `Button`s); `RadioGroup` residency; `Slider` LID confidence (advanced `Collapsible`) |
| Text & Cleanup     | `Switch` tinypar punctuation, fillers, stutter collapse, Persian normalization (+ `Checkbox` digits/ZWNJ/punctuation), tinyfix ("English, experimental, 3.4 MB"), trailing space                                                                    |
| Dictionary         | `Table` + add/edit `Dialog` (from, to, language `Select`, case `Checkbox`); import/export JSON                                                                                                                                                      |
| Insertion          | `RadioGroup` auto/paste/type; `Switch` restore clipboard + `Slider` delay; per-app rules `Table`                                                                                                                                                    |
| History            | Search `Input`, `ScrollArea` list, copy/delete; `Select` retention (off/7d/30d/forever); "Clear all" `AlertDialog`. Audio is never stored.                                                                                                          |
| Privacy            | Statement that all processing is local. `Switch` update checks. Network is used only for model downloads and updates.                                                                                                                               |
| Advanced           | Threads `Slider`, low-CPU on battery `Switch`, beam `Input`, open logs `Button`, diagnostics export                                                                                                                                                 |
| About              | Version, GPL notice and source link, third-party licences (`ScrollArea`)                                                                                                                                                                            |

The UI itself is localized into en, de and fa (RTL layout via `dir` on `<html>`) in Phase 3.

---

## 5. License audit & distribution

### 5.1 Licence matrix

Saykey is GPL-3.0-or-later. `cargo-deny` enforces the allow-list and `cargo-about` plus `license-checker` generate the notices.

| Component                                                                                                          | Licence                                        | Compatible with GPL-3                                 | Action                                                                                  |
| ------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------- | ----------------------------------------------------- | --------------------------------------------------------------------------------------- |
| tinyasr (code)                                                                                                     | GPL-3.0-or-later                               | ✓ (it is the reason Saykey is GPL)                    | Vendor it and keep its notices.                                                         |
| TinyASR packs, tinylid, tinypar (HF weights)                                                                       | **[V] unknown**                                | Data files, but they still need redistribution rights | **Blocker.** If the licence is restrictive, download at runtime only and do not mirror. |
| silero VAD                                                                                                         | MIT                                            | ✓                                                     |                                                                                         |
| tinyfix code / `wrong-word.onnx`                                                                                   | MIT / **[V]**                                  | ✓                                                     |                                                                                         |
| tract                                                                                                              | MIT/Apache-2.0                                 | ✓                                                     |                                                                                         |
| ort + onnxruntime.dll (add-on only)                                                                                | MIT/Apache, MIT                                | ✓                                                     | Adds about 10–15 MB, so it ships only as the optional add-on.                           |
| Tauri, windows-rs, cpal, rubato, rtrb, flate2, sha2, reqwest, rusqlite (SQLite is public domain), self_cell, ts-rs | MIT/Apache/Zlib                                | ✓ (Apache-2.0 is GPLv3-compatible)                    |                                                                                         |
| TLS                                                                                                                | SChannel through `native-tls` (system library) | ✓                                                     | Avoids the OpenSSL-licence question entirely.                                           |
| WebView2 runtime                                                                                                   | Microsoft (system component)                   | System-library exception                              | Not redistributed; Win11 already includes it.                                           |
| React, Radix, shadcn, Tailwind, lucide (ISC), zod                                                                  | MIT/ISC                                        | ✓                                                     |                                                                                         |
| Vazirmatn font                                                                                                     | OFL-1.1                                        | ✓ (bundled as a separate work)                        |                                                                                         |
| Earcons                                                                                                            | CC0                                            | ✓                                                     |                                                                                         |

`deny.toml` allow-list: MIT, Apache-2.0 (incl. LLVM-exception), BSD-2/3, ISC, Zlib, Unicode-3.0, MPL-2.0, CC0-1.0, BSL-1.0, GPL-3.0-or-later. Everything else is denied, including OpenSSL, SSPL, non-commercial and unlicensed crates.

GPL obligations: every release has a public tag, the installer includes LICENSE and THIRD_PARTY_NOTICES, and About links to the exact source commit.

### 5.2 Sizes & RAM (estimates; to be measured in Phase 0 and 1)

| Item                                                                     | Estimate                           |
| ------------------------------------------------------------------------ | ---------------------------------- |
| `saykey.exe` (Rust core + tinyasr + tract, LTO, `opt-level=3`, stripped) | 10–14 MB                           |
| Frontend assets + font subset + earcons                                  | ≈ 1.5 MB                           |
| **NSIS installer** (per-user, WebView2 download bootstrapper, no models) | **≈ 6–8 MB**                       |
| First-run downloads: VAD + LID + para (6.5 MB) + packs                   | en+fa: ≈ 37 MB · en+fa+de: ≈ 69 MB |

| Idle RAM scenario (private working set, all processes)               | Estimate                  |
| -------------------------------------------------------------------- | ------------------------- |
| Core process without packs (+ VAD/LID/para)                          | 25–40 MB                  |
| Each resident pack                                                   | +40–46 MB                 |
| Hidden persistent HUD WebView2 (browser, GPU and renderer processes) | +60–100 MB                |
| Settings window open                                                 | +30–60 MB, freed on close |
| **en+fa, keep loaded**                                               | **≈ 130–185 MB**          |
| **en+fa+de, keep loaded**                                            | **≈ 175–230 MB**          |
| Low-memory mode after idle unload                                    | ≈ 90–140 MB               |
| Phase 5 option: native DirectWrite HUD (no WebView at idle)          | −60–100 MB                |

Idle CPU is about 0%: the mic is closed, the hook only does bit-checks, and there are no timers apart from a 5-minute residency tick.

### 5.3 Signing & updates

- **Signing:** apply to the SignPath Foundation (free code signing for OSS, built from GitHub Actions) in Phase 1. The fallback is Azure Artifact/Trusted Signing **[V: eligibility]**. Until signing is in place, SmartScreen warnings are documented.
- **Updates:** `tauri-plugin-updater` with a minisign key, and `latest.json` plus signed NSIS artifacts on GitHub Releases. Channels are stable and beta. Model updates arrive only through new app releases.
- **Distribution:** GitHub Releases, `winget` manifest, Scoop bucket. Linux later as AppImage and Flatpak; macOS later as a notarized DMG.

---

## 6. Phased build plan

| Phase                              | Duration    | Scope                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | Exit criteria (all measured on the reference laptop)                                                                                                                                                                                                                                                                                                                                |
| ---------------------------------- | ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **0: Spikes**                      | 1.5 wk      | **S1** tinyasr in the workspace (pinned SHA, Rust ≥ 1.85, MSVC). Measure RTF, `Models::load` ms, RAM per pack, thread scaling. Confirm the `Files` lifetime, sample rate, `chunk_ms`, `open`/`tail`/`Replace` semantics and language-code names. **S2** Inventory the HF repo: do `en`/`de`/`en-de` exist, record hashes and sizes, per-language WER, and **weights licence**. **S3** LID eval on a 60-clip personal set (20 en, 20 fa, 20 de, 1–6 s, laptop mic) at 0.5/1.0/1.5 s, restricted to {en,fa,de}. **S4** Win32: hook + Start-menu mask, Esc swallow, clipboard exclusion (check Win+V history), Persian Unicode typing, UIPI with elevated Notepad, across a 10-app matrix (Notepad, Word, Chrome, Edge, VS Code, Windows Terminal, Telegram, Slack, Outlook, Notion). **S5** Tauri HUD: no focus steal while showing or clicking ✕; show latency; RTL rendering. **S6** tract loads `wrong-word.onnx` (go/no-go). | Go/no-go doc with numbers and ADRs 001–008. **LID ≥ 95% at 1.0 s**; tinyasr ≥ 50× RT with 4 threads; pack load ≤ 150 ms; HUD never steals focus in 10/10 apps; clipboard never appears in Win+V history; weights licence known.                                                                                                                                                     |
| **1: Windows MVP**                 | 4 wk        | Scaffold (ts-clean-starter + Rust gates + CI); catalog, selection, download/verify, keep-loaded residency; audio pipeline; streaming Session; LID keep/switch/replay; HUD; hotkey state machine (hold/tap/Esc); paste, typing fallback, UIPI; tray; onboarding; Settings (General, Hotkey, Microphone, Languages & Models, Insertion, About); post-processing steps 1–4 + 8; per-user NSIS (unsigned beta)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | Key-up → inserted **p95 ≤ 300 ms**; key-down → HUD ≤ 60 ms; WER on the personal set within 1.0 pt of the offline `Transcription` baseline; cross-pack routing ≥ 95% correct; 10-app matrix passes; clipboard restored correctly in 200/200 loop trials; idle RAM ≤ 230 MB (en+fa+de); median onboarding ≤ 90 s (5 testers); lint, typecheck, clippy, tests and cargo-deny all green |
| **2: Quality & features**          | 3 wk        | Dual-run for ambiguous LID; per-app language prior; manual pin and Shift-cycle; hands-free (Space lock, Eou auto-stop); dictionary; history (SQLite + retention); Text & Cleanup page; tinyfix tract port + golden suite; low-memory mode; earcons; mouse-button hotkeys                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | tinyfix **≥ 99.5% identical output to tinyfix-hotkey v1.5.0** on the golden corpus, p95 < 15 ms; LID routing ≥ 97% with priors; Persian normalization suite (≥ 200 cases) 100%; no regression in the Phase 1 numbers                                                                                                                                                                |
| **3: v1.0 Windows release**        | 2 wk        | SignPath signing; updater and channels; winget/Scoop; UI i18n (en/de/fa RTL); accessibility (keyboard navigation, screen-reader labels); diagnostics export; docs site; THIRD_PARTY_NOTICES automated in CI                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | Signed installer passes SmartScreen; auto-update e2e 0.9 → 1.0 works; Defender and VirusTotal clean (submit false positives); 2-week beta with crash-free sessions ≥ 99.5%                                                                                                                                                                                                          |
| **4: Linux**                       | 3–4 wk      | `saykey-platform/linux`. X11: XInput2 hotkeys + XTest. Wayland: xdg-desktop-portal GlobalShortcuts + RemoteDesktop/`wtype` fallback; layer-shell HUD; PipeWire through cpal; AppImage + Flatpak                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | Works on GNOME (Wayland), KDE (Wayland) and X11; documented fallbacks where portals are missing                                                                                                                                                                                                                                                                                     |
| **5: macOS + optional native HUD** | 3 wk + 2 wk | CGEventTap (Accessibility permission), non-activating `NSPanel` HUD, pasteboard `org.nspasteboard.ConcealedType`/`TransientType`, notarization. Optional DirectWrite HUD on Windows (ADR, driven by RAM numbers).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | Notarized DMG; onboarding handles the permission flow; native HUD saves ≥ 60 MB idle on Windows                                                                                                                                                                                                                                                                                     |

Total to a Windows v1.0: about 10.5 weeks.

---

## 7. Top risks / verify before Phase 1

| #   | Risk                                                                                                                                              | Impact                                                             | Mitigation / verification                                                                                                                                         |
| --- | ------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1   | **Licence of the HF weights** (packs, tinylid, tinypar) differs from the GPL code licence or is missing                                           | Could block distribution                                           | S2 first. If it is restrictive, download at runtime from HF only, never mirror, and show the licence in onboarding.                                               |
| 2   | **No** `de` **or** `en-de` **pack**                                                                                                               | German always costs a second pack (`fr-de`) and cross-pack routing | The selection algorithm already handles this (62.4 MB plan). Measure `fr-de` German WER on the personal set.                                                      |
| 3   | **LID at 1 s on accented en/fa/de** is below 95%                                                                                                  | Wrong pack, so the transcript is garbage                           | Personal-set threshold in S3; per-app prior; dual-run; manual pin; replay means a late switch costs only about 40 ms                                              |
| 4   | **tinyasr 0.1.0 churn** (API, `Files` lifetime, `Partial` semantics)                                                                              | Rework                                                             | Vendor at a pinned SHA; isolate behind the `AsrEngine` trait; upgrade only with the fixture suite green. Edition 2024 needs Rust ≥ 1.85 in `rust-toolchain.toml`. |
| 5   | **AV/SmartScreen flags** on an unsigned app using an LL hook and SendInput                                                                        | Users can't install it                                             | Sign from the first public beta (SignPath); no packers or obfuscation; submit to Microsoft as a false positive                                                    |
| 6   | **Ctrl+Win side effects** (Start menu, Ctrl+Win+D/←/→/C) and silent hook removal                                                                  | Broken hotkey                                                      | Menu-mask key; abort on any extra key; callback < 1 ms; re-hook on unlock and resume; selftest in Settings                                                        |
| 7   | **Clipboard races** (clipboard managers, RDP, delayed-render formats, slow Electron reads)                                                        | Clipboard lost, or stale text pasted                               | Sequence-number check, configurable restore delay, size cap, per-app "Type" rule                                                                                  |
| 8   | **WebView2 RAM** undermines the "lightweight" claim                                                                                               | Perception                                                         | Settings window destroyed on close; low-memory mode; native HUD ADR in Phase 5; publish measured numbers                                                          |
| 9   | **tract op coverage** for `wrong-word.onnx`                                                                                                       | tinyfix delayed                                                    | S6 go/no-go; `ort` fallback add-on; the feature is optional and off by default                                                                                    |
| 10  | **Persian edge cases** (ZWNJ rules over-applied, bidi in HUD/tray, ASR↔LID code mismatch such as `fa`/`pes`)                                      | Visible text errors                                                | Conservative rule list with ≥ 200 tests; `langAliases` in the catalog; RTL test pages                                                                             |
| 11  | **Engine expects a sample rate or chunk size other than assumed**                                                                                 | Accuracy loss                                                      | Confirm in S1; resampler and chunker are driven by `chunk_ms()`                                                                                                   |
| 12  | **Tauri v2 specifics** (non-focusable transparent window, plugin APIs) were **not re-checked against current Tauri docs** while writing this plan | Small config rework                                                | Confirm in S5; raw-HWND style patching is the fallback regardless                                                                                                 |

**Phase 1 gate checklist:** S1–S6 done with numbers recorded; weights licence known; pack inventory and hashes committed to `catalog.json`; LID ≥ 95% at 1.0 s; HUD focus test 10/10; clipboard exclusion verified; ADRs merged (engine trait, residency, LID decision policy, insertion strategy, HUD tech, TLS choice, catalog pinning, licence policy).
