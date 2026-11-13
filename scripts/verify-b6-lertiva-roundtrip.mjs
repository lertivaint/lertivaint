#!/usr/bin/env node
/**
 * B6 — Lertiva ürün: auth, desktop round-trip, presign errors.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/LERTIVA_PRODUCT_B6.md",
  "scripts/run-lertiva-roundtrip-smoke.sh",
]) {
  if (!existsSync(p)) {
    console.error(`verify-b6-lertiva-roundtrip: missing ${p}`);
    process.exit(1);
  }
}

const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
const main = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (!html.includes("integration-presign-banner")) {
  console.error("verify-b6-lertiva-roundtrip: missing presign banner in UI");
  process.exit(1);
}
if (!main.includes("updateLertivaPresignBanner") || !main.includes("lertiva-presign")) {
  console.error("verify-b6-lertiva-roundtrip: presign UI wiring");
  process.exit(1);
}

execSync("node scripts/verify-e6-lertiva-integration.mjs", { stdio: "inherit" });
execSync("bash scripts/run-lertiva-roundtrip-smoke.sh", { stdio: "inherit" });

console.log("verify-b6-lertiva-roundtrip: ok");
