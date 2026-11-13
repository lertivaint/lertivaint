#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const ext = readFileSync("crates/lertiva-extensions/src/mvp_api.rs", "utf8");
for (const needle of ["tabs_send_message_stub", "content_script_ping_stub"]) {
  if (!ext.includes(needle)) {
    console.error(`verify-competitor-deepening-wave-2: missing ${needle}`);
    process.exit(1);
  }
}
if (!existsSync("extensions/builtin/mvp-smoke/content-smoke.js")) {
  console.error("verify-competitor-deepening-wave-2: content-smoke.js");
  process.exit(1);
}

const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (!mainJs.includes("tabs_message_echo") || !mainJs.includes("content_script_response")) {
  console.error("verify-competitor-deepening-wave-2: UI wire");
  process.exit(1);
}

execSync("node scripts/verify-competitor-deepening-wave-1.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-extensions cplus102_ -q", { stdio: "inherit" });
execSync("node scripts/verify-e10-extensions.mjs", { stdio: "inherit" });

console.log("verify-competitor-deepening-wave-2: ok (C+.10.2)");
