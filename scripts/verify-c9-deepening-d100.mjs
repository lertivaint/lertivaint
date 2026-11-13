#!/usr/bin/env node
/**
 * C9 ölçek D %100 — web uyumluluk derinlik (secret yok).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/WEB_COMPAT_COMPETITOR_D100.md",
  "crates/lertiva-core/src/web_compat_depth.rs",
  "testdata/web-compat/fixtures.json",
]) {
  if (!existsSync(p)) {
    console.error(`verify-c9-deepening-d100: missing ${p}`);
    process.exit(1);
  }
}

const depth = readFileSync("crates/lertiva-core/src/web_compat_depth.rs", "utf8");
for (const needle of [
  "D100_WEB_SURFACES",
  "c9_web_compat_depth_competitor_gate",
  "web_compat_depth_host_status",
  "D100_CATEGORY_MIN",
]) {
  if (!depth.includes(needle)) {
    console.error(`verify-c9-deepening-d100: depth missing ${needle}`);
    process.exit(1);
  }
}

const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (!mainJs.includes("web_compat_depth_host_status")) {
  console.error("verify-c9-deepening-d100: UI must call web_compat_depth_host_status");
  process.exit(1);
}

execSync("node scripts/verify-c9-web-compat-competitor.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-core c9_web_compat --quiet", { stdio: "inherit" });

console.log("verify-c9-deepening-d100: ok (ölçek D web uyumluluk %100)");
