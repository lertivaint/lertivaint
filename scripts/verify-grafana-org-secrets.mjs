#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/grafana-org-secrets.md",
  "docs/deploy/grafana-org-secrets.manifest.json",
]) {
  if (!existsSync(p)) {
    console.error(`[grafana-org-secrets] missing ${p}`);
    process.exit(1);
  }
}

const manifest = JSON.parse(
  readFileSync("docs/deploy/grafana-org-secrets.manifest.json", "utf8")
);
if (!manifest.github_org_secrets?.includes("LERTIVAINT_GRAFANA_CONTACT_API_URL")) {
  console.error("[grafana-org-secrets] manifest incomplete");
  process.exit(1);
}

const schedule = readFileSync(".github/workflows/grafana-contact-schedule.yml", "utf8");
if (!schedule.includes("LERTIVAINT_GRAFANA_CONTACT_API_URL")) {
  console.error("[grafana-org-secrets] schedule workflow missing secret refs");
  process.exit(1);
}

console.log("[grafana-org-secrets] OK");
