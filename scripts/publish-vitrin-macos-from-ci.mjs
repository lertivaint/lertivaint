#!/usr/bin/env node
/**
 * CI artefaktından vitrine macOS .dmg yayınla (fetch + stage + deploy opsiyonel).
 */
import { execSync } from "node:child_process";

execSync("node scripts/fetch-vitrin-macos-artifact.mjs", { stdio: "inherit" });
const dmg = execSync('ls dist/*.dmg | head -1', { encoding: "utf8" }).trim();
execSync(`node scripts/stage-vitrin-macos-release.mjs ${JSON.stringify(dmg)}`, {
  stdio: "inherit",
});

if (process.env.LERTIVAULT_SSH) {
  execSync("./scripts/deploy-lertivault-xyz.sh", { stdio: "inherit", env: process.env });
} else {
  console.log("[publish-vitrin-macos] LERTIVAULT_SSH unset — commit/deploy manually");
}