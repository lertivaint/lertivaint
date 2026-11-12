#!/usr/bin/env node
import { appendFileSync, existsSync, mkdirSync, readFileSync } from "node:fs";
import { dirname } from "node:path";

const example = "docs/grafana/apply-audit.example.jsonl";
const out =
  process.env.LERTIVAINT_GRAFANA_APPLY_AUDIT_PATH ?? "dist/grafana-apply-audit.jsonl";

if (!existsSync(example)) {
  console.error("[grafana-audit-export] missing example");
  process.exit(1);
}

const sample = readFileSync(example, "utf8").trim().split("\n").at(-1);
if (!sample) {
  console.error("[grafana-audit-export] empty example");
  process.exit(1);
}

JSON.parse(sample);
mkdirSync(dirname(out), { recursive: true });
appendFileSync(out, `${sample}\n`);
console.error(`[grafana-audit-export] appended sample to ${out}`);
