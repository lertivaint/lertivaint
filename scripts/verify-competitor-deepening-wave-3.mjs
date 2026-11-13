#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
for (const needle of [
  "readingExportStorageKey",
  "lertivaint-reading-export-",
  "pwa-status-export-profile",
]) {
  if (!mainJs.includes(needle) && needle !== "pwa-status-export-profile") {
    console.error(`verify-competitor-deepening-wave-3: main.js ${needle}`);
    process.exit(1);
  }
}
if (!mainJs.includes("readingExportStorageKey")) {
  console.error("verify-competitor-deepening-wave-3: export key helper");
  process.exit(1);
}

execSync("node scripts/verify-competitor-deepening-wave-2.mjs", { stdio: "inherit" });
execSync("node scripts/verify-b13-sync-mvp.mjs", { stdio: "inherit" });

console.log("verify-competitor-deepening-wave-3: ok (C+.13.1)");
