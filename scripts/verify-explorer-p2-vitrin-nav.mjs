#!/usr/bin/env node
/** P2 — vitrin: example.com must not be treated as local NTP (real iframe HTTPS). */
import { readFileSync } from "node:fs";

const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
const block = mainJs.match(/function usesLocalStartPage\(location\) \{[\s\S]*?\n\}/)?.[0] ?? "";
if (!block) {
  console.error("verify-explorer-p2-vitrin-nav: usesLocalStartPage missing");
  process.exit(1);
}
if (block.includes("example.com") || block.includes("lertivault.xyz")) {
  console.error(
    "verify-explorer-p2-vitrin-nav: example.com/lertivault.xyz must not map to start.html",
  );
  process.exit(1);
}
if (!mainJs.includes("engine-gate-vitrin-iframe") && !mainJs.includes('t("engine-gate-vitrin-iframe")')) {
  console.error("verify-explorer-p2-vitrin-nav: engine gate vitrin iframe copy missing");
  process.exit(1);
}
console.log("verify-explorer-p2-vitrin-nav: ok");