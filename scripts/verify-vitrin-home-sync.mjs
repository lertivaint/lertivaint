#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import path from "node:path";
import { readAppVersion } from "./stage-vitrin-release-manifest.mjs";

const root = process.cwd();
const version = readAppVersion(root);
const manifestPath = path.join(root, "deploy/lertivault-xyz/releases/manifest.json");
const statusPath = path.join(root, "deploy/lertivault-xyz/assets/data/vitrin-status.json");
const indexPath = path.join(root, "deploy/lertivault-xyz/index.html");

const errors = [];

const manifest = JSON.parse(readFileSync(manifestPath, "utf8"));
const p = manifest.product ?? {};
if (!p.vitrinHome?.generatedAt) {
  errors.push("manifest.product.vitrinHome missing — run node scripts/render-vitrin-home.mjs");
}
if (p.vitrinProductVersion !== version) {
  errors.push(`vitrinProductVersion ${p.vitrinProductVersion} ≠ Cargo ${version}`);
}
if (!existsSync(statusPath)) {
  errors.push(`missing ${statusPath}`);
} else {
  const status = JSON.parse(readFileSync(statusPath, "utf8"));
  if (status.vitrinProductVersion !== version) {
    errors.push(`vitrin-status.json version ${status.vitrinProductVersion} ≠ Cargo ${version}`);
  }
}
const html = readFileSync(indexPath, "utf8");
if (!html.includes(`main.css?v=${version}`)) {
  errors.push(`index.html cache buster does not include v=${version}`);
}

if (errors.length) {
  console.error("[verify-vitrin-home-sync] FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`[verify-vitrin-home-sync] ok v${version} cef=${p.macCefBundleStaged === true}`);