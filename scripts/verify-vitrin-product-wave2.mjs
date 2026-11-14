#!/usr/bin/env node
import { readFileSync } from "node:fs";

const manifest = JSON.parse(
  readFileSync("deploy/lertivault-xyz/releases/manifest.json", "utf8"),
);
if (manifest.product?.chromeA11yWave !== "side-panel-a11y-p32-p35") {
  console.error("verify-vitrin-product-wave2: chromeA11yWave mismatch");
  process.exit(1);
}
if (manifest.product?.chromeA11yWaveClosedPr !== 747) process.exit(1);
const js = readFileSync("deploy/lertivault-xyz/assets/js/i18n.js", "utf8");
if (!js.includes("download.chromeA11yWave") || !js.includes("download-chrome-a11y-wave")) {
  console.error("verify-vitrin-product-wave2: i18n/loadReleases incomplete");
  process.exit(1);
}
const html = readFileSync("deploy/lertivault-xyz/index.html", "utf8");
if (!html.includes('id="download-chrome-a11y-wave"')) process.exit(1);
if (!readFileSync("docs/VITRIN_PRODUCT_WAVE2.md", "utf8").includes("P36")) process.exit(1);
console.log("verify-vitrin-product-wave2: ok");