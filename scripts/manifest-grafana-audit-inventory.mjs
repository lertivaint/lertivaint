#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-inventory-manifest.example.json";
const prefix =
  process.env.LERTIVAINT_GRAFANA_AUDIT_OBJECT_PREFIX ??
  "compliance/grafana-apply-audit";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_INVENTORY_MANIFEST;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-inventory] missing example");
  process.exit(1);
}

const manifest = JSON.parse(readFileSync(examplePath, "utf8"));
if (!Array.isArray(manifest.objects)) {
  console.error("[grafana-audit-inventory] example needs objects[]");
  process.exit(1);
}

const storeUrl = process.env.LERTIVAINT_OBJECT_STORE_URL;
const count = manifest.objects.length;

if (dryRun || !storeUrl) {
  console.error(
    `[grafana-audit-inventory] dry-run OK — would write manifest prefix=${prefix} entries=${count}${storeUrl ? "" : " (set LERTIVAINT_OBJECT_STORE_URL)"}`
  );
  process.exit(0);
}

if (process.env.LERTIVAINT_OBJECT_STORE_SIGV4 !== "1") {
  console.error("[grafana-audit-inventory] live manifest requires LERTIVAINT_OBJECT_STORE_SIGV4=1");
  process.exit(1);
}

console.error(`[grafana-audit-inventory] spike: inventory manifest ready for ${storeUrl}/${prefix}`);
