#!/usr/bin/env node
/**
 * E3 — CEF embed prod path, osr-e2e staging default, explorer-renderer IPC.
 */
import { execSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import path from "node:path";

const root = process.cwd();

const profile = JSON.parse(
  readFileSync(path.join(root, "docs/deploy/profile-by-env.json"), "utf8")
);
if (profile.staging !== "osr-e2e") {
  console.error("verify-e3-engine: staging profile must be osr-e2e");
  process.exit(1);
}

const desktop = readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8"
);
if (!desktop.includes("bootstrap_desktop_engine_environment")) {
  console.error("verify-e3-engine: explorer-desktop must bootstrap production engine");
  process.exit(1);
}

const renderer = readFileSync(
  path.join(root, "crates/lertiva-renderer/src/lib.rs"),
  "utf8"
);
if (!renderer.includes("cef_subprocess_early_exit_if_needed")) {
  console.error("verify-e3-engine: run_main must support cef-embed subprocess");
  process.exit(1);
}

execSync("cargo test -p lertiva-renderer navigate_returns_committed -q", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-bridge staging_deploy_env_infers -q", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-bridge production_profile_osr_e2e -q", {
  stdio: "inherit",
  cwd: root,
});

execSync("cargo build -p explorer-renderer -q", { stdio: "inherit", cwd: root });
const bin = path.join(root, "target/debug/explorer-renderer");
if (!existsSync(bin)) {
  console.error("verify-e3-engine: missing explorer-renderer binary");
  process.exit(1);
}

execSync("node scripts/verify-cef-production.mjs", { stdio: "inherit", cwd: root });
console.log("verify-e3-engine: ok");
