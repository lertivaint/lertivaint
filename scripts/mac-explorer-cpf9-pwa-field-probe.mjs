#!/usr/bin/env node
/** CPF-9 SP-3 — PWA manifest + SW saha probe (CI-safe). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf9-sync-pwa-field-v1";
const pwaInstallFieldFull =
  process.env.CPF9_PWA_FIELD_INSTALL_FULL === "1" ||
  process.env.CPF9_PWA_FIELD_INSTALL_FULL === "true";
const fixturePath = path.join(root, "testdata/sync/cpf9-pwa-install-fixture.json");
if (!fs.existsSync(fixturePath)) {
  console.error("cpf9-pwa-field-probe: install fixture missing");
  process.exit(1);
}
const fx = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
for (const key of [
  "manifest_path",
  "service_worker_path",
  "opt_in_local_storage_key",
  "expected_short_name",
  "expected_display",
]) {
  if (!fx[key]) {
    console.error(`cpf9-pwa-field-probe: fixture missing ${key}`);
    process.exit(1);
  }
}
const manifestPath = path.join(root, fx.manifest_path);
const swPath = path.join(root, fx.service_worker_path);
if (!fs.existsSync(manifestPath) || !fs.existsSync(swPath)) {
  console.error("cpf9-pwa-field-probe: manifest or service worker missing on disk");
  process.exit(1);
}
const manifest = JSON.parse(fs.readFileSync(manifestPath, "utf8"));
if (manifest.short_name !== fx.expected_short_name) {
  console.error("cpf9-pwa-field-probe: manifest short_name mismatch");
  process.exit(1);
}
if (manifest.display !== fx.expected_display) {
  console.error("cpf9-pwa-field-probe: manifest display mismatch");
  process.exit(1);
}
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
if (!mainJs.includes(fx.opt_in_local_storage_key)) {
  console.error("cpf9-pwa-field-probe: main.js missing PWA opt-in key");
  process.exit(1);
}
if (pwaInstallFieldFull && !mainJs.includes("serviceWorker")) {
  console.error("cpf9-pwa-field-probe: tam install için serviceWorker kaydı gerekli");
  process.exit(1);
}
const adr = fs.readFileSync(path.join(root, "docs/adr/467-e13-sync-pwa.md"), "utf8");
if (!adr.includes("verify-e13-sync-pwa.mjs")) {
  console.error("cpf9-pwa-field-probe: E13 ADR missing verify hook");
  process.exit(1);
}
console.log(
  JSON.stringify({
    contract,
    manifest_path: fx.manifest_path,
    service_worker_path: fx.service_worker_path,
    opt_in_local_storage_key: fx.opt_in_local_storage_key,
    expected_short_name: fx.expected_short_name,
    expected_display: fx.expected_display,
    pwa_install_field_full: pwaInstallFieldFull,
    e13_smoke_script: "scripts/verify-e13-sync-pwa.mjs",
    install_fixture: "testdata/sync/cpf9-pwa-install-fixture.json",
  }),
);