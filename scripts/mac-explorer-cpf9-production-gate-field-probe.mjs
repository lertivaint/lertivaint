#!/usr/bin/env node
/** CPF-9 SP-5 — sync/PWA strict üretim kapısı saha probe (CI-safe). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf9-sync-production-gate-field-v1";
const strictEnv = "LERTIVAINT_SYNC_PWA_STRICT";
const productionGateFieldFull =
  process.env.CPF9_SYNC_PWA_PRODUCTION_GATE_FIELD_FULL === "1" ||
  process.env.CPF9_SYNC_PWA_PRODUCTION_GATE_FIELD_FULL === "true";
const syncRs = fs.readFileSync(
  path.join(root, "crates/lertiva-sync/src/lib.rs"),
  "utf8",
);
if (
  !syncRs.includes(strictEnv) ||
  !syncRs.includes("evaluate_sync_pwa_production_gate")
) {
  console.error("cpf9-production-gate-field-probe: sync gate missing");
  process.exit(1);
}
const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes("sync_pwa_production_gate")) {
  console.error("cpf9-production-gate-field-probe: Tauri IPC missing");
  process.exit(1);
}
const doc = fs.readFileSync(path.join(root, "docs/SYNC_PWA_PRODUCTION.md"), "utf8");
if (!doc.includes(strictEnv)) {
  console.error("cpf9-production-gate-field-probe: SYNC_PWA_PRODUCTION.md missing strict env");
  process.exit(1);
}
if (productionGateFieldFull && !doc.includes(`${strictEnv}=1`)) {
  console.error(
    "cpf9-production-gate-field-probe: tam mod için strict=1 dokümantasyonu gerekli",
  );
  process.exit(1);
}
console.log(
  JSON.stringify({
    contract,
    strict_env_var: strictEnv,
    production_gate_test: "gate_strict",
    ipc_command: "sync_pwa_production_gate",
    production_gate_field_full: productionGateFieldFull,
    strict_env_required_for_full: productionGateFieldFull,
  }),
);