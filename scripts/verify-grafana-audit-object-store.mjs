#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-audit-object-store.md",
  "scripts/ship-grafana-apply-audit.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[grafana-audit-ship] missing ${p}`);
    process.exit(1);
  }
}

const ship = readFileSync("scripts/ship-grafana-apply-audit.mjs", "utf8");
if (!ship.includes("LERTIVAINT_GRAFANA_AUDIT_OBJECT_STORE")) {
  console.error("[grafana-audit-ship] ship script must check env");
  process.exit(1);
}

console.log("[grafana-audit-ship] OK");
