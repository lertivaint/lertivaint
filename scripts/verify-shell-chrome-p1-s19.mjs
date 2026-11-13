#!/usr/bin/env node
/**
 * Chrome P1 S19 — kabuk profilleri.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P1.md", "utf8");
if (!doc.includes("**S19**")) {
  console.error("verify-shell-chrome-p1-s19: SHELL_CHROME_P1.md missing S19");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (!lib.includes("persist_path_for_profile") || !lib.includes("load_persisted_for_profile")) {
  console.error("verify-shell-chrome-p1-s19: profile persist API missing");
  process.exit(1);
}
if (lib.includes("shell_profile_stub") || lib.includes("profile_registry_stub")) {
  console.error("verify-shell-chrome-p1-s19: profile stub forbidden");
  process.exit(1);
}

if (!readFileSync("crates/lertiva-shell/src/shell_profiles.rs", "utf8").includes("ShellProfileRegistry")) {
  console.error("verify-shell-chrome-p1-s19: shell_profiles.rs missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
for (const cmd of ["shell_switch_profile", "shell_create_profile", "shell_profiles_status"]) {
  if (!tauri.includes(cmd)) {
    console.error(`verify-shell-chrome-p1-s19: missing ${cmd}`);
    process.exit(1);
  }
}

execSync("cargo test -p lertiva-shell s19_ --quiet -- --test-threads=1", {
  stdio: "inherit",
});

console.log("verify-shell-chrome-p1-s19: ok");
