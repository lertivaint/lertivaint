#!/usr/bin/env node
/**
 * Vitrin dev kanalı updater.json (imzasız — signature placeholder).
 */
import { execSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import path from "node:path";

const origin = process.env.LERTIVAULT_ORIGIN ?? "https://lertivault.xyz";
const manifest = JSON.parse(
  readFileSync("deploy/lertivault-xyz/releases/manifest.json", "utf8"),
);
const releases = manifest.releases ?? [];
const semverParts = (v) => {
  const clean = String(v ?? "")
    .trim()
    .replace(/-dev.*$/i, "");
  const p = clean.split(".").map((n) => parseInt(n, 10));
  if (p.length < 2 || p.some((n) => !Number.isFinite(n))) return null;
  while (p.length < 3) p.push(0);
  return p;
};
const semverGt = (a, b) => {
  const ta = semverParts(a);
  const tb = semverParts(b);
  if (!ta) return false;
  if (!tb) return true;
  for (let i = 0; i < 3; i++) {
    if (ta[i] !== tb[i]) return ta[i] > tb[i];
  }
  return false;
};
let version = manifest.product?.vitrinProductVersion ?? "0.0.1";
for (const rel of releases) {
  if (rel.version && semverGt(rel.version, version)) version = rel.version;
}

const platforms = {};
for (const rel of releases) {
  const url = `${origin}${rel.url}`;
  if (rel.filename.includes("linux")) {
    platforms["linux-x86_64"] = { url, signature: "UNSIGNED_DEV" };
  }
  if (rel.filename.includes("macos") && !rel.filename.endsWith(".dmg")) {
    if (rel.filename.includes("aarch64") || rel.platform?.includes("aarch64")) {
      platforms["darwin-aarch64"] = { url, signature: "UNSIGNED_DEV" };
    }
    if (rel.filename.includes("x86_64")) {
      platforms["darwin-x86_64"] = { url, signature: "UNSIGNED_DEV" };
    }
  }
  if (rel.filename.endsWith(".dmg")) {
    if (rel.filename.includes("aarch64") || rel.platform?.includes("aarch64")) {
      platforms["darwin-aarch64"] = { url, signature: "UNSIGNED_DEV" };
    } else if (rel.filename.includes("x86_64")) {
      platforms["darwin-x86_64"] = { url, signature: "UNSIGNED_DEV" };
    } else {
      platforms["darwin-aarch64"] = { url, signature: "UNSIGNED_DEV" };
      platforms["darwin-x86_64"] = { url, signature: "UNSIGNED_DEV" };
    }
  }
}

const out = {
  version: `${version}-dev`,
  notes: "Lertivaint Explorer dev channel — vitrin manifest; re-download or enable LERTIVAINT_UPDATER when signed.",
  pub_date: new Date().toISOString(),
  platforms,
};

const outPath = path.join("deploy/lertivault-xyz/releases/updater-dev.json");
writeFileSync(outPath, `${JSON.stringify(out, null, 2)}\n`);
console.log(`[vitrin-updater-dev] wrote ${outPath} (${Object.keys(platforms).length} platforms)`);
execSync("node scripts/render-vitrin-home.mjs", { stdio: "inherit" });