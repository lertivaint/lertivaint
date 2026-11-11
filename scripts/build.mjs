#!/usr/bin/env node
import { execSync } from "node:child_process";
import { existsSync } from "node:fs";

if (existsSync("Cargo.toml")) {
  execSync("cargo build --workspace --exclude explorer-desktop", {
    stdio: "inherit",
  });
  console.log("[build] Rust workspace OK");
} else {
  console.log("[build] no Cargo.toml — skip");
}
process.exit(0);
