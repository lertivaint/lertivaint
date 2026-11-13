#!/usr/bin/env node
/**
 * Ensures paths listed in docs/SPLIT.md still exist (split plan guard).
 */
import { readFileSync } from "node:fs";
import { existsSync } from "node:fs";

const split = readFileSync("docs/SPLIT.md", "utf8");
const paths = [...split.matchAll(/`([^`]+)`/g)]
  .map((m) => m[1].replace(/\/$/, ""))
  .filter(
    (p) =>
      p.includes("/") &&
      !p.startsWith("dist/") &&
      !p.includes(" ") &&
      !p.startsWith("http") &&
      !p.includes("*")
  );

const missing = paths.filter((p) => !existsSync(p));
if (missing.length) {
  console.error("[split-layout] missing paths from SPLIT.md:");
  for (const p of missing) console.error(`  - ${p}`);
  process.exit(1);
}
for (const doc of ["docs/BUG_BOUNTY.md", "docs/RELEASE_CHANNEL.md", "CHANGELOG.md"]) {
  if (!existsSync(doc)) {
    console.error(`[split-layout] missing ${doc}`);
    process.exit(1);
  }
}
console.log("[split-layout] SPLIT.md paths OK");
