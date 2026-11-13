#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of ["docs/COMPETITOR_REALITY_MATRIX.md", "docs/COMPETITOR_DEEPENING.md"]) {
  if (!existsSync(p)) {
    console.error(`verify-competitor-deepening-wave-1: missing ${p}`);
    process.exit(1);
  }
}

const ext = readFileSync("crates/lertiva-extensions/src/mvp_api.rs", "utf8");
if (!ext.includes("runtime_send_message_stub")) {
  console.error("verify-competitor-deepening-wave-1: C+.10.1 API");
  process.exit(1);
}

const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (!mainJs.includes("runtime_message_echo")) {
  console.error("verify-competitor-deepening-wave-1: UI wire");
  process.exit(1);
}

execSync("cargo test -p lertiva-extensions cplus10_ -q", { stdio: "inherit" });
execSync("node scripts/verify-c10-extensions-competitor.mjs", { stdio: "inherit" });

console.log("verify-competitor-deepening-wave-1: ok (C+.10.1)");
