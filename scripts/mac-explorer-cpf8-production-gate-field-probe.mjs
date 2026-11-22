#!/usr/bin/env node
/** CPF-8 program R5 — üretim kapısı saha probe (CI-safe). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-devtools-r5-production-gate-field-v1";
const strictEnv = "LERTIVAINT_DEVTOOLS_STRICT";
const productionGateFieldFull =
  process.env.CPF8_PRODUCTION_GATE_FIELD_FULL === "1" ||
  process.env.CPF8_PRODUCTION_GATE_FIELD_FULL === "true";
const devtoolsRs = fs.readFileSync(
  path.join(root, "crates/lertiva-core/src/devtools.rs"),
  "utf8",
);
if (!devtoolsRs.includes(strictEnv) || !devtoolsRs.includes("evaluate_devtools_production_gate")) {
  console.error("cpf8-production-gate-field-probe: core gate missing");
  process.exit(1);
}
const doc = fs.readFileSync(path.join(root, "docs/DEVTOOLS.md"), "utf8");
if (!doc.includes(strictEnv)) {
  console.error("cpf8-production-gate-field-probe: DEVTOOLS.md missing strict env");
  process.exit(1);
}
if (productionGateFieldFull && !doc.includes(`${strictEnv}=1`)) {
  console.error("cpf8-production-gate-field-probe: tam mod için strict=1 dokümantasyonu gerekli");
  process.exit(1);
}
console.log(
  JSON.stringify({
    contract,
    strict_env_var: strictEnv,
    production_gate_test: "gate_ready_localhost_opt_in",
    ipc_command: "devtools_production_gate",
    production_gate_field_full: productionGateFieldFull,
    strict_env_required_for_full: productionGateFieldFull,
  }),
);