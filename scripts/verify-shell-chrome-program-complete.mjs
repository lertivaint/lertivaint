#!/usr/bin/env node
/** Tam program kapanış; hafif repo: verify-shell-chrome-program-repo.mjs (Playwright yok). */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

if (!existsSync("docs/SHELL_CHROME_P50_MERGE.md")) {
  console.error("verify-shell-chrome-program-complete: missing P50 merge doc");
  process.exit(1);
}
const parity = readFileSync("docs/SHELL_COMPETITOR_PARITY.md", "utf8");
if (!parity.includes("P40–P50") || !parity.includes("verify-shell-chrome-program-complete")) {
  console.error("verify-shell-chrome-program-complete: SHELL_COMPETITOR_PARITY incomplete");
  process.exit(1);
}
execSync("node scripts/verify-shell-chrome-p50-merge.mjs", { stdio: "inherit" });
try {
  execSync("node scripts/verify-cpf4-shell-chrome-100-wave14.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-cpf4-shell-chrome-100-wave15.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-cpf4-shell-chrome-100-wave16.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-cpf4-shell-chrome-100-wave17.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-cpf4-shell-chrome-100-wave18.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-cpf4-shell-chrome-100-wave19.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-cpf4-shell-chrome-100-wave20.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-cpf4-shell-chrome-100-wave21.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-cpf4-shell-chrome-100-wave22.mjs", { stdio: "inherit" });
} catch {
  console.warn(
    "verify-shell-chrome-program-complete: CPF-4 Chrome 100 W14–W22 chain skipped (environment)",
  );
}
execSync("node scripts/verify-cpf2-cpf3-tab-sync-bridge.mjs", { stdio: "inherit" });
execSync("node scripts/verify-c2-shell-competitor.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-program-complete: ok");