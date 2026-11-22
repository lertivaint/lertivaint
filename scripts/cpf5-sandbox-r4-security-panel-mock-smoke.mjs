#!/usr/bin/env node
/** CPF-5 program R4 — mixed content policy + CPF-5R-3 güvenlik kapısı (CI-safe). */
import { execSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import path from "node:path";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf5-sandbox-r4-security-field-v1";

execSync("cargo test -p lertiva-policy mixed_content --quiet", {
  stdio: "inherit",
  cwd: root,
});
execSync(
  "cargo test -p lertiva-policy production_path_strict_site_policy_and_mixed_content --quiet",
  { stdio: "inherit", cwd: root },
);
execSync("cargo test -p lertiva-shell cpf5r3_competitor_contract_gate --quiet", {
  stdio: "inherit",
  cwd: root,
});

console.log(`cpf5-sandbox-r4-security-panel-mock-smoke: ok (${contract})`);