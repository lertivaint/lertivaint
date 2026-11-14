#!/usr/bin/env node
import { readFileSync } from "node:fs";

const manifest = JSON.parse(
  readFileSync("deploy/lertivault-xyz/releases/manifest.json", "utf8"),
);
if (manifest.product?.chromeShellWavesSnapshotPr !== 762) {
  console.error("verify-vitrin-product-wave9: chromeShellWavesSnapshotPr mismatch");
  process.exit(1);
}
const js = readFileSync("deploy/lertivault-xyz/assets/js/i18n.js", "utf8");
if (
  !js.includes("download.chromeShellWavesSnapshot") ||
  !js.includes("download-chrome-shell-waves-snapshot")
) {
  console.error("verify-vitrin-product-wave9: i18n/loadReleases incomplete");
  process.exit(1);
}
const html = readFileSync("deploy/lertivault-xyz/index.html", "utf8");
if (!html.includes('id="download-chrome-shell-waves-snapshot"')) process.exit(1);
if (!readFileSync("docs/VITRIN_PRODUCT_WAVE9.md", "utf8").includes("P44")) process.exit(1);
console.log("verify-vitrin-product-wave9: ok");