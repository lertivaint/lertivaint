#!/usr/bin/env node
/** C+.2.1 — bookmark bar stub line in desktop shell. */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const shell = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (!shell.includes("bookmark_bar_stub_status")) {
  console.error("verify-competitor-deepening-wave-5: shell API");
  process.exit(1);
}

const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!html.includes('id="bookmark-bar"') || !html.includes("bookmark-bar-stub-line")) {
  console.error("verify-competitor-deepening-wave-5: index.html bookmark bar");
  process.exit(1);
}

const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (!mainJs.includes("refreshBookmarkBar") || !mainJs.includes("bookmark_bar_stub_status")) {
  console.error("verify-competitor-deepening-wave-5: main.js wire");
  process.exit(1);
}

execSync("node scripts/verify-competitor-deepening-wave-4.mjs", { stdio: "inherit" });
execSync("node scripts/verify-c2-shell-competitor.mjs", { stdio: "inherit" });

console.log("verify-competitor-deepening-wave-5: ok (C+.2.1)");
