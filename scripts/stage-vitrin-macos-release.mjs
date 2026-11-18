#!/usr/bin/env node
/**
 * Stage unsigned macOS artifact (binary or .dmg) into vitrin releases/.
 * Usage: node scripts/stage-vitrin-macos-release.mjs <path-to-artifact>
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

function cefManifestStaged(filePath) {
  if (!existsSync(filePath)) return false;
  const raw = readFileSync(filePath, "utf8");
  try {
    const cef = JSON.parse(raw);
    return cef.staged === true || cef.cef_framework_embedded === true;
  } catch {
    return (
      /"staged"\s*:\s*true/.test(raw) || /"cef_framework_embedded"\s*:\s*true/.test(raw)
    );
  }
}

const src = process.argv[2];
if (!src || !existsSync(src)) {
  console.error("Usage: node scripts/stage-vitrin-macos-release.mjs <dmg-or-binary>");
  process.exit(1);
}

const version = readAppVersion();
const dir = releasesDir();
mkdirSync(dir, { recursive: true });

const base = path.basename(src);
const isDmg = base.toLowerCase().endsWith(".dmg");
const archMatch = base.match(/-(aarch64|arm64|x86_64|universal)/i);
const arch = archMatch?.[1]?.toLowerCase().replace("arm64", "aarch64") ?? "universal";
const filename =
  isDmg && base.includes(`-${version}`)
    ? base
    : isDmg
      ? `Lertivaint_Explorer_${version}_unsigned_${arch}.dmg`
      : `explorer-desktop-macos-${version}-dev-${arch}`;

const dest = path.join(dir, filename);
copyFileSync(src, dest);

const sha256 = sha256File(dest);
const platformLabel = isDmg
  ? `macOS (${arch}, unsigned .dmg)`
  : `macOS (${arch}, unsigned dev binary)`;

const { manifestPath, manifest } = loadManifest(dir);
const publishedAt = new Date().toISOString();
upsertRelease(manifest, {
  platform: platformLabel,
  filename,
  url: `/releases/${filename}`,
  label: "Download",
  sha256,
  channel: "dev",
  version,
  publishedAt,
});
manifest.product = manifest.product ?? {};
manifest.product.macVitrinRelease = `${version}-dev-${arch}`;
manifest.product.macVitrinSha256 = sha256;
manifest.product.macVitrinPublishedAt = publishedAt;
manifest.product.macDmgStatus = isDmg ? "unsigned-vitrin" : "unsigned-binary-vitrin";
manifest.product.vitrinProductVersion = version;
manifest.product.vitrinPremiumWave = `premium-v${version}`;
const cefManifestPath = path.join(process.cwd(), "dist/macos-beta-cef-resources/cef-bundle-manifest.json");
const packManifestPath = path.join(
  process.cwd(),
  "pack/Lertivaint Explorer.app/Contents/Resources/macos-beta-cef-resources/cef-bundle-manifest.json",
);
manifest.product.macCefBundleStaged =
  cefManifestStaged(cefManifestPath) || cefManifestStaged(packManifestPath);
if (manifest.product.macCefBundleStaged) {
  manifest.product.realCompetitorWave = "R3-live";
  manifest.product.macDmgStatus = isDmg ? "unsigned-r3-cef" : manifest.product.macDmgStatus;
}
saveManifest(manifestPath, manifest);
rewriteSha256Sums(dir);
execSync("node scripts/render-vitrin-updater-dev.mjs", { stdio: "inherit" });

console.log(`[stage-vitrin-macos] ok → ${filename} (${(readFileSync(dest).length / 1024 / 1024).toFixed(1)} MiB)`);