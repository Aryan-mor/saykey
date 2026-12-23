// Writes latest.json, which installed apps read to find the newest release.
// Usage: node scripts/update-manifest.mjs <release-dir> <tag>
import { readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const DOWNLOADS = "https://github.com/Aryan-mor/sayra/releases/download";
const FILES = {
  "windows-x86_64": "Sayra-windows-x64-setup.exe",
  "linux-x86_64": "Sayra-linux-x64.AppImage",
  "darwin-x86_64": "Sayra-macos-universal.app.tar.gz",
  "darwin-aarch64": "Sayra-macos-universal.app.tar.gz",
};

/** Builds the manifest; fails if a system has no signature, as the updater rejects such a file. */
export const buildManifest = async (directory, tag, publishedAt = new Date()) => {
  const platforms = {};
  for (const [platform, file] of Object.entries(FILES)) {
    const signature = await readFile(path.join(directory, `${file}.sig`), "utf8");
    platforms[platform] = { signature: signature.trim(), url: `${DOWNLOADS}/${tag}/${file}` };
  }
  return { version: tag.replace(/^v/, ""), pub_date: publishedAt.toISOString(), platforms };
};

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [directory, tag] = process.argv.slice(2);
  if (!directory || !tag) {
    throw new Error("Usage: update-manifest.mjs <release-dir> <tag>");
  }
  const manifest = await buildManifest(directory, tag);
  await writeFile(path.join(directory, "latest.json"), `${JSON.stringify(manifest, null, 2)}\n`);
}
