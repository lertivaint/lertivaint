#!/usr/bin/env node
/**
 * B7 — Linux release artefakt + checksum dry-run (local, unsigned).
 */
import { execFileSync } from "node:child_process";
import { mkdtempSync, writeFileSync, readFileSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const dist = mkdtempSync(join(tmpdir(), "lertiva-b7-linux-release-"));
const artifact = join(dist, `explorer-desktop-linux-${process.pid}`);
writeFileSync(artifact, "explorer-desktop linux release stub\n");

execFileSync("node", ["scripts/hash-release-artifacts.mjs", dist], { stdio: "inherit" });

const sumsPath = join(dist, "SHA256SUMS");
if (!existsSync(sumsPath)) {
  console.error("[b7-release-linux] SHA256SUMS missing");
  process.exit(1);
}
const sums = readFileSync(sumsPath, "utf8");
if (!sums.includes("explorer-desktop-linux-")) {
  console.error("[b7-release-linux] checksum missing artifact name");
  process.exit(1);
}

console.log("[b7-release-linux] ok");
