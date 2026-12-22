import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

const root = fileURLToPath(new URL(".", import.meta.url));
const host = process.env.TAURI_DEV_HOST;

/** Two pages: the settings/onboarding window and the HUD. Port 1420 is what Tauri expects. */
export default defineConfig({
  plugins: [react(), tailwindcss()],
  resolve: { alias: { "@": `${root}src`, "@catalog": `${root}../../catalog` } },
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host ?? false,
    watch: { ignored: ["**/src-tauri/**"] },
  },
  build: {
    target: "es2022",
    license: true,
    rolldownOptions: {
      input: { main: `${root}index.html`, hud: `${root}hud.html` },
    },
  },
  test: { environment: "node" },
});
