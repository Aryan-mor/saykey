# AGENTS.md

Rules for AI coding agents in Saykey: a Rust workspace (`crates/*`) plus a Tauri v2 app
(`apps/desktop`) whose UI is React 19 + Tailwind v4. pnpm + TypeScript (strict, ESM) + ESLint + Prettier.

## Commands

`pnpm lint` (0 warnings allowed) · `pnpm lint:fix` · `pnpm check-types` · `pnpm test` ·
`pnpm format` · `pnpm format:check` · `pnpm dev` (the app) · `pnpm --filter @apps/desktop dev:web`
(UI only, in a browser, against a mock backend).
Rust: `cargo clippy --workspace --no-deps --all-targets -- -D warnings` · `cargo test --workspace`
(also regenerates the TypeScript IPC types in `apps/desktop/src/shared/ipc/generated`). Use pnpm, never npm or yarn. Monorepo: `pnpm --filter <name> add <pkg>`.

## Before you finish

`pnpm lint`, `pnpm check-types`, `pnpm test`, `pnpm format:check`, clippy and `cargo test` must pass; build too if you touched
build config. Never say "done" before. Never fix a failure by weakening a lint rule or a
tsconfig option.

## Read when it applies

- Adding a file or helper, moving code, refactoring: [docs/rules/structure.md](docs/rules/structure.md)
- Fixing an error or failing build: [docs/rules/debugging.md](docs/rules/debugging.md)

## Code

- ESLint enforces the basics (no `any`, `===`, `??`, no floating promises, exhaustive
  `switch`, no `console.log`). Run `pnpm lint` instead of guessing.
- Small functions with one job, early returns, arrow functions, named exports.
- Imports: the app uses Vite's Bundler resolution: `@/…` for anything outside the current
  folder, extensionless. No barrel `index.ts` files (circular imports give `undefined` at runtime). Type-only
  imports use `type`. Do not sort imports by hand; `pnpm lint:fix` does it.
- Types: branded ids and units (`UserId`, `Cents`) are Zod 4 schemas with `.brand`; infer the
  type with `z.infer`. Parse user input (forms, the URL hash) with `.parse` / `.safeParse`. `noUncheckedIndexedAccess` is on. No `enum` or `namespace`: use unions and `as const`.
- Never disable a lint rule without a reason:
  `// eslint-disable-next-line <rule> -- <why>`. No file-wide disables.

## Comments

- Default: none. Names and small functions explain the code.
- Write one only for something non-obvious (tricky logic, a hidden reason, a security caveat),
  in one or two lines, explaining why, never restating the name or the code.
- Above functions, exports, types and properties use JSDoc (`/** */`), never `//`.
  `//` is only for `TODO` / `TODO!` / `FIXME` and short notes inside a function body.
- A simple function, type or constant gets none: rename instead. Do not mention plans or
  "Part 7".

## Git

Conventional Commits (`feat:`, `fix:`, `refactor:`, `chore:`, ...). Hooks run ESLint and
Prettier on staged files; never use `--no-verify`. Commit `pnpm-lock.yaml` with dependency
changes.

## Project-specific rules

- **IPC types come from Rust.** Structs crossing IPC derive `ts_rs::TS` with `#[ts(export)]`;
  never hand-write their TypeScript. Commands are listed once in
  `apps/desktop/src/shared/ipc/commands.ts` (camelCase; the transport maps to the Rust name),
  events in `events.ts`. Call Rust only through `call()` / `subscribe()`.
- **Limits live in `crates/saykey-core/src/settings/limits.rs`.** The UI reads them from the
  bootstrap (`boot.limits`); settings are clamped by `Settings::sanitized()` on save.
- **Mock backend:** `shared/ipc/mock` answers in a plain browser. Its fixtures
  (`default-settings.json`, `ui-limits.json`) are written by the app crate's tests; keep new
  commands working there too.
- **Features own their folder** (`features/<name>/`), shared UI primitives are in `shared/ui`.
- **Rust:** `thiserror` errors in libraries, no `unwrap()` outside tests, no `unsafe` outside
  `crates/saykey-platform/src/windows` and `src/macos` (AppKit and CoreGraphics need it; Linux does
  not). Platform code is behind `saykey-platform`'s API, with the same functions on every OS. The hook callback must return in well under a millisecond: hand work
  to the dispatcher thread.
- **Licence:** GPL-3.0-or-later. New dependencies must be compatible (`cargo deny check`).
