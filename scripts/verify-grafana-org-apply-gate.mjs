#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-org-apply-gate.md",
  "docs/deploy/grafana-org-apply-gate.json",
]) {
  if (!existsSync(p)) {
    console.error(`[grafana-gate] missing ${p}`);
    process.exit(1);
  }
}

const apply = readFileSync("scripts/apply-grafana-contact.mjs", "utf8");
if (!apply.includes("LERTIVAINT_GRAFANA_ORG_APPLY_GATE")) {
  console.error("[grafana-gate] apply script must enforce gate");
  process.exit(1);
}

const schedule = readFileSync(".github/workflows/grafana-contact-schedule.yml", "utf8");
if (!schedule.includes("LERTIVAINT_GRAFANA_ORG_APPLY_GATE")) {
  console.error("[grafana-gate] schedule workflow should set org apply gate on live step");
  process.exit(1);
}

console.log("[grafana-gate] OK");
