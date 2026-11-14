#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const rs = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!rs.includes("fn vitrin_origin")) {
  console.error("verify-faz5-premium-wave: vitrin_origin missing");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!ui.includes("vitrin-update-banner")) {
  console.error("verify-faz5-premium-wave: update banner missing");
  process.exit(1);
}

if (!existsSync("deploy/lertivault-xyz/releases/updater-dev.json")) {
  console.error("verify-faz5-premium-wave: updater-dev.json missing (run render-vitrin-updater-dev.mjs)");
  process.exit(1);
}

const deploy = readFileSync("scripts/deploy-lertivault-xyz.sh", "utf8");
if (!deploy.includes("updater-dev.json")) {
  console.error("verify-faz5-premium-wave: deploy must protect updater-dev.json");
  process.exit(1);
}

execSync("node scripts/render-vitrin-updater-dev.mjs", { stdio: "inherit" });
execSync("node scripts/verify-vitrin-home-sync.mjs", { stdio: "inherit" });
console.log("verify-faz5-premium-wave: ok");