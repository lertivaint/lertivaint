#!/usr/bin/env node
/**
 * Validate Grafana dashboard bundle for Cloud import.
 */
import { existsSync, readFileSync } from "node:fs";

const dashboardPath = "docs/grafana/osr-e2e-dashboard.json";
const alertsPath = "docs/grafana/osr-e2e-prometheus-alerts.yml";
const channelsPath = "docs/grafana/alert-notification-channels.example.json";
const contactPath = "docs/grafana/contact-point-provision.example.json";
const examplePath = "docs/grafana/cloud-stack.example.json";

for (const p of [
  dashboardPath,
  alertsPath,
  channelsPath,
  contactPath,
  examplePath,
  "docs/grafana/cloud-export.md",
]) {
  if (!existsSync(p)) {
    console.error(`[grafana-export] missing ${p}`);
    process.exit(1);
  }
}

const dash = JSON.parse(readFileSync(dashboardPath, "utf8"));
if (dash.uid !== "lertivaint-osr-e2e") {
  console.error("[grafana-export] dashboard uid mismatch");
  process.exit(1);
}

const alerts = readFileSync(alertsPath, "utf8");
if (!alerts.includes("LertivaintOsrE2eWiredStall")) {
  console.error("[grafana-export] alerts incomplete");
  process.exit(1);
}

const example = JSON.parse(readFileSync(examplePath, "utf8"));
const bundle = {
  ...example,
  dashboard: dash,
  prometheus_alerts_yaml: alertsPath,
  exported_at: new Date().toISOString(),
};

process.stdout.write(`${JSON.stringify(bundle, null, 2)}\n`);
console.error("[grafana-export] OK");
