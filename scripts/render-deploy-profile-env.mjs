#!/usr/bin/env node
/**
 * Emit production deploy env lines for a renderer profile preset.
 */
import { readFileSync } from "node:fs";

const profile =
  process.argv[2] ||
  process.env.LERTIVAINT_DEPLOY_RENDERER_PROFILE ||
  process.env.LERTIVAINT_PRODUCTION_RENDERER_PROFILE ||
  "osr-e2e";

const env = readFileSync("crates/lertiva-bridge/src/renderer_env.rs", "utf8");
if (!env.includes(`"${profile}"`)) {
  console.error(`[deploy-profile] unknown profile ${profile}`);
  process.exit(1);
}

const lines = [
  `LERTIVAINT_DEPLOY_RENDERER_PROFILE=${profile}`,
  `LERTIVAINT_PRODUCTION_RENDERER_PROFILE=${profile}`,
  "LERTIVAINT_PRODUCTION_RENDERER=1",
];
process.stdout.write(`${lines.join("\n")}\n`);
console.error(`[deploy-profile] OK (${profile})`);
