// Writes THIRD_PARTY_NOTICES.md: the licences of the Rust crates, the bundled npm packages and the font.
// Needs cargo-about, and a UI build (pnpm --filter @apps/desktop build:web).
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";

const OUTPUT = "THIRD_PARTY_NOTICES.md";
const APP = "apps/desktop";

// cargo-about refuses to write to a pipe under PowerShell, so it goes through the output file.
execFileSync(
  "cargo",
  ["about", "generate", "--fail", "-m", `${APP}/src-tauri/Cargo.toml`, "-o", OUTPUT, "about.hbs"],
  { stdio: "inherit" },
);
const crates = readFileSync(OUTPUT, "utf8");
const packages = readFileSync(`${APP}/dist/.vite/license.md`, "utf8");
const font = readFileSync(`${APP}/node_modules/@fontsource-variable/vazirmatn/LICENSE`, "utf8");

writeFileSync(
  OUTPUT,
  `# Third-party notices\n\nSaykey is GPL-3.0-or-later and includes the software below.\n\n${crates}\n# User interface\n\n${packages}\n# Vazirmatn font\n\n${font}`,
);
