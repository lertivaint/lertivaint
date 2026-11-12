#!/usr/bin/env node
import { execSync } from "node:child_process";

execSync("node scripts/apply-grafana-contact.mjs --dry-run", { stdio: "inherit" });
execSync("node scripts/export-grafana-dashboard.mjs", { stdio: "pipe" });
console.log("[grafana-contact-sync] OK");
