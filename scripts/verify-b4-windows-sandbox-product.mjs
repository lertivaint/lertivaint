#!/usr/bin/env node
/**
 * B4.2 / SF-4 — Windows sandbox ürün kapısı (kod + ADR; Win self-hosted smoke opsiyonel).
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

for (const p of [
  "docs/SANDBOX_PLATFORM_ROADMAP.md",
  "docs/adr/469-cpf5-sf4-windows-renderer-sandbox.md",
  "crates/lertiva-core/src/windows_sandbox.rs",
]) {
  if (!fs.existsSync(path.join(root, p))) {
    console.error(`verify-b4-windows-sandbox-product: missing ${p}`);
    process.exit(1);
  }
}

const roadmap = fs.readFileSync(
  path.join(root, "docs/SANDBOX_PLATFORM_ROADMAP.md"),
  "utf8",
);
if (!roadmap.includes("windows-job-object") || !roadmap.includes("ADR-469")) {
  console.error("verify-b4-windows-sandbox-product: roadmap SF-4 rows missing");
  process.exit(1);
}

execSync("node scripts/verify-cpf5-sandbox-sf4-windows-job.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-b4-windows-sandbox-product: ok");