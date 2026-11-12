#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/put-grafana-audit-sigv4.mjs",
  "docs/deploy/grafana-audit-sigv4-put.md",
]) {
  if (!existsSync(p)) {
    console.error(`[grafana-audit-sigv4] missing ${p}`);
    process.exit(1);
  }
}

const put = readFileSync("scripts/put-grafana-audit-sigv4.mjs", "utf8");
if (!put.includes("LERTIVAINT_GRAFANA_AUDIT_SIGV4_PUT")) {
  console.error("[grafana-audit-sigv4] put script must gate on env");
  process.exit(1);
}

console.log("[grafana-audit-sigv4] OK");
