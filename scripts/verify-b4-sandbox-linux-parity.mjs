#!/usr/bin/env node
/**
 * B4 — Linux capability matrix = doküman; E4 + platform stub dokümanları.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/SANDBOX_CAPABILITIES.md",
  "docs/SANDBOX_PLATFORM_ROADMAP.md",
  "docs/SANDBOX_SECCOMP_LINUX.md",
  "docs/threat-models/v2-desktop-production.md",
]) {
  if (!existsSync(p)) {
    console.error(`verify-b4-sandbox-linux-parity: missing ${p}`);
    process.exit(1);
  }
}

const roadmap = readFileSync("docs/SANDBOX_PLATFORM_ROADMAP.md", "utf8");
if (!roadmap.includes("windows-stub-gate") || !roadmap.includes("macos-stub-gate")) {
  console.error("verify-b4-sandbox-linux-parity: Win/macOS stub gates missing");
  process.exit(1);
}

const rs = readFileSync("crates/lertiva-core/src/sandbox.rs", "utf8");
if (!rs.includes("LINUX_CAPABILITY_MATRIX") || !rs.includes("platform_sandbox_phase")) {
  console.error("verify-b4-sandbox-linux-parity: sandbox.rs matrix API");
  process.exit(1);
}
if (!existsSync("crates/lertiva-core/src/linux_seccomp.rs")) {
  console.error("verify-b4-sandbox-linux-parity: linux_seccomp.rs missing");
  process.exit(1);
}

execSync("node scripts/verify-e4-sandbox.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-core b4_ -q", { stdio: "inherit" });

console.log("verify-b4-sandbox-linux-parity: ok");
