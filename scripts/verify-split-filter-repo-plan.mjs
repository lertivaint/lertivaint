#!/usr/bin/env node
import { existsSync } from "node:fs";
import { execSync } from "node:child_process";

execSync("node scripts/split-filter-repo-plan.mjs", { stdio: "inherit" });

for (const f of ["dist/split-core-filter-repo.sh", "dist/split-integrations-filter-repo.sh"]) {
  if (!existsSync(f)) {
    console.error(`[split-filter] missing ${f}`);
    process.exit(1);
  }
}

console.log("[split-filter] plan OK");
