#!/usr/bin/env node
/** SF-6 — üretim-şık saha % mock smoke (CI / lint). */
import { execSync } from "node:child_process";

const mock = {
  contract: "cpf5-sandbox-field-100-signoff-v1",
  macos_field_percent: 96,
  linux_field_percent: 96,
  windows_field_percent: 93,
  field_completeness_ceiling: 100,
};

execSync("cargo test -p lertiva-core sf6_field_ -q", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell cpf5_sandbox_sf6_ -q", { stdio: "inherit" });

const avg = Math.floor(
  (mock.macos_field_percent + mock.linux_field_percent + mock.windows_field_percent) / 3,
);
if (avg < 95) {
  console.error("cpf5-sandbox-field-100-mock-smoke: cross-platform avg below target");
  process.exit(1);
}

console.log(JSON.stringify(mock));
console.log("cpf5-sandbox-field-100-mock-smoke: ok");