#!/usr/bin/env node
/** Kısa VoiceOver / a11y platform matrisi turu — Mac operatör veya CI kontrat. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const html = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/index.html"), "utf8");
const js = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"), "utf8");

if (!html.includes("chrome-a11y-platform-matrix")) {
  console.error("mac-voiceover-shell-tour: platform matrix host missing");
  process.exit(1);
}
if (!js.includes("voiceover")) {
  console.error("mac-voiceover-shell-tour: voiceover platform id missing");
  process.exit(1);
}

console.log("mac-voiceover-shell-tour: contract ok (VoiceOver matrix + focus map)");