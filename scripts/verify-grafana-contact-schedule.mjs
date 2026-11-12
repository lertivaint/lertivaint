#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const wf = ".github/workflows/grafana-contact-schedule.yml";
if (!existsSync(wf)) {
  console.error("[grafana-schedule] missing workflow");
  process.exit(1);
}
const text = readFileSync(wf, "utf8");
if (!text.includes("schedule:") || !text.includes("verify-grafana-contact-sync")) {
  console.error("[grafana-schedule] workflow incomplete");
  process.exit(1);
}
if (!text.includes("apply-grafana-contact.mjs")) {
  console.error("[grafana-schedule] apply step missing");
  process.exit(1);
}
console.log("[grafana-schedule] OK");
