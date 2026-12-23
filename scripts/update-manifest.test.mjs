import assert from "node:assert/strict";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { after, before, test } from "node:test";
import { buildManifest } from "./update-manifest.mjs";

const SIGNED = [
  "Sayra-windows-x64-setup.exe",
  "Sayra-linux-x64.AppImage",
  "Sayra-macos-universal.app.tar.gz",
];
let directory;

before(async () => {
  directory = await mkdtemp(path.join(tmpdir(), "sayra-manifest-"));
  await Promise.all(SIGNED.map((f) => writeFile(path.join(directory, `${f}.sig`), `sig ${f}\n`)));
});

after(() => rm(directory, { recursive: true, force: true }));

test("lists every system with its signature and the tag's download link", async () => {
  const manifest = await buildManifest(directory, "v1.2.3");
  assert.equal(manifest.version, "1.2.3");
  assert.deepEqual(manifest.platforms["darwin-aarch64"], manifest.platforms["darwin-x86_64"]);
  assert.deepEqual(manifest.platforms["windows-x86_64"], {
    signature: "sig Sayra-windows-x64-setup.exe",
    url: "https://github.com/Aryan-mor/sayra/releases/download/v1.2.3/Sayra-windows-x64-setup.exe",
  });
});

test("fails when a signature is missing", async () => {
  await rm(path.join(directory, `${SIGNED[0]}.sig`));
  await assert.rejects(buildManifest(directory, "v1.2.3"), { code: "ENOENT" });
});
