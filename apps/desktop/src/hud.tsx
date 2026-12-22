import "@fontsource-variable/vazirmatn";
import "./styles/globals.css";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { HudApp } from "./features/hud/hud-app";

const root = document.getElementById("root");
if (root) {
  createRoot(root).render(
    <StrictMode>
      <HudApp />
    </StrictMode>,
  );
}
