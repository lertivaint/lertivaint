#!/usr/bin/env node
/** WC-6 — web uyumluluk saha % mock smoke (CI / lint). */
import { execSync } from "node:child_process";

const mock = {
  contract: "cpf6-web-compat-field-100-signoff-v1",
  macos_field_percent: 96,
  ci_matrix_field_percent: 85,
  field_completeness_ceiling: 100,
};

execSync("cargo test -p lertiva-core wc6_field_ -q", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell cpf6_web_compat_wc6_ -q", {
  stdio: "inherit",
});

const avg = Math.floor(
  (mock.macos_field_percent + mock.ci_matrix_field_percent) / 2,
);
if (avg < 90) {
  console.error("cpf6-web-compat-field-100-mock-smoke: cross-platform avg below target");
  process.exit(1);
}

console.log(JSON.stringify(mock));
console.log("cpf6-web-compat-field-100-mock-smoke: ok");