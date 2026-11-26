#!/usr/bin/env node
/** ADR-470 F3 — metrics module + reconciliation fixture. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const metricsRs = path.join(
  root,
  "crates/lertiva-shell/src/search_dispatch_metrics.rs",
);
const binRs = path.join(
  root,
  "crates/lertiva-shell/src/bin/lertiva-search-metrics.rs",
);
const runbook = path.join(root, "docs/runbooks/bing-reconciliation.md");
const threat = path.join(root, "docs/threat-models/search-dispatch-metrics.md");

for (const p of [metricsRs, binRs, runbook, threat]) {
  if (!fs.existsSync(p)) errors.push(`missing ${p}`);
}

const libRs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/lib.rs"),
  "utf8",
);
if (!libRs.includes("mod search_dispatch_metrics")) {
  errors.push("lib.rs: search_dispatch_metrics mod missing");
}

const provider = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/search_provider.rs"),
  "utf8",
);
if (!provider.includes("record_dispatch_event")) {
  errors.push("search_provider.rs: metrics hook missing");
}

if (errors.length) {
  console.error(errors.join("\n"));
  process.exit(1);
}

execSync("cargo test -p lertiva-shell search_dispatch --quiet", {
  cwd: root,
  stdio: "inherit",
});

execSync(
  `node ${path.join(root, "scripts/compare-bing-reconciliation.mjs")} --client ${path.join(root, "scripts/fixtures/bing-reconciliation-client.csv")} --partner ${path.join(root, "scripts/fixtures/bing-reconciliation-partner.csv")}`,
  { cwd: root, stdio: "inherit" },
);

console.log("verify-search-provider-metrics: ok");