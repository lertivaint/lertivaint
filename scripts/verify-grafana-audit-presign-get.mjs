#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/presign-get-grafana-audit.mjs",
  "docs/deploy/grafana-audit-presign-get.md",
]) {
  if (!existsSync(p)) {
    console.error(`[grafana-audit-presign-get] missing ${p}`);
    process.exit(1);
  }
}

const script = readFileSync("scripts/presign-get-grafana-audit.mjs", "utf8");
if (!script.includes("LERTIVAINT_GRAFANA_AUDIT_PRESIGN_GET")) {
  console.error("[grafana-audit-presign-get] presign script must gate on env");
  process.exit(1);
}

console.log("[grafana-audit-presign-get] OK");
