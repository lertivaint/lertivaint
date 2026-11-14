#!/usr/bin/env node
/**
 * Saha doğrulama — dağıtım + kabuk klavye turu (headless script kapıları).
 */
import { execSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync, existsSync } from "node:fs";
import path from "node:path";

const manifest = JSON.parse(
  readFileSync("deploy/lertivault-xyz/releases/manifest.json", "utf8"),
);
const rel = manifest.releases?.[0];
if (!rel?.filename || !rel?.sha256) {
  console.error("verify-field-release-smoke: manifest missing linux release row");
  process.exit(1);
}
const artifact = path.join("deploy/lertivault-xyz/releases", rel.filename);
if (!existsSync(artifact)) {
  console.error(`verify-field-release-smoke: missing ${artifact}`);
  process.exit(1);
}
const hash = createHash("sha256").update(readFileSync(artifact)).digest("hex");
if (hash !== rel.sha256) {
  console.error("verify-field-release-smoke: sha256 mismatch");
  process.exit(1);
}

execSync("node scripts/run-shell-keyboard-tour.mjs", { stdio: "inherit" });
execSync("bash scripts/run-distribution-product-smoke.sh", { stdio: "inherit" });
execSync("node scripts/verify-signed-release-docs.mjs", { stdio: "inherit" });

console.log("verify-field-release-smoke: ok");