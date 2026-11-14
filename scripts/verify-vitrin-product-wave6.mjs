#!/usr/bin/env node
import { readFileSync } from "node:fs";

const manifest = JSON.parse(
  readFileSync("deploy/lertivault-xyz/releases/manifest.json", "utf8"),
);
if (manifest.product?.chromeShellWavesTourStampPr !== 756) {
  console.error("verify-vitrin-product-wave6: chromeShellWavesTourStampPr mismatch");
  process.exit(1);
}
const js = readFileSync("deploy/lertivault-xyz/assets/js/i18n.js", "utf8");
if (
  !js.includes("download.chromeShellWavesTourStamp") ||
  !js.includes("download-chrome-shell-waves-tour-stamp")
) {
  console.error("verify-vitrin-product-wave6: i18n/loadReleases incomplete");
  process.exit(1);
}
const html = readFileSync("deploy/lertivault-xyz/index.html", "utf8");
if (!html.includes('id="download-chrome-shell-waves-tour-stamp"')) process.exit(1);
if (!readFileSync("docs/VITRIN_PRODUCT_WAVE6.md", "utf8").includes("P41")) process.exit(1);
console.log("verify-vitrin-product-wave6: ok");