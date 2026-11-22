#!/usr/bin/env node
/** CPF-5 program R5 — seatbelt profil + opt-in env sözleşmesi (CI-safe). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf5-sandbox-r5-seatbelt-field-v1";
const profilePath = path.join(root, "docs/macos-renderer-seatbelt.sb");

if (!fs.existsSync(profilePath)) {
  console.error("cpf5-sandbox-r5-seatbelt-mock-smoke: missing profile");
  process.exit(1);
}
const profile = fs.readFileSync(profilePath, "utf8");
if (!profile.includes("(version 1)") || !profile.includes("(deny default)")) {
  console.error("cpf5-sandbox-r5-seatbelt-mock-smoke: profile contract");
  process.exit(1);
}

const seatbeltRs = fs.readFileSync(
  path.join(root, "crates/lertiva-core/src/macos_seatbelt.rs"),
  "utf8",
);
if (!seatbeltRs.includes("LERTIVAINT_MACOS_SEATBELT_RENDERER")) {
  console.error("cpf5-sandbox-r5-seatbelt-mock-smoke: opt-in env missing in core");
  process.exit(1);
}

execSync("cargo test -p lertiva-core ud51_seatbelt_profile_contract --quiet", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf5r1_competitor_contract_gate --quiet", {
  stdio: "inherit",
  cwd: root,
});

console.log(`cpf5-sandbox-r5-seatbelt-mock-smoke: ok (${contract})`);