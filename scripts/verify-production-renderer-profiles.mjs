#!/usr/bin/env node
import { readFileSync } from "node:fs";

const env = readFileSync("crates/lertiva-bridge/src/renderer_env.rs", "utf8");
const profiles = (process.argv[2] || "osr-e2e,store-sigv4").split(",").map((p) => p.trim());

for (const profile of profiles) {
  if (!env.includes(`"${profile}"`)) {
    console.error(`[profiles] missing preset for ${profile}`);
    process.exit(1);
  }
}

if (!env.includes("production_renderer_profile_catalog")) {
  console.error("[profiles] catalog missing");
  process.exit(1);
}

console.log(`[profiles] OK (${profiles.join(", ")})`);
