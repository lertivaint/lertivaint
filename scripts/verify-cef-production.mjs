#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const required = ["docs/CEF_PRODUCTION.md", "crates/lertiva-bridge/src/renderer_env.rs"];

for (const p of required) {
  if (!existsSync(p)) {
    console.error(`[cef-production] missing ${p}`);
    process.exit(1);
  }
}

const host = readFileSync("crates/lertiva-bridge/src/host.rs", "utf8");
if (!host.includes("apply_production_renderer_env")) {
  console.error("[cef-production] host.rs must apply production env");
  process.exit(1);
}

const doc = readFileSync("docs/CEF_PRODUCTION.md", "utf8");
for (const needle of [
  "LERTIVAINT_PRODUCTION_RENDERER",
  "cef-embed",
  "LERTIVAINT_OSR_SHM",
]) {
  if (!doc.includes(needle)) {
    console.error(`[cef-production] CEF_PRODUCTION.md missing ${needle}`);
    process.exit(1);
  }
}

console.log("[cef-production] OK");
