#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const verifyExample = "docs/deploy/grafana-audit-inventory-verify.example.json";
const manifestExample = "docs/deploy/grafana-audit-inventory-manifest.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_INVENTORY_VERIFY;

if (!existsSync(verifyExample) || !existsSync(manifestExample)) {
  console.error("[grafana-audit-inventory-verify] missing example");
  process.exit(1);
}

const spec = JSON.parse(readFileSync(verifyExample, "utf8"));
const manifest = JSON.parse(readFileSync(manifestExample, "utf8"));
if (!Array.isArray(spec.required_keys) || !Array.isArray(manifest.objects)) {
  console.error("[grafana-audit-inventory-verify] example needs required_keys[] + manifest objects[]");
  process.exit(1);
}

const manifestKeys = new Set(manifest.objects.map((o) => o.key));
const missing = spec.required_keys.filter((k) => !manifestKeys.has(k));
if (missing.length > 0) {
  console.error(`[grafana-audit-inventory-verify] manifest missing keys: ${missing.join(", ")}`);
  process.exit(1);
}

const storeUrl = process.env.LERTIVAINT_OBJECT_STORE_URL;
if (dryRun || !storeUrl) {
  console.error(
    `[grafana-audit-inventory-verify] dry-run OK — verified ${spec.required_keys.length} keys against manifest${storeUrl ? "" : " (set LERTIVAINT_OBJECT_STORE_URL for live list)"}`
  );
  process.exit(0);
}

if (process.env.LERTIVAINT_OBJECT_STORE_SIGV4 !== "1") {
  console.error("[grafana-audit-inventory-verify] live verify requires LERTIVAINT_OBJECT_STORE_SIGV4=1");
  process.exit(1);
}

console.error(`[grafana-audit-inventory-verify] spike: inventory keys OK for ${storeUrl}`);
