#!/usr/bin/env node
/**
 * Stage unsigned Linux explorer-desktop into deploy/lertivault-xyz/releases/
 * and refresh manifest.json (vitrin dev channel).
 */
import { createHash } from "node:crypto";
import { execSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import path from "node:path";

const root = process.cwd();
const binSrc = path.join(root, "target/release/explorer-desktop");
if (!existsSync(binSrc)) {
  console.error("[stage-vitrin-linux] build first: cargo build --release -p explorer-desktop");
  process.exit(1);
}

const version =
  readFileSync("apps/explorer-desktop/src-tauri/Cargo.toml", "utf8").match(
    /^version\s*=\s*"([^"]+)"/m,
  )?.[1] ?? "0.0.1";

const releasesDir = path.join(root, "deploy/lertivault-xyz/releases");
mkdirSync(releasesDir, { recursive: true });

const filename = `explorer-desktop-linux-${version}-dev`;
const dest = path.join(releasesDir, filename);
copyFileSync(binSrc, dest);
execSync(`chmod +x ${JSON.stringify(dest)}`);

const buf = readFileSync(dest);
const sha256 = createHash("sha256").update(buf).digest("hex");
const sums = `${sha256}  ${filename}\n`;
writeFileSync(path.join(releasesDir, "SHA256SUMS"), sums);

const manifestPath = path.join(releasesDir, "manifest.json");
const manifest = JSON.parse(readFileSync(manifestPath, "utf8"));
manifest.releases = [
  {
    platform: "Linux (x86_64, unsigned dev)",
    filename,
    url: `/releases/${filename}`,
    label: "Download",
    sha256,
    channel: "dev",
    version,
  },
];
manifest.product = manifest.product ?? {};
manifest.product.linuxVitrinRelease = `${version}-dev`;
manifest.product.linuxVitrinSha256 = sha256;
manifest.product.macDmgStatus = "pending-signed-ci";
manifest.product.signedReleaseDoc = "docs/SIGNED_RELEASE.md";
manifest.product.endUserLinuxReleasePr = Number(
  process.env.END_USER_LINUX_RELEASE_PR ?? "773",
);
writeFileSync(manifestPath, `${JSON.stringify(manifest, null, 2)}\n`);

console.log(`[stage-vitrin-linux] ok → ${filename} (${(buf.length / 1024 / 1024).toFixed(1)} MiB)`);