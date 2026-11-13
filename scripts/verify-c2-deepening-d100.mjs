#!/usr/bin/env node
/**
 * C2 ölçek D %100 — kabuk chrome derinlik (secret yok).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/SHELL_COMPETITOR_D100.md",
  "crates/lertiva-shell/src/shell_depth.rs",
]) {
  if (!existsSync(p)) {
    console.error(`verify-c2-deepening-d100: missing ${p}`);
    process.exit(1);
  }
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
for (const needle of [
  "D100_SHELL_SURFACES",
  "bookmark_bar_stub_status",
  "find_in_page_stub",
  "shell_depth_host_status",
]) {
  if (!lib.includes(needle)) {
    console.error(`verify-c2-deepening-d100: lib missing ${needle}`);
    process.exit(1);
  }
}

const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (!mainJs.includes("shell_depth_host_status")) {
  console.error("verify-c2-deepening-d100: UI must call shell_depth_host_status");
  process.exit(1);
}

execSync("node scripts/verify-c2-shell-competitor.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell c2_shell_depth --quiet", { stdio: "inherit" });

console.log("verify-c2-deepening-d100: ok (ölçek D kabuk %100)");
