#!/usr/bin/env node
import { readFileSync } from "node:fs";

const manifest = JSON.parse(
  readFileSync("deploy/lertivault-xyz/releases/manifest.json", "utf8"),
);
if (!manifest.product?.chromeInertWave?.includes("option-a")) {
  console.error("verify-vitrin-product-wave1: product.chromeInertWave missing");
  process.exit(1);
}
const js = readFileSync("deploy/lertivault-xyz/assets/js/i18n.js", "utf8");
if (!js.includes("download.chromeWave") || !js.includes("chromeInertWave")) {
  console.error("verify-vitrin-product-wave1: i18n/loadReleases incomplete");
  process.exit(1);
}
const html = readFileSync("deploy/lertivault-xyz/index.html", "utf8");
if (!html.includes('id="download-chrome-wave"')) process.exit(1);
console.log("verify-vitrin-product-wave1: ok");