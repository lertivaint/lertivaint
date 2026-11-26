#!/usr/bin/env node
/** ADR-470 F6 — region policy catalog. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const policyRs = path.join(root, "crates/lertiva-shell/src/search_region_policy.rs");
const adr = path.join(root, "docs/adr/471-search-region-policy-eu-gate.md");

if (!fs.existsSync(policyRs)) {
  console.error(`missing ${policyRs}`);
  process.exit(1);
}
if (!fs.existsSync(adr)) {
  console.error(`missing ${adr}`);
  process.exit(1);
}

const text = fs.readFileSync(policyRs, "utf8");
if (!text.includes("SEARCH_REGION_POLICY_CONTRACT")) {
  console.error("search_region_policy.rs: contract missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell search_region --quiet", {
  cwd: root,
  stdio: "inherit",
});

console.log("verify-search-provider-f6: ok");