#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/MACOS_BETA_SITES.md",
  "docs/MACOS_DESKTOP_BETA.md",
]) {
  if (!existsSync(p)) {
    console.error(`verify-macos-desktop-beta-dbeta4: missing ${p}`);
    process.exit(1);
  }
}

const sites = readFileSync("docs/MACOS_BETA_SITES.md", "utf8");
const count = sites.split("\n").filter((l) => l.includes("https://")).length;
if (count < 10) {
  console.error(`verify-macos-desktop-beta-dbeta4: need >=10 URLs, got ${count}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell dbeta4_macos_beta_sites_minimum -q", {
  stdio: "inherit",
});
execSync("node scripts/verify-b2-shell-e2e.mjs", { stdio: "inherit" });

console.log("verify-macos-desktop-beta-dbeta4: ok");
