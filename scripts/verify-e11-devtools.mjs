#!/usr/bin/env node
import { execSync } from "node:child_process";
import { readFileSync, existsSync } from "node:fs";
import { join } from "node:path";

const root = process.cwd();

function mustExist(rel) {
  const p = join(root, rel);
  if (!existsSync(p)) {
    console.error(`verify-e11-devtools: missing ${rel}`);
    process.exit(1);
  }
  return readFileSync(p, "utf8");
}

for (const f of [
  "docs/DEVTOOLS.md",
  "docs/adr/465-e11-devtools.md",
  "crates/lertiva-core/src/devtools.rs",
]) {
  mustExist(f);
}

const doc = mustExist("docs/DEVTOOLS.md");
if (!doc.includes("127.0.0.1") || !doc.includes("LERTIVAINT_DEVTOOLS_POLICY_REMOTE")) {
  console.error("verify-e11-devtools: DEVTOOLS.md missing security guidance");
  process.exit(1);
}

const rendererEnv = mustExist("crates/lertiva-bridge/src/renderer_env.rs");
for (const needle of ["LERTIVAINT_DEVTOOLS", "REMOTE_DEBUGGING_PORT", "apply_remote_debugging_env"]) {
  if (!rendererEnv.includes(needle)) {
    console.error(`verify-e11-devtools: renderer_env missing ${needle}`);
    process.exit(1);
  }
}

const desktop = mustExist("apps/explorer-desktop/src-tauri/src/lib.rs");
if (!desktop.includes("devtools_production_gate") || !desktop.includes("devtools_status")) {
  console.error("verify-e11-devtools: missing Tauri devtools commands");
  process.exit(1);
}

const testEnv = { ...process.env };
for (const key of Object.keys(testEnv)) {
  if (key.startsWith("LERTIVAINT_DEVTOOLS")) {
    delete testEnv[key];
  }
}
execSync("cargo test -p lertiva-core devtools:: -- --nocapture", {
  stdio: "inherit",
  cwd: root,
  env: testEnv,
});

console.log("verify-e11-devtools: ok");
