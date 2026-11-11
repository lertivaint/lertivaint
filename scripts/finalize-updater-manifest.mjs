#!/usr/bin/env node
/**
 * Fill updater.json platform signatures with minisign when UPDATER_SIGNING_PRIVATE_KEY is set.
 * Usage: node scripts/finalize-updater-manifest.mjs updater.json dist/
 */
import { readFileSync, writeFileSync, existsSync, readdirSync, unlinkSync } from "node:fs";
import { execFileSync } from "node:child_process";
import path from "node:path";

const manifestPath = process.argv[2] ?? "updater.json";
const distDir = process.argv[3] ?? "dist";

const manifest = JSON.parse(readFileSync(manifestPath, "utf8"));
const keyB64 = process.env.UPDATER_SIGNING_PRIVATE_KEY;

function findBinary(kind) {
  const files = readdirSync(distDir).filter((f) => !f.endsWith(".minisig") && f !== "SHA256SUMS");
  if (kind === "linux") {
    return files.find((f) => f.startsWith("explorer-desktop-linux"));
  }
  if (kind === "windows") {
    return files.find((f) => f.endsWith(".exe"));
  }
  if (kind === "macos") {
    return files.find((f) => f.includes("macos"));
  }
  return null;
}

function signFile(filePath, keyPath) {
  const sigPath = `${filePath}.minisig`;
  execFileSync("minisign", ["-S", "-s", keyPath, "-m", filePath, "-x", sigPath, "-W"], {
    stdio: "inherit",
  });
  const sig = readFileSync(sigPath, "utf8").trim();
  unlinkSync(sigPath);
  return sig;
}

let keyPath = null;
if (keyB64) {
  keyPath = path.join(distDir, ".updater-signing.key");
  writeFileSync(keyPath, Buffer.from(keyB64, "base64"), { mode: 0o600 });
} else {
  console.log("[updater-finalize] skip minisign — UPDATER_SIGNING_PRIVATE_KEY not set");
}

for (const [platform, meta] of Object.entries(manifest.platforms ?? {})) {
  let kind = "linux";
  if (platform.startsWith("windows")) kind = "windows";
  else if (platform.startsWith("darwin")) kind = "macos";

  const binName = findBinary(kind);
  if (!binName) continue;
  const full = path.join(distDir, binName);
  if (!existsSync(full)) continue;

  if (keyPath) {
    try {
      meta.signature = signFile(full, keyPath);
      console.log(`[updater-finalize] signed ${platform} <- ${binName}`);
    } catch (e) {
      console.warn(`[updater-finalize] minisign failed for ${binName}:`, e?.message ?? e);
    }
  }
}

if (keyPath && existsSync(keyPath)) {
  unlinkSync(keyPath);
}

writeFileSync(manifestPath, `${JSON.stringify(manifest, null, 2)}\n`);
console.log(`[updater-finalize] wrote ${manifestPath}`);
