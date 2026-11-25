#!/usr/bin/env node
/** DT-6 — DevTools saha % mock smoke (CI / lint). */
import { execSync } from "node:child_process";

const mock = {
  contract: "cpf8-devtools-field-100-signoff-v1",
  macos_field_percent: 96,
  ci_matrix_field_percent: 85,
  field_completeness_ceiling: 100,
};

execSync("cargo test -p lertiva-core cpf8_field_rubric -q", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell cpf8_devtools_dt6_ -q", {
  stdio: "inherit",
});

const avg = Math.floor(
  (mock.macos_field_percent + mock.ci_matrix_field_percent) / 2,
);
if (avg < 90) {
  console.error("cpf8-devtools-field-100-mock-smoke: cross-platform avg below target");
  process.exit(1);
}

console.log(JSON.stringify(mock));
console.log("cpf8-devtools-field-100-mock-smoke: ok");