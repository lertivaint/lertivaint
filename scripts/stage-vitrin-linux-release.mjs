#!/usr/bin/env node
/**
 * Stage unsigned Linux explorer-desktop into deploy/lertivault-xyz/releases/.
 */
import { execSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readFileSync } from "node:fs";
import path from "node:path";
import {
  loadManifest,
  readAppVersion,
  releasesDir,
  rewriteSha256Sums,
  saveManifest,
  sha256File,
  upsertRelease,
} from "./stage-vitrin-release-manifest.mjs";

const root = process.cwd();
const binSrc = path.join(root, "target/release/explorer-desktop");
if (!existsSync(binSrc)) {
  console.error("[stage-vitrin-linux] build first: cargo build --release -p explorer-desktop");
  process.exit(1);
}

const version = readAppVersion(root);
const dir = releasesDir(root);
mkdirSync(dir, { recursive: true });

const filename = `explorer-desktop-linux-${version}-dev`;
const dest = path.join(dir, filename);
copyFileSync(binSrc, dest);
execSync(`chmod +x ${JSON.stringify(dest)}`);

const sha256 = sha256File(dest);
const { manifestPath, manifest } = loadManifest(dir);
upsertRelease(manifest, {
  platform: "Linux (x86_64, unsigned dev)",
  filename,
  url: `/releases/${filename}`,
  label: "Download",
  sha256,
  channel: "dev",
  version,
});
manifest.product = manifest.product ?? {};
manifest.product.linuxVitrinRelease = `${version}-dev`;
manifest.product.linuxVitrinSha256 = sha256;
saveManifest(manifestPath, manifest);
rewriteSha256Sums(dir);
execSync("node scripts/render-vitrin-updater-dev.mjs", { stdio: "inherit" });

console.log(`[stage-vitrin-linux] ok → ${filename} (${(readFileSync(dest).length / 1024 / 1024).toFixed(1)} MiB)`);