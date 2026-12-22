# 0005: IPC types generated from Rust, and a mock backend

**Status:** accepted

**Decision:** every type that crosses IPC derives `ts_rs::TS`; `cargo test` writes them to
`apps/desktop/src/shared/ipc/generated`. The UI calls Rust only through `call()` and
`subscribe()` with typed command and event maps. Outside Tauri, the same functions load a mock
backend whose fixtures (default settings, limits) are also exported by Rust tests and parsed
with zod schemas typed against the generated types.

**Consequences:** a Rust type change breaks the TypeScript build instead of the running app,
and the whole UI (onboarding, settings, HUD with `hud.html?demo`) can be designed and reviewed
in a browser.
