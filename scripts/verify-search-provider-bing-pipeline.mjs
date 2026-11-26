#!/usr/bin/env node
/** ADR-470 — Bing search provider pipeline stamp. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const providerRs = path.join(root, "crates/lertiva-shell/src/search_provider.rs");
const settingsRs = path.join(root, "crates/lertiva-shell/src/shell_settings.rs");
const adr = path.join(root, "docs/adr/470-search-provider-bing-pipeline.md");
const plan = path.join(root, "docs/plan/search-provider-bing-rollout.md");

for (const p of [providerRs, settingsRs, adr, plan]) {
  if (!fs.existsSync(p)) errors.push(`missing ${p}`);
}

const provider = fs.readFileSync(providerRs, "utf8");
const settings = fs.readFileSync(settingsRs, "utf8");

if (!provider.includes("SEARCH_PROVIDER_BING_PIPELINE_CONTRACT")) {
  errors.push("search_provider.rs: contract stamp missing");
}
if (!provider.includes("LERTIVAINT_BING_PC")) {
  errors.push("search_provider.rs: ENV_BING_PARTNER_PC missing");
}
if (!provider.includes("SearchRevenueMode")) {
  errors.push("search_provider.rs: SearchRevenueMode missing (F2b)");
}
if (!settings.includes("SearchEngine::Bing")) {
  errors.push("shell_settings.rs: Bing engine not wired");
}
if (!settings.includes("search_provider::build_search_url")) {
  errors.push("shell_settings.rs: resolve must use build_search_url");
}

if (errors.length) {
  console.error(errors.join("\n"));
  process.exit(1);
}

execSync("cargo test -p lertiva-shell search_provider --quiet", {
  cwd: root,
  stdio: "inherit",
});

console.log("verify-search-provider-bing-pipeline: ok");