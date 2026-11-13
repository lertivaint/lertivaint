#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = "docs/SHELL_COMPETITOR_PARITY.md";
if (!existsSync(doc)) {
  console.error(`verify-c2-shell-competitor: missing ${doc}`);
  process.exit(1);
}
const body = readFileSync(doc, "utf8");
for (const needle of ["Geri / ileri", "go_back_active", "Yer imi çubuğu", "bookmark_bar_stub", "✓"]) {
  if (!body.includes(needle)) {
    console.error(`verify-c2-shell-competitor: ${doc} incomplete`);
    process.exit(1);
  }
}
execSync("node scripts/verify-b2-shell-e2e.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell c2_shell_competitor_gate", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell cplus21_bookmark_bar_stub", { stdio: "inherit" });
console.log("verify-c2-shell-competitor: ok");
