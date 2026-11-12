#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/072-faz31-loader-grafana-ci-reviewers.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz31] missing ${p}`);
    process.exit(1);
  }
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("vulkan_loader_present_khr_enabled")) {
  console.error("[faz31] loader present khr missing");
  process.exit(1);
}

const check = readFileSync(".github/workflows/check.yml", "utf8");
if (!check.includes("grafana-contact-sync")) {
  console.error("[faz31] grafana CI job missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/org-reviewer-enforcement.md")) {
  console.error("[faz31] org reviewer doc missing");
  process.exit(1);
}

console.log("[faz31] OK");
