#!/usr/bin/env node
/**
 * Vitrin dev kanalı updater.json (imzasız — signature placeholder).
 */
import { readFileSync, writeFileSync } from "node:fs";
import path from "node:path";

const origin = process.env.LERTIVAULT_ORIGIN ?? "https://lertivault.xyz";
const manifest = JSON.parse(
  readFileSync("deploy/lertivault-xyz/releases/manifest.json", "utf8"),
);
const releases = manifest.releases ?? [];
const version = releases[0]?.version ?? "0.0.1";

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