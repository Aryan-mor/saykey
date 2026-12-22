// Writes THIRD_PARTY_NOTICES.md: the licences of the Rust crates, the bundled npm packages and the font.
// Needs cargo-about, and a UI build (pnpm --filter @apps/desktop build:web).
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";

const MAX_BYTES = 64 * 1024 * 1024;
const APP = "apps/desktop";

const crates = execFileSync(
  "cargo",
  ["about", "generate", "--fail", "--manifest-path", `${APP}/src-tauri/Cargo.toml`, "about.hbs"],
  { encoding: "utf8", maxBuffer: MAX_BYTES },
);
const packages = readFileSync(`${APP}/dist/.vite/license.md`, "utf8");
const font = readFileSync(`${APP}/node_modules/@fontsource-variable/vazirmatn/LICENSE`, "utf8");

writeFileSync(
  "THIRD_PARTY_NOTICES.md",
  `# Third-party notices\n\nSaykey is GPL-3.0-or-later and includes the software below.\n\n${crates}\n# User interface\n\n${packages}\n# Vazirmatn font\n\n${font}`,
);
