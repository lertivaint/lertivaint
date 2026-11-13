#!/usr/bin/env node
/**
 * B7 — staging updater manifest dry-run (no minisign).
 */
import { execFileSync } from "node:child_process";
import { mkdtempSync, writeFileSync, readFileSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const tag = process.env.TAG ?? "v0.0.0-staging-b7";
const work = mkdtempSync(join(tmpdir(), "lertiva-b7-updater-"));

const manifest = execFileSync("node", ["scripts/render-updater-manifest.mjs", tag], {
  encoding: "utf8",
  env: { ...process.env, LERTIVAINT_RELEASE_CHANNEL: "staging" },
});

const manifestPath = join(work, "updater.json");
writeFileSync(manifestPath, manifest);

writeFileSync(join(work, "explorer-desktop-linux-b7"), "b7-staging-binary-stub\n");

execFileSync("node", ["scripts/finalize-updater-manifest.mjs", manifestPath, work], {
  stdio: "inherit",
  env: { ...process.env, UPDATER_SIGNING_PRIVATE_KEY: "" },
});

execFileSync("node", ["scripts/hash-release-artifacts.mjs", work], { stdio: "inherit" });

const parsed = JSON.parse(readFileSync(manifestPath, "utf8"));
if (!parsed.version || !parsed.platforms?.["linux-x86_64"]?.url) {
  console.error("[b7-updater-dry-run] invalid manifest");
  process.exit(1);
}

const sums = join(work, "SHA256SUMS");
if (!existsSync(sums)) {
  console.error("[b7-updater-dry-run] missing SHA256SUMS");
  process.exit(1);
}

console.log("[b7-updater-dry-run] ok (staging channel, unsigned)");
