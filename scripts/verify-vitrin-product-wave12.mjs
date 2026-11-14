#!/usr/bin/env node
import { readFileSync } from "node:fs";

const manifest = JSON.parse(
  readFileSync("deploy/lertivault-xyz/releases/manifest.json", "utf8"),
);
if (manifest.product?.chromeShellWavesParityWavePr !== 768) process.exit(1);
const js = readFileSync("deploy/lertivault-xyz/assets/js/i18n.js", "utf8");
if (!js.includes("download.chromeShellWavesParityWave")) process.exit(1);
if (!js.includes("download-chrome-shell-waves-parity-wave")) process.exit(1);
if (!readFileSync("docs/VITRIN_PRODUCT_WAVE12.md", "utf8").includes("P47")) process.exit(1);
console.log("verify-vitrin-product-wave12: ok");