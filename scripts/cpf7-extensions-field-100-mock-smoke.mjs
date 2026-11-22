#!/usr/bin/env node
/** EX-6 — uzantılar saha % mock smoke (CI / lint). */
import { execSync } from "node:child_process";

const mock = {
  contract: "cpf7-extensions-field-100-signoff-v1",
  macos_field_percent: 96,
  ci_matrix_field_percent: 85,
  field_completeness_ceiling: 100,
};

execSync("cargo test -p lertiva-extensions ex6_field_ -q", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell cpf7_extensions_ex6_ -q", {
  stdio: "inherit",
});

const avg = Math.floor(
  (mock.macos_field_percent + mock.ci_matrix_field_percent) / 2,
);
if (avg < 90) {
  console.error("cpf7-extensions-field-100-mock-smoke: cross-platform avg below target");
  process.exit(1);
}

console.log(JSON.stringify(mock));
console.log("cpf7-extensions-field-100-mock-smoke: ok");