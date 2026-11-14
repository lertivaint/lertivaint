#!/usr/bin/env node
import { readFileSync } from "node:fs";

const manifest = JSON.parse(
  readFileSync("deploy/lertivault-xyz/releases/manifest.json", "utf8"),
);
if (manifest.product?.chromeWaveMarkersSyncPr !== 752) {
  console.error("verify-vitrin-product-wave4: chromeWaveMarkersSyncPr mismatch");
  process.exit(1);
}
const js = readFileSync("deploy/lertivault-xyz/assets/js/i18n.js", "utf8");
if (
  !js.includes("download.chromeWaveMarkersSync") ||
  !js.includes("download-chrome-wave-markers-sync")
) {
  console.error("verify-vitrin-product-wave4: i18n/loadReleases incomplete");
  process.exit(1);
}
const html = readFileSync("deploy/lertivault-xyz/index.html", "utf8");
if (!html.includes('id="download-chrome-wave-markers-sync"')) process.exit(1);
if (!readFileSync("docs/VITRIN_PRODUCT_WAVE4.md", "utf8").includes("P39")) process.exit(1);
console.log("verify-vitrin-product-wave4: ok");