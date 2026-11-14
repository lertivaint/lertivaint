#!/usr/bin/env node
import { readFileSync } from "node:fs";

const manifest = JSON.parse(
  readFileSync("deploy/lertivault-xyz/releases/manifest.json", "utf8"),
);
if (manifest.product?.chromeShellWavesProgramPr !== 771) process.exit(1);
const js = readFileSync("deploy/lertivault-xyz/assets/js/i18n.js", "utf8");
if (!js.includes("download.chromeShellWavesProgram")) process.exit(1);
if (!js.includes("download-chrome-shell-waves-program")) process.exit(1);
if (!readFileSync("docs/VITRIN_PRODUCT_WAVE13.md", "utf8").includes("P50")) process.exit(1);
console.log("verify-vitrin-product-wave13: ok");