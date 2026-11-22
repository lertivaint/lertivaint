#!/usr/bin/env node
/** CPF-5 program R3 — site-per-process model (CI-safe, macOS field öncesi). */
import { execSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import path from "node:path";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf5-sandbox-r3-site-field-v1";

execSync("cargo test -p lertiva-core site_per_process --quiet", {
  stdio: "inherit",
  cwd: root,
});
execSync(
  "cargo test -p lertiva-bridge site_per_process_status_tracks_supervisor --quiet",
  { stdio: "inherit", cwd: root },
);

console.log(`cpf5-sandbox-r3-site-isolation-mock-smoke: ok (${contract})`);