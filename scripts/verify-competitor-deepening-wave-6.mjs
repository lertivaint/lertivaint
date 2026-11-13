#!/usr/bin/env node
/** C+.7.1 — B7 dağıtım operatör kapısı (kod; forge secret kullanıcıda). */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

if (!existsSync("docs/B7_FORGE_OPERATOR.md")) {
  console.error("verify-competitor-deepening-wave-6: B7_FORGE_OPERATOR");
  process.exit(1);
}

const deepening = readFileSync("docs/COMPETITOR_DEEPENING.md", "utf8");
if (!deepening.includes("C+.7") || !deepening.includes("B7")) {
  console.error("verify-competitor-deepening-wave-6: COMPETITOR_DEEPENING C+.7");
  process.exit(1);
}

execSync("node scripts/verify-competitor-deepening-wave-5.mjs", { stdio: "inherit" });
execSync("node scripts/verify-c7-distribution-competitor.mjs", { stdio: "inherit" });
execSync("node scripts/verify-b7-release-operator.mjs", { stdio: "inherit" });

console.log("verify-competitor-deepening-wave-6: ok (C+.7.1)");
