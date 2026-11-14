#!/usr/bin/env node
import { readFileSync } from "node:fs";

const manifest = JSON.parse(
  readFileSync("deploy/lertivault-xyz/releases/manifest.json", "utf8"),
);
if (manifest.product?.chromeShellWavesSnapshotWavePr !== 764) {
  console.error("verify-vitrin-product-wave10: chromeShellWavesSnapshotWavePr mismatch");
  process.exit(1);
}
const js = readFileSync("deploy/lertivault-xyz/assets/js/i18n.js", "utf8");
if (
  !js.includes("download.chromeShellWavesSnapshotWave") ||
  !js.includes("download-chrome-shell-waves-snapshot-wave")
) {
  console.error("verify-vitrin-product-wave10: i18n/loadReleases incomplete");
  process.exit(1);
}
const html = readFileSync("deploy/lertivault-xyz/index.html", "utf8");
if (!html.includes('id="download-chrome-shell-waves-snapshot-wave"')) process.exit(1);
if (!readFileSync("docs/VITRIN_PRODUCT_WAVE10.md", "utf8").includes("P45")) process.exit(1);
console.log("verify-vitrin-product-wave10: ok");