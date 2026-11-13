#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "crates/lertiva-core/src/osr_macos.rs",
  "scripts/run-osr-macos-beta-smoke.sh",
  "docs/OSR_HARDWARE_MATRIX.md",
]) {
  if (!existsSync(p)) {
    console.error(`verify-macos-desktop-beta-dbeta3: missing ${p}`);
    process.exit(1);
  }
}

const matrix = readFileSync("docs/OSR_HARDWARE_MATRIX.md", "utf8");
for (const needle of [
  "LERTIVAINT_MACOS_METAL_EXTERNAL_TEXTURE",
  "run-osr-macos-beta-smoke.sh",
  "verified",
]) {
  if (!matrix.includes(needle)) {
    console.error(`verify-macos-desktop-beta-dbeta3: matrix missing ${needle}`);
    process.exit(1);
  }
}

execSync("bash scripts/run-osr-macos-beta-smoke.sh", { stdio: "inherit" });
console.log("verify-macos-desktop-beta-dbeta3: ok");
