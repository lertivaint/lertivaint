#!/usr/bin/env node
/**
 * Validate and optionally POST Grafana contact point provision payload (spike).
 */
import { appendFileSync, existsSync, readFileSync } from "node:fs";

const examplePath = "docs/grafana/contact-point-provision.example.json";
const dryRun = process.argv.includes("--dry-run") || !process.env.LERTIVAINT_GRAFANA_CONTACT_APPLY;
const url = process.env.LERTIVAINT_GRAFANA_CONTACT_API_URL;
const token = process.env.LERTIVAINT_GRAFANA_CONTACT_API_TOKEN;

if (!existsSync(examplePath)) {
  console.error("[grafana-contact-apply] missing example");
  process.exit(1);
}

const body = readFileSync(examplePath, "utf8");
JSON.parse(body);

if (dryRun || !url) {
  console.error(
    `[grafana-contact-apply] dry-run OK${url ? "" : " (set LERTIVAINT_GRAFANA_CONTACT_API_URL to POST)"}`
  );
  process.exit(0);
}

if (!token) {
  console.error("[grafana-contact-apply] set LERTIVAINT_GRAFANA_CONTACT_API_TOKEN");
  process.exit(1);
}

if (process.env.LERTIVAINT_GRAFANA_ORG_APPLY_GATE !== "1") {
  console.error(
    "[grafana-contact-apply] live POST requires LERTIVAINT_GRAFANA_ORG_APPLY_GATE=1 (see docs/deploy/grafana-org-apply-gate.md)"
  );
  process.exit(1);
}

const apiPath = "/api/v1/provisioning/contact-points";
const target = url.endsWith(apiPath) ? url : `${url.replace(/\/$/, "")}${apiPath}`;
const res = await fetch(target, {
  method: "POST",
  headers: {
    Authorization: `Bearer ${token}`,
    "Content-Type": "application/json",
  },
  body,
});

if (!res.ok) {
  console.error(`[grafana-contact-apply] HTTP ${res.status}`);
  process.exit(1);
}
console.error("[grafana-contact-apply] OK");

if (process.env.LERTIVAINT_GRAFANA_APPLY_AUDIT_EXPORT === "1") {
  const auditPath =
    process.env.LERTIVAINT_GRAFANA_APPLY_AUDIT_PATH ?? "dist/grafana-apply-audit.jsonl";
  const entry = JSON.stringify({
    ts: new Date().toISOString(),
    action: "grafana_contact_apply",
    status: res.status,
    dry_run: false,
    gate: "org_apply_gate",
  });
  appendFileSync(auditPath, `${entry}\n`);
  console.error(`[grafana-contact-apply] audit appended to ${auditPath}`);
}
