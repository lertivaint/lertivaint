#!/usr/bin/env node
import { execSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import path from "node:path";

const root = process.cwd();

for (const p of [
  "docs/SANDBOX_CAPABILITIES.md",
  "docs/threat-models/v2-desktop-production.md",
  "crates/lertiva-core/src/sandbox.rs",
]) {
  if (!existsSync(path.join(root, p))) {
    console.error(`verify-e4-sandbox: missing ${p}`);
    process.exit(1);
  }
}

const host = readFileSync(
  path.join(root, "crates/lertiva-bridge/src/host.rs"),
  "utf8"
);
if (!host.includes("site_per_process_status")) {
  console.error("verify-e4-sandbox: RendererHost must expose site_per_process_status");
  process.exit(1);
}
if (!host.includes("apply_sandbox_renderer_env")) {
  console.error("verify-e4-sandbox: spawn_renderer must apply sandbox env");
  process.exit(1);
}

const v1 = readFileSync(
  path.join(root, "docs/threat-models/v1-mvp-desktop.md"),
  "utf8"
);
if (!v1.includes("v2-desktop-production")) {
  console.error("verify-e4-sandbox: v1 must reference v2-desktop-production supersession");
  process.exit(1);
}

execSync("cargo test -p lertiva-core sandbox -q", { stdio: "inherit", cwd: root });
execSync("cargo test -p lertiva-core process_model -q", { stdio: "inherit", cwd: root });
execSync("cargo test -p lertiva-bridge in_memory_navigate -q", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-e4-sandbox: ok");
