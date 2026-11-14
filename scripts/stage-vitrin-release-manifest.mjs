#!/usr/bin/env node
/**
 * Shared helpers — vitrin releases/ manifest + SHA256SUMS.
 */
import { createHash } from "node:crypto";
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import path from "node:path";

export function readAppVersion(root = process.cwd()) {
  const toml = readFileSync(
    path.join(root, "apps/explorer-desktop/src-tauri/Cargo.toml"),
    "utf8",
  );
  return toml.match(/^version\s*=\s*"([^"]+)"/m)?.[1] ?? "0.0.1";
}

export function releasesDir(root = process.cwd()) {
  return path.join(root, "deploy/lertivault-xyz/releases");
}

export function sha256File(filePath) {
  return createHash("sha256").update(readFileSync(filePath)).digest("hex");
}

export function rewriteSha256Sums(dir) {
  const files = readdirSync(dir)
    .filter((f) => !f.startsWith(".") && f !== "SHA256SUMS" && f !== "manifest.json" && f !== "README.txt" && f !== "updater-dev.json")
    .filter((f) => {
      try {
        return statSync(path.join(dir, f)).isFile();
      } catch {
        return false;
      }
    })
  .sort();
  const lines = files.map((name) => `${sha256File(path.join(dir, name))}  ${name}`);
  writeFileSync(path.join(dir, "SHA256SUMS"), `${lines.join("\n")}\n`);
}

export function upsertRelease(manifest, row) {
  const releases = Array.isArray(manifest.releases) ? [...manifest.releases] : [];
  const i = releases.findIndex((r) => r.filename === row.filename);
  if (i >= 0) releases[i] = row;
  else releases.push(row);
  manifest.releases = releases;
  return manifest;
}

export function loadManifest(dir) {
  const manifestPath = path.join(dir, "manifest.json");
  if (!existsSync(manifestPath)) {
    throw new Error(`missing ${manifestPath}`);
  }
  return { manifestPath, manifest: JSON.parse(readFileSync(manifestPath, "utf8")) };
}

export function saveManifest(manifestPath, manifest) {
  writeFileSync(manifestPath, `${JSON.stringify(manifest, null, 2)}\n`);
}