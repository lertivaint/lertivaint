#!/usr/bin/env node
/**
 * Download latest successful vitrin-macos-unsigned workflow artifact into dist/.
 */
import { execSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync } from "node:fs";
import path from "node:path";

const runId = process.argv[2];
mkdirSync("dist", { recursive: true });

let id = runId;
if (!id) {
  const list = execSync(
    'gh run list --repo lertivaint/lertivaint --workflow=vitrin-macos-unsigned.yml --status=success --limit=1 --json databaseId',
    { encoding: "utf8" },
  );
  id = JSON.parse(list)[0]?.databaseId;
}
if (!id) {
  console.error("[fetch-vitrin-macos] no successful run — trigger: gh workflow run vitrin-macos-unsigned.yml");
  process.exit(1);
}

execSync(`gh run download ${id} --repo lertivaint/lertivaint --dir dist --name vitrin-macos-unsigned-dmg`, {
  stdio: "inherit",
});

const dmg = readdirSync("dist").find((f) => f.endsWith(".dmg"));
if (!dmg) {
  console.error("[fetch-vitrin-macos] no .dmg in dist/");
  process.exit(1);
}
console.log(`[fetch-vitrin-macos] ${dmg} (run ${id})`);
console.log(path.join("dist", dmg));