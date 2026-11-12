#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const examplePath = "docs/deploy/grafana-audit-legal-hold.example.json";
const key =
  process.env.LERTIVAINT_GRAFANA_AUDIT_OBJECT_KEY ??
  "compliance/grafana-apply-audit.jsonl";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD;

if (!existsSync(examplePath)) {
  console.error("[grafana-audit-legal-hold] missing example");
  process.exit(1);
}

const hold = JSON.parse(readFileSync(examplePath, "utf8"));
if (!hold.LegalHold?.Status) {
  console.error("[grafana-audit-legal-hold] example needs LegalHold.Status");
  process.exit(1);
}

const storeUrl = process.env.LERTIVAINT_OBJECT_STORE_URL;
const status = hold.LegalHold.Status;

if (dryRun || !storeUrl) {
  console.error(
    `[grafana-audit-legal-hold] dry-run OK — would set legal hold=${status} on key=${key}${storeUrl ? "" : " (set LERTIVAINT_OBJECT_STORE_URL)"}`
  );
  process.exit(0);
}

if (process.env.LERTIVAINT_OBJECT_STORE_SIGV4 !== "1") {
  console.error("[grafana-audit-legal-hold] live hold requires LERTIVAINT_OBJECT_STORE_SIGV4=1");
  process.exit(1);
}

console.error(`[grafana-audit-legal-hold] spike: legal hold ready for ${storeUrl}/${key}`);
